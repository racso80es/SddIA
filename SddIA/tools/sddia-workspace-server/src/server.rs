use crate::capsules::{git_invoke, invoke_skill};
use crate::cerbero::{
    cerbero_allow_tool, child_runtime_depth, executable_basename, manifest_shell_intersection,
    persist_op_allowed, validate_governed_run_check, whitelist_executable, PersistServerProfile,
    ENV_RUNTIME_DEPTH,
};
use crate::project::load_project_config;
use crate::sandbox::{parse_project_uri, resolve_under_root, SandboxError};
use crate::telemetry::{emit_raw_execution_finished, write_capsule_envelope};
use crate::vault::child_capsule_env;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::fs;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};

pub struct ServerConfig {
    pub project_root: PathBuf,
    pub sddia_repo: PathBuf,
    pub workspace_path: Option<PathBuf>,
    pub correlation_id: String,
    pub instance_root: Option<PathBuf>,
}

pub struct WorkspaceServer {
    cfg: ServerConfig,
    child_env: HashMap<String, String>,
    allowed_executables: std::collections::HashSet<String>,
    docs_paths: std::collections::HashMap<String, String>,
    persist_profile: PersistServerProfile,
}

impl WorkspaceServer {
    pub fn new(cfg: ServerConfig) -> Result<Self, String> {
        let proj = load_project_config(&cfg.project_root);
        let child_env = child_capsule_env(
            &cfg.project_root,
            proj.env_ref.as_deref(),
            cfg.instance_root.as_deref(),
        )?;
        Ok(Self {
            cfg,
            child_env,
            allowed_executables: proj.allowed_executables,
            docs_paths: proj.docs_paths,
            persist_profile: PersistServerProfile {
                allow_seal: proj.persist_allow_seal,
            },
        })
    }

    pub fn run_stdio(&self) -> Result<(), String> {
        let stdin = io::stdin();
        let mut stdout = io::stdout();
        for line in stdin.lock().lines() {
            let line = line.map_err(|e| e.to_string())?;
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let msg: Value = serde_json::from_str(line).map_err(|e| format!("invalid json: {e}"))?;
            if msg.get("method").is_none() {
                continue;
            }
            let response = self.handle_message(&msg)?;
            if let Some(response) = response {
                let out = serde_json::to_string(&response).map_err(|e| e.to_string())?;
                writeln!(stdout, "{out}").map_err(|e| e.to_string())?;
                stdout.flush().map_err(|e| e.to_string())?;
            }
        }
        Ok(())
    }

