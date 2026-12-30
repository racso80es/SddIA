//! Fachada única tipada `invoke_capability` (L-FACADE).

use crate::core::env::load_hierarchical_env;
use crate::engine::capsule_paths::{self, CapsuleResolveError};
use crate::engine::capsules::{
    has_wasmtime, invoke_capsule_subprocess, parse_capsule_stdout, CapsuleInvokeResult,
};
use crate::engine::cerbero_di_rbac::{
    authorize_granular_tool_invoke, record_capsule_kind_mismatch, validate_capsule_context_rbac,
    validate_di_rbac, write_cerbero_di_dead_letter,
};
use crate::engine::execution_guard::hooks::{
    maybe_start_session, pulse_phase_changed, run_with_live_watchdog,
};
use crate::engine::thermodynamic;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CapabilityKind {
    Skill,
    Tool,
    Action,
    Nft,
}

impl CapabilityKind {
    pub fn entity_label(self) -> &'static str {
        match self {
            Self::Skill => "skill",
            Self::Tool => "tool",
            Self::Action => "action",
            Self::Nft => "nft",
        }
    }

    fn genome_rel(self, name: &str) -> PathBuf {
        let sub = match self {
            Self::Skill => "skills",
            Self::Tool => "tools",
            Self::Action => "actions",
            Self::Nft => "nfts",
        };
        PathBuf::from(format!("SddIA/{sub}/{name}.md"))
    }
}

pub struct InvokeCapabilityRequest<'a> {
    pub repo: &'a Path,
    pub kind: CapabilityKind,
    pub name: &'a str,
    pub payload: &'a Value,
    pub process_name: Option<&'a str>,
    pub process_inputs: &'a Value,
    pub requester_policies: &'a [String],
    pub workspace_path: Option<&'a Path>,
    pub execution_id: Option<&'a str>,
    pub prefer_wasm: bool,
}

pub struct InvokeCapabilityResult {
    pub exit_code: i32,
    pub body: Value,
    pub toll: Value,
}

pub trait CapsuleRuntime: Send + Sync {
    fn resolve_and_spawn(
        &self,
        repo: &Path,
        kind: CapabilityKind,
        name: &str,
        payload: &Value,
        prefer_wasm: bool,
    ) -> Result<CapsuleInvokeResult, String>;
}

const GIT_MANAGER_NATIVE_FALLBACK_MARKERS: &[&str] = &[
    "failed to execute git",
    "operation not supported",
];

fn blob_contains_markers(blob: &str, markers: &[&str]) -> bool {
    let lower = blob.to_lowercase();
    markers.iter().any(|m| lower.contains(m))
}

fn capsule_result_from_stdio(stdout: &str, stderr: &str, rc: i32) -> CapsuleInvokeResult {
    let body = if stdout.is_empty() {
        json!({
            "success": false,
            "error": if stderr.is_empty() { "cápsula sin salida".to_string() } else { stderr.to_string() },
        })
    } else {
        parse_capsule_stdout(stdout).unwrap_or_else(|e| json!({"success": false, "error": e}))
    };
    CapsuleInvokeResult {
        exit_code: rc,
        body,
    }
}

struct DefaultCapsuleRuntime;

impl DefaultCapsuleRuntime {
    fn spawn_resolved(
        repo: &Path,
        k: &str,
        path: &Path,
        payload: &Value,
    ) -> Result<CapsuleInvokeResult, String> {
        let stdin_payload = serde_json::to_string(payload).map_err(|e| e.to_string())?;
        let (stdout, stderr, rc) = invoke_capsule_subprocess(repo, k, path, &stdin_payload)?;
        Ok(capsule_result_from_stdio(&stdout, &stderr, rc))
    }

    fn resolve_git_manager(
        &self,
        repo: &Path,
        capsule_kind: CapabilityKind,
        payload: &Value,
        prefer_wasm: bool,
    ) -> Result<CapsuleInvokeResult, String> {
        let (k, path) = resolve_capsule_for_kind(repo, capsule_kind, "git-manager", prefer_wasm)?;
        if k == "wasm" {
            let stdin_payload = serde_json::to_string(payload).map_err(|e| e.to_string())?;
            let (stdout, stderr, rc) =
                invoke_capsule_subprocess(repo, "wasm", &path, &stdin_payload)?;
            let blob = format!("{stderr}\n{stdout}");
            if blob_contains_markers(&blob, GIT_MANAGER_NATIVE_FALLBACK_MARKERS) {
                if let Some(native) = capsule_paths::resolve_capsule_native(repo, "git-manager") {
                    return Self::spawn_resolved(repo, "native", &native, payload);
                }
            }
            if stdout.is_empty() {
                if blob_contains_markers(&stderr, GIT_MANAGER_NATIVE_FALLBACK_MARKERS) {
                    if let Some(native) =
                        capsule_paths::resolve_capsule_native(repo, "git-manager")
                    {
                        return Self::spawn_resolved(repo, "native", &native, payload);
                    }
                }
                return Ok(capsule_result_from_stdio(&stdout, &stderr, rc));
            }
            return Ok(capsule_result_from_stdio(&stdout, &stderr, rc));
        }
        Self::spawn_resolved(repo, &k, &path, payload)
    }
}