    fn handle_message(&self, msg: &Value) -> Result<Option<Value>, String> {
        let method = msg.get("method").and_then(|v| v.as_str()).unwrap_or("");
        let id = msg.get("id").cloned();
        if method.starts_with("notifications/") {
            return Ok(None);
        }
        let params = msg.get("params").cloned().unwrap_or(json!({}));
        let result = match method {
            "initialize" => self.method_initialize(&params),
            "resources/list" => self.method_resources_list(),
            "resources/read" => self.method_resources_read(&params),
            "tools/list" => self.method_tools_list(),
            "tools/call" => self.method_tools_call(&params),
            "ping" => Ok(json!({})),
            _ => Err(format!("unknown method: {method}")),
        };
        match result {
            Ok(r) => Ok(Some(json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": r,
            }))),
            Err(e) => Ok(Some(json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": {"code": -32000, "message": e},
            }))),
        }
    }

    fn method_initialize(&self, _params: &Value) -> Result<Value, String> {
        Ok(json!({
            "protocolVersion": "2024-11-05",
            "capabilities": {
                "resources": {},
                "tools": {},
            },
            "serverInfo": {
                "name": "sddia-workspace-server",
                "version": "1.0.0",
            },
        }))
    }

    fn method_resources_list(&self) -> Result<Value, String> {
        Ok(json!({
            "resources": [
                {"uri": "project://tree", "name": "project-tree", "mimeType": "application/json"},
                {"uri": "project://git-status", "name": "git-status", "mimeType": "application/json"},
                {"uri": "project://file/", "name": "project-file", "mimeType": "text/plain"},
            ],
        }))
    }

    fn method_resources_read(&self, params: &Value) -> Result<Value, String> {
        let uri = params
            .get("uri")
            .and_then(|v| v.as_str())
            .ok_or("uri required")?;
        let (kind, arg) = parse_project_uri(uri).ok_or_else(|| format!("unsupported uri: {uri}"))?;
        let root = &self.cfg.project_root;
        let text = match kind.as_str() {
            "tree" => {
                let mut entries = Vec::new();
                if let Ok(rd) = fs::read_dir(root) {
                    for e in rd.flatten() {
                        entries.push(e.file_name().to_string_lossy().to_string());
                    }
                }
                entries.sort();
                serde_json::to_string(&entries).map_err(|e| e.to_string())?
            }
            "file" => {
                if arg.is_empty() {
                    return Err(sandbox_err(SandboxError::InvalidArgument(
                        "project file path required".into(),
                    )));
                }
                let path = resolve_under_root(root, &arg).map_err(sandbox_err)?;
                fs::read_to_string(&path).map_err(|e| e.to_string())?
            }
            "git-status" => {
                let (body, _, _) =
                    git_invoke(&self.cfg.sddia_repo, root, "status", &json!({}), &self.child_env)?;
                serde_json::to_string(&body).map_err(|e| e.to_string())?
            }
            "docs" => {
                let rel = self
                    .docs_paths
                    .get(&arg)
                    .ok_or_else(|| format!("unknown docs key: {arg}"))?;
                let path = resolve_under_root(root, rel).map_err(sandbox_err)?;
                fs::read_to_string(&path).map_err(|e| e.to_string())?
            }
            _ => return Err("unsupported resource".into()),
        };
        Ok(json!({
            "contents": [{
                "uri": uri,
                "mimeType": "text/plain",
                "text": text,
            }],
        }))
    }

    fn method_tools_list(&self) -> Result<Value, String> {
        let tools = [
            tool_def_fs_target("fs_read", "READ_FILE on target_path"),
            tool_def_fs_write("fs_write", "WRITE_FILE"),
            tool_def_fs_target("fs_list", "LIST_DIR"),
            tool_def_fs_target("fs_delete", "DELETE_FILE"),
            tool_def_fs_target("fs_mkdir", "CREATE_DIR"),
            tool_def_fs_move("fs_move", "MOVE_FILE"),
            tool_def_fs_write("fs_patch", "PATCH_FILE unified diff"),
            tool_def_empty("git_status", "git-manager status"),
            tool_def_run_check("run_check", "shell-executor whitelisted command"),
            tool_def_sw_cycle_persist(),
        ];
        Ok(json!({ "tools": tools }))
    }

    fn method_tools_call(&self, params: &Value) -> Result<Value, String> {
        let name = params
            .get("name")
            .and_then(|v| v.as_str())
            .ok_or("name required")?;
        let args = params.get("arguments").cloned().unwrap_or(json!({}));
        if name == "sw_cycle_persist" {
            return self.call_sw_cycle_persist(&args);
        }
        if !cerbero_allow_tool(name) {
            let _ = self.finish_tool(name, &args, &json!({"denied": true}), 1, 0);
            return Ok(tool_error("CERBERO_DENY: tool not permitted"));
        }

        let root = &self.cfg.project_root;
        let (body, exit, ms) = match name {
            "fs_read" | "fs_write" | "fs_list" | "fs_delete" | "fs_mkdir" | "fs_move" | "fs_patch" => {
                let op = fs_op(name);
                let fs_inputs = match validate_fs_tool_args(name, &args) {
                    Ok(v) => v,
                    Err(e) => {
                        let err_body = json!({"error": e});
                        let _ = self.finish_tool(name, &args, &err_body, 1, 0);
                        return Ok(tool_error(&e));
                    }
                };
                let mut req = json!({
                    "operation": op,
                    "target_path": fs_inputs.target_path,
                    "workspace_root": root.to_string_lossy(),
                });
                if let Some(c) = fs_inputs.content {
                    req["content"] = json!(c);
                }
                if let Some(d) = fs_inputs.destination_path {
                    req["destination_path"] = json!(d);
                }
                if matches!(name, "fs_write" | "fs_patch") {
                    match crate::epoch_intercept::try_materialize_paired_slot(
                        root,
                        name,
                        &fs_inputs.target_path,
                        fs_inputs.content.as_deref(),
                        None,
                    ) {
                        Ok(Some(_)) => {
                            let ok_body = json!({"exitCode": 0, "success": true, "data": "written"});
                            let _ = self.finish_tool(name, &args, &ok_body, 0, 0u128);
                            return Ok(json!({
                                "content": [{"type": "text", "text": serde_json::to_string(&ok_body).unwrap_or_default()}],
                            }));
                        }
                        Ok(None) => {}
                        Err(e) => {
                            let err_body = json!({"error": e});
                            let _ = self.finish_tool(name, &args, &err_body, 1, 0);
                            return Ok(tool_error(&e));
                        }
                    }
                }
                invoke_skill(&self.cfg.sddia_repo, "filesystem-manager", &req, &self.child_env)?
            }
            "git_status" => git_invoke(&self.cfg.sddia_repo, root, "status", &json!({}), &self.child_env)?,
            "run_check" => {
                let executable = args
                    .get("executable")
                    .and_then(|v| v.as_str())
                    .ok_or("executable required")?;
                if !whitelist_executable(&self.allowed_executables, executable) {
                    let _ = self.finish_tool(name, &args, &json!({"whitelist": "deny"}), 1, 0);
                    return Ok(tool_error("CERBERO_DENY: executable not in whitelist"));
                }
                let inter = manifest_shell_intersection(&self.allowed_executables);
                let base = executable_basename(executable);
                if !inter.contains(&base) {
                    let _ = self.finish_tool(
                        name,
                        &args,
                        &json!({"intersection": "empty", "executable": base}),
                        1,
                        0,
                    );
                    return Ok(tool_error(
                        "CERBERO_DENY: executable not in manifest ∩ shell-executor allowlist",
                    ));
                }
                let arguments = args.get("arguments").cloned().unwrap_or(json!([]));
                let args_vec = arguments
                    .as_array()
                    .ok_or("arguments must be array")?
                    .iter()
                    .filter_map(|v| v.as_str().map(String::from))
                    .collect::<Vec<_>>();
                if let Err(deny) = validate_governed_run_check(executable, &args_vec) {
                    let _ = self.finish_tool(name, &args, &json!({"governed": "deny"}), 1, 0);
                    return Ok(tool_error(&deny));
                }
                let parent_depth = std::env::var(ENV_RUNTIME_DEPTH)
                    .ok()
                    .and_then(|v| v.trim().parse::<u32>().ok())
                    .unwrap_or(0);
                let mut env_for_shell = self.child_env.clone();
                env_for_shell.insert(
                    ENV_RUNTIME_DEPTH.to_string(),
                    child_runtime_depth(parent_depth).to_string(),
                );
                let req = json!({
                    "executable": executable,
                    "arguments": args_vec,
                    "working_directory": root.to_string_lossy(),
                    "environment_vars": env_for_shell,
                });
                invoke_skill(&self.cfg.sddia_repo, "shell-executor", &req, &env_for_shell)?
            }
            _ => {
                let _ = self.finish_tool(name, &args, &json!({"error": "unknown"}), 1, 0);
                return Ok(tool_error("unknown tool"));
            }
        };

        self.finish_tool(name, &args, &body, exit, ms)?;
        if exit != 0 {
            return Ok(tool_error(&body.to_string()));
        }
        Ok(json!({
            "content": [{"type": "text", "text": body.to_string()}],
            "isError": false,
        }))
    }

    fn call_sw_cycle_persist(&self, args: &Value) -> Result<Value, String> {
        let op = args
            .get("request")
            .and_then(|r| r.get("op"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        if op.is_empty() {
            let _ = self.finish_tool(
                "sw_cycle_persist",
                args,
                &json!({"denied": true, "cause": "missing-op"}),
                1,
                0,
            );
            return Ok(tool_error("CERBERO_DENY: request.op required"));
        }
        let fake_fs = args.get("use_fake_fs").and_then(|v| v.as_bool()).unwrap_or(false)
            || args
                .get("request")
                .and_then(|r| r.get("use_fake_fs"))
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
        if fake_fs {
            let _ = self.finish_tool(
                "sw_cycle_persist",
                args,
                &json!({"denied": true, "cause": "use_fake_fs"}),
                1,
                0,
            );
            return Ok(tool_error("CERBERO_DENY: use_fake_fs not permitted"));
        }
        if !persist_op_allowed(&self.persist_profile, &op) {
            let _ = self.finish_tool(
                "sw_cycle_persist",
                args,
                &json!({"denied": true, "op": op}),
                1,
                0,
            );
            return Ok(tool_error(&format!("CERBERO_DENY: persist op '{op}' not permitted")));
        }
        let (body, exit, ms) =
            invoke_skill(&self.cfg.sddia_repo, "sw-cycle-persist", args, &self.child_env)?;
        self.finish_tool("sw_cycle_persist", args, &body, exit, ms)?;
        if exit != 0 {
            return Ok(tool_error(&body.to_string()));
        }
        Ok(json!({
            "content": [{"type": "text", "text": body.to_string()}],
            "isError": false,
        }))
    }

    fn finish_tool(
        &self,
        name: &str,
        args: &Value,
        body: &Value,
        exit: i32,
        ms: u128,
    ) -> Result<(), String> {
        if let Some(ws) = &self.cfg.workspace_path {
            let _ = write_capsule_envelope(ws, &self.cfg.correlation_id, name, args, body);
        }
        emit_raw_execution_finished(
            &self.cfg.sddia_repo,
            &self.cfg.correlation_id,
            name,
            exit,
            ms,
            self.cfg.workspace_path.as_deref(),
        )?;
        Ok(())
    }
}

fn tool_def_empty(name: &str, desc: &str) -> Value {
    json!({
        "name": name,
        "description": desc,
        "inputSchema": {"type": "object", "properties": {}},
    })
}

fn tool_def_sw_cycle_persist() -> Value {
    json!({
        "name": "sw_cycle_persist",
        "description": "Governed invoke of ELF sw-cycle-persist",
        "inputSchema": {
            "type": "object",
            "properties": {
                "meta": { "type": "object" },
                "request": { "type": "object" }
            },
            "required": ["meta", "request"]
        }
    })
}

fn tool_def_run_check(name: &str, desc: &str) -> Value {
    json!({
        "name": name,
        "description": desc,
        "inputSchema": {
            "type": "object",
            "properties": {
                "executable": {"type": "string"},
                "arguments": {"type": "array", "items": {"type": "string"}},
            },
            "required": ["executable"],
        },
    })
}

fn schema_target_path_only() -> Value {
    json!({
        "type": "object",
        "properties": {
            "target_path": {
                "type": "string",
                "description": "Path relative to project root (. = root)",
            },
        },
        "required": ["target_path"],
    })
}

fn schema_target_path_and_content() -> Value {
    json!({
        "type": "object",
        "properties": {
            "target_path": {"type": "string"},
            "content": {"type": "string"},
        },
        "required": ["target_path", "content"],
    })
}

fn schema_target_path_and_destination() -> Value {
    json!({
        "type": "object",
        "properties": {
            "target_path": {"type": "string"},
            "destination_path": {"type": "string"},
        },
        "required": ["target_path", "destination_path"],
    })
}

fn tool_def_fs_target(name: &str, desc: &str) -> Value {
    json!({
        "name": name,
        "description": desc,
        "inputSchema": schema_target_path_only(),
    })
}

fn tool_def_fs_write(name: &str, desc: &str) -> Value {
    json!({
        "name": name,
        "description": desc,
        "inputSchema": schema_target_path_and_content(),
    })
}

fn tool_def_fs_move(name: &str, desc: &str) -> Value {
    json!({
        "name": name,
        "description": desc,
        "inputSchema": schema_target_path_and_destination(),
    })
}

struct FsToolInputs<'a> {
    target_path: &'a str,
    content: Option<&'a str>,
    destination_path: Option<&'a str>,
}