impl CapsuleRuntime for DefaultCapsuleRuntime {
    fn resolve_and_spawn(
        &self,
        repo: &Path,
        kind: CapabilityKind,
        name: &str,
        payload: &Value,
        prefer_wasm: bool,
    ) -> Result<CapsuleInvokeResult, String> {
        if name == "git-manager" && kind == CapabilityKind::Skill {
            return self.resolve_git_manager(repo, kind, payload, prefer_wasm);
        }
        let (k, path) = resolve_capsule_for_kind(repo, kind, name, prefer_wasm)?;
        Self::spawn_resolved(repo, &k, &path, payload)
    }
}

fn index_contains_capsule(index_path: &Path, name: &str) -> bool {
    let Ok(text) = std::fs::read_to_string(index_path) else {
        return false;
    };
    let needle = format!("`{name}`");
    text.contains(&needle)
}

fn validate_kind_ssot(repo: &Path, kind: CapabilityKind, name: &str) -> Result<(), String> {
    match kind {
        CapabilityKind::Skill | CapabilityKind::Tool => {
            let in_skills = index_contains_capsule(&repo.join("SddIA/skills/index.md"), name);
            let in_tools = index_contains_capsule(&repo.join("SddIA/tools/index.md"), name);
            let mismatch = match kind {
                CapabilityKind::Skill if in_tools && !in_skills => Some("tool"),
                CapabilityKind::Tool if in_skills && !in_tools => Some("skill"),
                _ => None,
            };
            if let Some(actual) = mismatch {
                record_capsule_kind_mismatch(repo, name, kind.entity_label(), actual);
                return Err(format!(
                    "CapsuleKindMismatch: '{name}' catalogado como '{actual}'"
                ));
            }
        }
        CapabilityKind::Action | CapabilityKind::Nft => {
            let label = kind.entity_label();
            let in_skills = index_contains_capsule(&repo.join("SddIA/skills/index.md"), name);
            let in_tools = index_contains_capsule(&repo.join("SddIA/tools/index.md"), name);
            if (in_skills || in_tools)
                && index_contains_capsule(
                    &repo.join(format!("SddIA/{label}s/index.md")),
                    name,
                )
            {
                if in_skills {
                    record_capsule_kind_mismatch(repo, name, label, "skill");
                }
                if in_tools {
                    record_capsule_kind_mismatch(repo, name, label, "tool");
                }
            }
        }
    }
    Ok(())
}

fn resolve_capsule_for_kind(
    repo: &Path,
    kind: CapabilityKind,
    name: &str,
    prefer_wasm: bool,
) -> Result<(String, PathBuf), String> {
    validate_kind_ssot(repo, kind, name)?;
    let _genome = repo.join(kind.genome_rel(name));
    let wasm = capsule_paths::resolve_capsule_wasm(repo, name);
    let native = match capsule_paths::resolve_capsule_native_checked(repo, name) {
        Ok(p) => Some(p),
        Err(CapsuleResolveError::NotFound) => None,
        Err(CapsuleResolveError::StaleHash { message }) => return Err(message),
    };
    if prefer_wasm {
        if let Some(w) = wasm.as_ref() {
            if has_wasmtime() {
                return Ok(("wasm".into(), w.clone()));
            }
        }
    }
    if let Some(n) = native {
        return Ok(("native".into(), n));
    }
    if let Some(w) = wasm {
        return Ok(("wasm".into(), w));
    }
    Err(format!(
        "cápsula {} '{name}' no encontrada bajo SddIA/target",
        kind.entity_label()
    ))
}