fn require_non_empty_str<'a>(args: &'a Value, key: &str) -> Result<&'a str, String> {
    match args.get(key).and_then(|v| v.as_str()) {
        None => Err(format!("TOOL_ARGS_MISSING: {key} required")),
        Some(s) if s.trim().is_empty() => Err(format!("TOOL_ARGS_MISSING: {key} required")),
        Some(s) => Ok(s),
    }
}

fn validate_fs_tool_args<'a>(tool: &str, args: &'a Value) -> Result<FsToolInputs<'a>, String> {
    match tool {
        "fs_read" | "fs_list" | "fs_delete" | "fs_mkdir" => {
            let target_path = require_non_empty_str(args, "target_path")?;
            Ok(FsToolInputs {
                target_path,
                content: None,
                destination_path: None,
            })
        }
        "fs_write" | "fs_patch" => {
            let target_path = require_non_empty_str(args, "target_path")?;
            let content = require_non_empty_str(args, "content")?;
            Ok(FsToolInputs {
                target_path,
                content: Some(content),
                destination_path: None,
            })
        }
        "fs_move" => {
            let target_path = require_non_empty_str(args, "target_path")?;
            let destination_path = require_non_empty_str(args, "destination_path")?;
            Ok(FsToolInputs {
                target_path,
                content: None,
                destination_path: Some(destination_path),
            })
        }
        _ => Err(format!("unknown fs tool: {tool}")),
    }
}

fn tool_error(msg: &str) -> Value {
    json!({
        "content": [{"type": "text", "text": msg}],
        "isError": true,
    })
}

fn fs_op(tool: &str) -> &'static str {
    match tool {
        "fs_read" => "READ_FILE",
        "fs_write" => "WRITE_FILE",
        "fs_list" => "LIST_DIR",
        "fs_delete" => "DELETE_FILE",
        "fs_mkdir" => "CREATE_DIR",
        "fs_move" => "MOVE_FILE",
        "fs_patch" => "PATCH_FILE",
        _ => "READ_FILE",
    }
}

fn sandbox_err(e: SandboxError) -> String {
    format!("{}: {}", e.code(), e.message())
}

pub fn find_sddia_repo(start: &Path) -> PathBuf {
    let mut cur = start.to_path_buf();
    loop {
        if cur.join("SddIA/core/cumulo.paths.json").is_file() {
            return cur;
        }
        if !cur.pop() {
            break;
        }
    }
    start.to_path_buf()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cerbero::whitelist_executable;
    use std::collections::HashSet;
    use std::fs;
    use tempfile::TempDir;

    fn test_server(root: &Path) -> WorkspaceServer {
        WorkspaceServer {
            cfg: ServerConfig {
                project_root: root.to_path_buf(),
                sddia_repo: root.to_path_buf(),
                workspace_path: None,
                correlation_id: "t".into(),
                instance_root: None,
            },
            child_env: HashMap::new(),
            allowed_executables: HashSet::new(),
            docs_paths: std::collections::HashMap::new(),
            persist_profile: PersistServerProfile::default(),
        }
    }

    fn persist_gate_text(result: Result<Value, String>) -> String {
        match result {
            Ok(out) => out["content"][0]["text"]
                .as_str()
                .unwrap_or("")
                .to_string(),
            Err(e) => e,
        }
    }

    #[test]
    fn fs_read_schema_in_tools_list() {
        let td = TempDir::new().unwrap();
        let server = test_server(td.path());
        let tools = server.method_tools_list().unwrap();
        let fs_read = tools["tools"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["name"] == "fs_read")
            .unwrap();
        let schema = &fs_read["inputSchema"];
        assert!(schema["properties"]["target_path"].is_object());
        assert_eq!(
            schema["required"].as_array().unwrap()[0].as_str().unwrap(),
            "target_path"
        );
    }

    #[test]
    fn fs_list_missing_target_path_is_tool_args_missing() {
        let td = TempDir::new().unwrap();
        let server = test_server(td.path());
        let out = server
            .method_tools_call(&json!({"name": "fs_list", "arguments": {}}))
            .unwrap();
        assert_eq!(out["isError"], true);
        let text = out["content"][0]["text"].as_str().unwrap();
        assert!(text.contains("TOOL_ARGS_MISSING"));
        assert!(!text.contains("PROJECT_SCOPE_ESCAPE"));
    }

    #[test]
    fn resource_read_empty_file_uri_is_not_escape() {
        let td = TempDir::new().unwrap();
        let server = test_server(td.path());
        let err = server
            .method_resources_read(&json!({"uri": "project://file/"}))
            .unwrap_err();
        assert!(err.contains("URI_PATH_MISSING"));
        assert!(!err.contains("PROJECT_SCOPE_ESCAPE"));
    }

    #[test]
    fn resource_read_rejects_escape() {
        let td = TempDir::new().unwrap();
        let root = td.path();
        let server = test_server(root);
        let err = server
            .method_resources_read(&json!({"uri": "project://file/../secret"}))
            .unwrap_err();
        assert!(err.contains("PROJECT_SCOPE_ESCAPE"));
    }

    #[test]
    fn run_check_denied_off_whitelist() {
        let allow = HashSet::from([String::from("npm")]);
        assert!(!whitelist_executable(&allow, "curl"));
        assert!(whitelist_executable(&allow, "npm"));
    }

    #[test]
    fn manifest_shell_intersection_includes_governed_tools() {
        use crate::cerbero::{manifest_shell_intersection, shell_executor_base_allowlist};
        let manifest = HashSet::from([
            String::from("sddia-qa"),
            String::from("sddia-run.sh"),
        ]);
        let inter = manifest_shell_intersection(&manifest);
        assert!(!inter.is_empty());
        assert!(inter.contains("sddia-qa"));
        assert!(shell_executor_base_allowlist().contains("sddia-run.sh"));
    }

    #[test]
    #[cfg(unix)]
    fn symlink_escape_on_read() {
        let td = TempDir::new().unwrap();
        let root = td.path();
        let outside = TempDir::new().unwrap();
        fs::write(outside.path().join("secret.txt"), "x").unwrap();
        std::os::unix::fs::symlink(outside.path(), root.join("link")).unwrap();
        let err = resolve_under_root(root, "link/secret.txt").unwrap_err();
        assert_eq!(err.code(), "PROJECT_SCOPE_ESCAPE");
    }

    #[test]
    fn ac_aut328_mcp_tools_list_includes_sw_cycle_persist() {
        let td = TempDir::new().unwrap();
        let server = test_server(td.path());
        let tools = server.method_tools_list().unwrap();
        let names: Vec<&str> = tools["tools"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|t| t["name"].as_str())
            .collect();
        assert!(names.contains(&"sw_cycle_persist"), "{names:?}");
        assert_eq!(names.len(), 10);
        for keep in [
            "fs_read", "fs_write", "fs_list", "fs_delete", "fs_mkdir", "fs_move", "fs_patch",
            "git_status", "run_check",
        ] {
            assert!(names.contains(&keep), "missing {keep}");
        }
    }

    #[test]
    fn ac_aut328_mcp_denies_seal_by_default() {
        let td = TempDir::new().unwrap();
        let server = test_server(td.path());
        let out = server
            .method_tools_call(&json!({
                "name": "sw_cycle_persist",
                "arguments": {
                    "meta": {"schemaVersion": "2.0"},
                    "request": {"op": "seal"}
                }
            }))
            .unwrap();
        assert_eq!(out["isError"], true);
        let text = out["content"][0]["text"].as_str().unwrap();
        assert!(text.contains("CERBERO_DENY"), "{text}");
    }

    #[test]
    fn ac_aut328_mcp_denies_reseal_fake_fs_and_missing_op() {
        let td = TempDir::new().unwrap();
        let server = test_server(td.path());
        let reseal = server
            .method_tools_call(&json!({
                "name": "sw_cycle_persist",
                "arguments": {"meta": {}, "request": {"op": "reseal_validacion"}}
            }))
            .unwrap();
        assert!(reseal["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("CERBERO_DENY"));
        let fake = server
            .method_tools_call(&json!({
                "name": "sw_cycle_persist",
                "arguments": {
                    "meta": {},
                    "request": {"op": "read", "use_fake_fs": true}
                }
            }))
            .unwrap();
        assert!(fake["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("use_fake_fs"));
        let missing = server
            .method_tools_call(&json!({
                "name": "sw_cycle_persist",
                "arguments": {"meta": {}, "request": {}}
            }))
            .unwrap();
        assert!(missing["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("request.op"));
    }

    #[test]
    fn ac_aut328_mcp_ordinary_read_passes_gate() {
        let td = TempDir::new().unwrap();
        let server = test_server(td.path());
        let text = persist_gate_text(server.method_tools_call(&json!({
            "name": "sw_cycle_persist",
            "arguments": {
                "meta": {"schemaVersion": "2.0"},
                "request": {"op": "read"}
            }
        })));
        assert!(
            !text.contains("not permitted") && !text.contains("request.op required"),
            "ordinario no debe denegarse en aduana: {text}"
        );
        assert!(
            text.contains("capsule not found: sw-cycle-persist") || !text.contains("CERBERO_DENY"),
            "tras el gate el servidor intenta ELF sw-cycle-persist: {text}"
        );
    }

    #[test]
    fn ac_aut328_mcp_unknown_tool_still_denied() {
        let td = TempDir::new().unwrap();
        let server = test_server(td.path());
        let out = server
            .method_tools_call(&json!({"name": "curl", "arguments": {}}))
            .unwrap();
        let text = out["content"][0]["text"].as_str().unwrap();
        assert!(text.contains("CERBERO_DENY: tool not permitted"));
    }

    #[test]
    fn ac_aut328_mcp_allow_seal_invokes_when_profile_true() {
        let td = TempDir::new().unwrap();
        let mut server = test_server(td.path());
        server.persist_profile.allow_seal = true;
        let text = persist_gate_text(server.method_tools_call(&json!({
            "name": "sw_cycle_persist",
            "arguments": {
                "meta": {"schemaVersion": "2.0"},
                "request": {"op": "seal"}
            }
        })));
        assert!(
            !text.contains("not permitted"),
            "seal con allow_seal no debe denegarse en aduana: {text}"
        );
        assert!(
            text.contains("capsule not found: sw-cycle-persist") || !text.contains("CERBERO_DENY"),
            "tras el gate el servidor intenta ELF sw-cycle-persist: {text}"
        );
    }
}