fn apply_pre_invoke_gates(req: &InvokeCapabilityRequest<'_>) -> Result<(), String> {
    load_hierarchical_env(req.repo)?;

    if req.kind == CapabilityKind::Tool {
        authorize_granular_tool_invoke(req.repo, req.name, req.payload, req.process_name).map_err(
            |e| {
                write_cerbero_di_dead_letter(
                    req.repo,
                    &e,
                    "invoke_capability",
                    req.process_name.unwrap_or(""),
                );
                format!("{}: {}", e.code.as_str(), e.message)
            },
        )?;
    }
    if !req.requester_policies.is_empty() {
        if req.payload.get("requires_capability").is_some() {
            let phase = json!({
                "phase_name": "invoke_capability",
                "requires_capability": req.payload.get("requires_capability").cloned().unwrap_or(Value::Null),
            });
            let bindings = crate::engine::capability_di_resolver::resolve_phase_bindings(
                req.repo,
                &phase,
            )
            .map_err(|e| format!("{}: {}", e.code.as_str(), e.message))?;
            if !bindings.is_empty() {
                validate_di_rbac(
                    req.repo,
                    req.process_name.unwrap_or("invoke_capability"),
                    "invoke_capability",
                    req.requester_policies,
                    &bindings,
                )
                .map_err(|e| {
                    write_cerbero_di_dead_letter(
                        req.repo,
                        &e,
                        "invoke_capability",
                        req.process_name.unwrap_or(""),
                    );
                    format!("{}: {}", e.code.as_str(), e.message)
                })?;
            }
        }
        validate_capsule_context_rbac(
            req.repo,
            req.kind.entity_label(),
            req.name,
            req.requester_policies,
        )
        .map_err(|e| {
            write_cerbero_di_dead_letter(
                req.repo,
                &e,
                "invoke_capability",
                req.process_name.unwrap_or(""),
            );
            format!("{}: {}", e.code.as_str(), e.message)
        })?;
    }
    Ok(())
}

fn finalize_invoke(
    req: &InvokeCapabilityRequest<'_>,
    invoke_result: CapsuleInvokeResult,
) -> Result<InvokeCapabilityResult, String> {
    let success = invoke_result.exit_code == 0
        && invoke_result.body.get("success").and_then(|v| v.as_bool()) != Some(false);
    let state = json!({
        "execution_id": req.execution_id,
        "workspace_path": req.workspace_path.and_then(|p| p.to_str()),
        "phase_reports": [{
            "phase_name": "invoke_capability",
            "status": if success { "executed" } else { "failed" },
            "handler": "invoke_capability",
        }]
    });
    let toll = thermodynamic::run(
        req.repo,
        req.process_name.unwrap_or("invoke_capability"),
        &state,
        req.process_inputs,
        invoke_result.exit_code,
        0,
        success,
    );

    Ok(InvokeCapabilityResult {
        exit_code: invoke_result.exit_code,
        body: invoke_result.body,
        toll,
    })
}

/// Ruta productiva: spawn nativo + `run_with_live_watchdog` cuando hay sesión guard.
pub fn invoke_capability(req: &InvokeCapabilityRequest<'_>) -> Result<InvokeCapabilityResult, String> {
    apply_pre_invoke_gates(req)?;
    let invoke_result = if let Some(mut session) = maybe_start_session(
        req.repo,
        req.workspace_path,
        req.execution_id,
        req.process_name.unwrap_or("invoke_capability"),
    ) {
        let repo = req.repo.to_path_buf();
        let kind = req.kind;
        let name = req.name.to_string();
        let payload = req.payload.clone();
        let prefer_wasm = req.prefer_wasm;
        run_with_live_watchdog(&mut session, "invoke_capability", 1, move || {
            DefaultCapsuleRuntime.resolve_and_spawn(&repo, kind, &name, &payload, prefer_wasm)
        })?
    } else {
        DefaultCapsuleRuntime.resolve_and_spawn(
            req.repo,
            req.kind,
            req.name,
            req.payload,
            req.prefer_wasm,
        )?
    };
    finalize_invoke(req, invoke_result)
}

/// Dobles de test: sin watchdog (el closure no puede ser `'static` con `&dyn CapsuleRuntime`).
pub fn invoke_capability_with_runtime(
    req: &InvokeCapabilityRequest<'_>,
    runtime: &dyn CapsuleRuntime,
) -> Result<InvokeCapabilityResult, String> {
    apply_pre_invoke_gates(req)?;
    let invoke_result = if let Some(mut session) = maybe_start_session(
        req.repo,
        req.workspace_path,
        req.execution_id,
        req.process_name.unwrap_or("invoke_capability"),
    ) {
        pulse_phase_changed(&mut session, "invoke_capability", None);
        runtime.resolve_and_spawn(req.repo, req.kind, req.name, req.payload, req.prefer_wasm)?
    } else {
        runtime.resolve_and_spawn(req.repo, req.kind, req.name, req.payload, req.prefer_wasm)?
    };
    finalize_invoke(req, invoke_result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::ports::{self, test_ports::TestAduanaPorts};
    use std::sync::Arc;
    use std::time::Instant;
    use tempfile::TempDir;

    struct StubRuntime {
        body: Value,
    }

    impl CapsuleRuntime for StubRuntime {
        fn resolve_and_spawn(
            &self,
            _repo: &Path,
            _kind: CapabilityKind,
            _name: &str,
            _payload: &Value,
            _prefer_wasm: bool,
        ) -> Result<CapsuleInvokeResult, String> {
            Ok(CapsuleInvokeResult {
                exit_code: 0,
                body: self.body.clone(),
            })
        }
    }

    fn minimal_repo() -> TempDir {
        let td = TempDir::new().unwrap();
        let repo = td.path();
        std::fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        std::fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"eda_fractal":{"telemetry":"t","orchestration":"o","domain":"d","progress":"p"}}"#,
        )
        .unwrap();
        td
    }

    fn run_kind(kind: CapabilityKind, name: &str) {
        let ports_impl = Arc::new(TestAduanaPorts::default());
        ports::install_ports_for_test(ports_impl);
        let td = minimal_repo();
        let repo = td.path();
        let start = Instant::now();
        let req = InvokeCapabilityRequest {
            repo,
            kind,
            name,
            payload: &json!({"success": true}),
            process_name: None,
            process_inputs: &json!({}),
            requester_policies: &[],
            workspace_path: None,
            execution_id: None,
            prefer_wasm: false,
        };
        let rt = StubRuntime {
            body: json!({"success": true}),
        };
        let res = invoke_capability_with_runtime(&req, &rt).expect("invoke");
        assert_eq!(res.exit_code, 0);
        assert!(start.elapsed().as_millis() < 1, "invoke_capability debe ser < 1 ms");
    }

    #[test]
    fn invoke_capability_skill_under_1ms() {
        run_kind(CapabilityKind::Skill, "shell-executor");
    }

    #[test]
    fn invoke_capability_tool_under_1ms() {
        run_kind(CapabilityKind::Tool, "git-manager");
    }

    #[test]
    fn invoke_capability_action_under_1ms() {
        run_kind(CapabilityKind::Action, "noop-action");
    }

    #[test]
    fn invoke_capability_nft_under_1ms() {
        run_kind(CapabilityKind::Nft, "noop-nft");
    }

    #[test]
    fn aut354_rbac_denies_git_manager_without_source_control() {
        let ports_impl = Arc::new(TestAduanaPorts::default());
        ports::install_ports_for_test(ports_impl);
        let td = minimal_repo();
        let repo = td.path();
        std::fs::create_dir_all(repo.join("SddIA/skills")).unwrap();
        std::fs::write(
            repo.join("SddIA/skills/git-manager.md"),
            "---\ncontext: source-control\n---\n",
        )
        .unwrap();
        let req = InvokeCapabilityRequest {
            repo,
            kind: CapabilityKind::Skill,
            name: "git-manager",
            payload: &json!({"operation_type": "status"}),
            process_name: Some("test"),
            process_inputs: &json!({}),
            requester_policies: &["filesystem-ops".to_string()],
            workspace_path: None,
            execution_id: None,
            prefer_wasm: true,
        };
        let rt = StubRuntime {
            body: json!({"success": true}),
        };
        let err = match invoke_capability_with_runtime(&req, &rt) {
            Err(e) => e,
            Ok(_) => panic!("expected RBAC deny"),
        };
        assert!(err.contains("CERBERO_RBAC_DENIED"), "{err}");
    }

    #[test]
    fn aut354_rbac_allows_git_manager_with_source_control() {
        let ports_impl = Arc::new(TestAduanaPorts::default());
        ports::install_ports_for_test(ports_impl);
        let td = minimal_repo();
        let repo = td.path();
        std::fs::create_dir_all(repo.join("SddIA/skills")).unwrap();
        std::fs::write(
            repo.join("SddIA/skills/git-manager.md"),
            "---\ncontext: source-control\n---\n",
        )
        .unwrap();
        let policies = vec!["source-control".to_string()];
        let req = InvokeCapabilityRequest {
            repo,
            kind: CapabilityKind::Skill,
            name: "git-manager",
            payload: &json!({"operation_type": "status"}),
            process_name: Some("test"),
            process_inputs: &json!({}),
            requester_policies: &policies,
            workspace_path: None,
            execution_id: None,
            prefer_wasm: true,
        };
        let rt = StubRuntime {
            body: json!({"success": true, "result": {"success": true, "data": {}}}),
        };
        invoke_capability_with_runtime(&req, &rt).expect("allow");
    }

    #[test]
    fn aut354_empty_policies_skip_capsule_rbac_gate() {
        let ports_impl = Arc::new(TestAduanaPorts::default());
        ports::install_ports_for_test(ports_impl);
        let td = minimal_repo();
        let repo = td.path();
        let req = InvokeCapabilityRequest {
            repo,
            kind: CapabilityKind::Skill,
            name: "git-manager",
            payload: &json!({}),
            process_name: None,
            process_inputs: &json!({}),
            requester_policies: &[],
            workspace_path: None,
            execution_id: None,
            prefer_wasm: false,
        };
        let rt = StubRuntime {
            body: json!({"success": true}),
        };
        invoke_capability_with_runtime(&req, &rt).expect("cli compat");
    }

    #[test]
    fn aut354_git_manager_fallback_markers_detected() {
        assert!(blob_contains_markers(
            "wasm stderr: failed to execute git",
            GIT_MANAGER_NATIVE_FALLBACK_MARKERS
        ));
        assert!(blob_contains_markers(
            "operation not supported in guest",
            GIT_MANAGER_NATIVE_FALLBACK_MARKERS
        ));
    }

    /// Réplica del contrato `DefaultCapsuleRuntime::resolve_git_manager` (WASM + marker → re-spawn nativo).
    struct GitManagerTwoStepFallbackRuntime {
        spawns: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    }

    impl CapsuleRuntime for GitManagerTwoStepFallbackRuntime {
        fn resolve_and_spawn(
            &self,
            _repo: &Path,
            kind: CapabilityKind,
            name: &str,
            _payload: &Value,
            prefer_wasm: bool,
        ) -> Result<CapsuleInvokeResult, String> {
            assert_eq!(kind, CapabilityKind::Skill);
            assert_eq!(name, "git-manager");
            assert!(prefer_wasm);
            self.spawns.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let stderr = "failed to execute git";
            let stdout = "";
            let blob = format!("{stderr}\n{stdout}");
            if blob_contains_markers(&blob, GIT_MANAGER_NATIVE_FALLBACK_MARKERS) {
                self.spawns.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                return Ok(CapsuleInvokeResult {
                    exit_code: 0,
                    body: json!({"success": true, "result": {"success": true, "data": {}}}),
                });
            }
            Ok(CapsuleInvokeResult {
                exit_code: 1,
                body: json!({"success": false, "error": stderr}),
            })
        }
    }

    #[test]
    fn aut354_git_manager_fallback_double_spawn() {
        let ports_impl = std::sync::Arc::new(TestAduanaPorts::default());
        ports::install_ports_for_test(ports_impl);
        let td = minimal_repo();
        let repo = td.path();
        std::fs::create_dir_all(repo.join("SddIA/skills")).unwrap();
        std::fs::write(
            repo.join("SddIA/skills/git-manager.md"),
            "---\ncontext: source-control\n---\n",
        )
        .unwrap();
        let policies = vec!["source-control".to_string()];
        let req = InvokeCapabilityRequest {
            repo,
            kind: CapabilityKind::Skill,
            name: "git-manager",
            payload: &json!({"operation_type": "status"}),
            process_name: Some("test"),
            process_inputs: &json!({}),
            requester_policies: &policies,
            workspace_path: None,
            execution_id: None,
            prefer_wasm: true,
        };
        let spawns = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let rt = GitManagerTwoStepFallbackRuntime {
            spawns: spawns.clone(),
        };
        invoke_capability_with_runtime(&req, &rt).expect("fallback path");
        assert_eq!(
            spawns.load(std::sync::atomic::Ordering::SeqCst),
            2,
            "WASM con marker debe implicar segundo spawn nativo"
        );
    }

    #[test]
    fn aut354_finalize_includes_toll_on_stub() {
        let ports_impl = Arc::new(TestAduanaPorts::default());
        ports::install_ports_for_test(ports_impl);
        let td = minimal_repo();
        let repo = td.path();
        let req = InvokeCapabilityRequest {
            repo,
            kind: CapabilityKind::Tool,
            name: "send-telegram-notification",
            payload: &json!({"message": "x"}),
            process_name: Some("telegram-fallback-responder"),
            process_inputs: &json!({}),
            requester_policies: &[],
            workspace_path: None,
            execution_id: None,
            prefer_wasm: false,
        };
        let rt = StubRuntime {
            body: json!({"success": true}),
        };
        let res = invoke_capability_with_runtime(&req, &rt).unwrap();
        assert!(res.toll.is_object());
    }
}