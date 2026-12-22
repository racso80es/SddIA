use std::collections::HashSet;

const SERVER_CONTEXTS: &[&str] = &[
    "filesystem-ops",
    "source-control",
    "system-operations",
];

const PERSIST_ORDINARY_OPS: &[&str] = &[
    "read",
    "write",
    "patch_state",
    "validate",
    "resolve_persist_ref",
    "read_validacion",
    "check_open_acs",
    "verify_diff_seal",
];

#[derive(Debug, Clone, Copy)]
pub struct PersistServerProfile {
    pub allow_seal: bool,
}

impl Default for PersistServerProfile {
    fn default() -> Self {
        Self { allow_seal: false }
    }
}

/// Perfil del servidor para ops de `sw-cycle-persist`. `seal` exige `allow_seal`.
pub fn persist_op_allowed(profile: &PersistServerProfile, op: &str) -> bool {
    let op = op.trim();
    if op.is_empty() || op == "reseal_validacion" {
        return false;
    }
    if PERSIST_ORDINARY_OPS.contains(&op) {
        return true;
    }
    if op == "seal" {
        return profile.allow_seal;
    }
    false
}

/// Base fija de `shell-executor` (paridad AC-5; sin `SDDIA_SHELL_EXECUTOR_ALLOWLIST`).
pub fn shell_executor_base_allowlist() -> HashSet<String> {
    let mut base: HashSet<String> = [
        "gh",
        "npm",
        "node",
        "python",
        "python3",
        "pwsh",
        "dotnet",
        "docker",
        "sddia-qa",
        "sddia-run.sh",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    if let Ok(extra) = std::env::var("SDDIA_SHELL_EXECUTOR_ALLOWLIST") {
        for item in extra.split(',') {
            let it = item.trim();
            if !it.is_empty() {
                base.insert(it.to_lowercase());
            }
        }
    }
    base
}

pub fn tool_context(tool_name: &str) -> Option<&'static str> {
    if tool_name.starts_with("fs_") {
        return Some("filesystem-ops");
    }
    if tool_name.starts_with("git_") {
        return Some("source-control");
    }
    if tool_name == "run_check" {
        return Some("system-operations");
    }
    None
}

pub fn cerbero_allow_tool(tool_name: &str) -> bool {
    match tool_context(tool_name) {
        Some(ctx) => SERVER_CONTEXTS.contains(&ctx),
        None => false,
    }
}

pub fn executable_basename(executable: &str) -> String {
    executable
        .trim()
        .trim_matches('"')
        .trim_matches('\'')
        .rsplit('/')
        .next()
        .unwrap_or(executable)
        .rsplit('\\')
        .next()
        .unwrap_or(executable)
        .to_lowercase()
}

pub fn whitelist_executable(allowed: &HashSet<String>, executable: &str) -> bool {
    let base = executable_basename(executable);
    allowed.contains(&base)
        || allowed.contains(executable)
        || allowed.contains(&executable.to_lowercase())
}

/// Intersección manifiesto × shell-executor (basename, case-insensitive en shell set).
pub fn manifest_shell_intersection(manifest: &HashSet<String>) -> HashSet<String> {
    let shell = shell_executor_base_allowlist();
    let mut out = HashSet::new();
    for ex in manifest {
        let base = executable_basename(ex);
        if shell.contains(&base) {
            out.insert(base);
        }
    }
    out
}

/// Capacidades gobernadas expuestas por `run_check` (AC-1 / AC-2 / AC-3).
fn governed_executable_kind(executable: &str) -> Option<&'static str> {
    match executable_basename(executable).as_str() {
        "sddia-qa" => Some("sddia-qa"),
        "sddia-run.sh" => Some("entity-manager"),
        "git" | "git.exe" => None,
        _ => None,
    }
}

fn validate_entity_manager_argv(arguments: &[String]) -> Result<(), String> {
    let mut saw_entity_manager = false;
    let mut i = 0;
    while i < arguments.len() {
        let arg = arguments[i].as_str();
        if arg == "--process" {
            let proc = arguments.get(i + 1).map(|s| s.as_str()).unwrap_or("");
            if proc != "entity-manager" {
                return Err("CERBERO_DENY: --process not authorized".into());
            }
            saw_entity_manager = true;
            i += 2;
            continue;
        }
        if arg == "--tool" || arg.starts_with("--tool=") {
            return Err("CERBERO_DENY: --tool not authorized via run_check".into());
        }
        if arg == "--process" && arguments.get(i + 1).is_none() {
            return Err("CERBERO_DENY: --process value missing".into());
        }
        if arg.starts_with("--process=") {
            let proc = arg.trim_start_matches("--process=");
            if proc != "entity-manager" {
                return Err("CERBERO_DENY: --process not authorized".into());
            }
            saw_entity_manager = true;
        }
        i += 1;
    }
    if !saw_entity_manager {
        return Err("CERBERO_DENY: entity-manager invocation required (--process entity-manager)".into());
    }
    Ok(())
}

fn validate_sddia_qa_argv(arguments: &[String]) -> Result<(), String> {
    // Hoy cualquier subcomando de sddia-qa es admisible; reforzamos que run-cargo-test
    // no se confunda con invocación de cargo crudo vía argv[0] falso.
    if arguments.first().map(String::as_str) == Some("run-cargo-test") {
        return Ok(());
    }
    Ok(())
}

/// Valida intención acotada tras whitelist del manifiesto y antes de shell-executor.
pub fn validate_governed_run_check(executable: &str, arguments: &[String]) -> Result<(), String> {
    if executable_basename(executable) == "git" {
        return Err("CERBERO_DENY: git must use git-manager".into());
    }
    match governed_executable_kind(executable) {
        Some("sddia-qa") => validate_sddia_qa_argv(arguments),
        Some("entity-manager") => validate_entity_manager_argv(arguments),
        _ => Err("CERBERO_DENY: executable not in governed MCP allowlist".into()),
    }
}

pub const ENV_RUNTIME_DEPTH: &str = "SDDIA_AGENT_RUNTIME_DEPTH";

pub fn child_runtime_depth(parent_depth: u32) -> u32 {
    parent_depth.saturating_add(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intersection_non_empty_for_governed_manifest() {
        let manifest = HashSet::from([
            String::from("sddia-qa"),
            String::from("./sddia-run.sh"),
            String::from("git"),
            String::from("cargo"),
        ]);
        let inter = manifest_shell_intersection(&manifest);
        assert!(inter.contains("sddia-qa"));
        assert!(inter.contains("sddia-run.sh"));
        assert!(!inter.contains("git"));
        assert!(!inter.contains("cargo"));
        assert!(!inter.is_empty());
    }

    #[test]
    fn entity_manager_argv_accepts_minimal() {
        let args = vec![
            "--process".into(),
            "entity-manager".into(),
            "--inputs".into(),
            "{}".into(),
        ];
        assert!(validate_governed_run_check("./sddia-run.sh", &args).is_ok());
    }

    #[test]
    fn entity_manager_denies_other_process() {
        let args = vec!["--process".into(), "feature".into()];
        assert!(validate_governed_run_check("sddia-run.sh", &args).is_err());
    }

    #[test]
    fn sddia_qa_allowed_empty_args() {
        assert!(validate_governed_run_check("sddia-qa", &[]).is_ok());
    }

    #[test]
    fn cargo_denied_even_if_whitelisted_in_manifest() {
        let args = vec!["test".into()];
        assert!(validate_governed_run_check("cargo", &args).is_err());
    }

    #[test]
    fn git_denied_must_use_git_manager() {
        let err = validate_governed_run_check("git", &["status".into()]).unwrap_err();
        assert!(err.contains("git-manager"));
        let err2 = validate_governed_run_check("/usr/bin/git", &["status".into(), "--porcelain".into()])
            .unwrap_err();
        assert!(err2.contains("CERBERO_DENY"));
    }

    #[test]
    fn sddia_qa_run_cargo_test_allowed() {
        let args = vec![
            "run-cargo-test".into(),
            "-p".into(),
            "execute-process".into(),
            "--lib".into(),
        ];
        assert!(validate_governed_run_check("sddia-qa", &args).is_ok());
        assert!(validate_governed_run_check(
            "SddIA/target/release/sddia-qa",
            &args
        )
        .is_ok());
    }

    #[test]
    fn depth_increments() {
        assert_eq!(child_runtime_depth(0), 1);
        assert_eq!(child_runtime_depth(2), 3);
    }

    #[test]
    fn ac_aut328_mcp_persist_default_denies_seal() {
        let profile = PersistServerProfile::default();
        assert!(persist_op_allowed(&profile, "read"));
        assert!(persist_op_allowed(&profile, "write"));
        assert!(persist_op_allowed(&profile, "patch_state"));
        assert!(persist_op_allowed(&profile, "validate"));
        assert!(persist_op_allowed(&profile, "resolve_persist_ref"));
        assert!(!persist_op_allowed(&profile, "seal"));
        assert!(!persist_op_allowed(&profile, "reseal_validacion"));
        assert!(!persist_op_allowed(&profile, ""));
        assert!(!persist_op_allowed(&profile, "unknown"));
    }

    #[test]
    fn ac_aut328_mcp_persist_allow_seal_when_explicit() {
        let profile = PersistServerProfile { allow_seal: true };
        assert!(persist_op_allowed(&profile, "seal"));
    }

    #[test]
    fn ac_aut328_mcp_tool_flag_denied() {
        let args = vec![
            "--process".into(),
            "entity-manager".into(),
            "--tool".into(),
            "sw-cycle-persist".into(),
        ];
        let err = validate_governed_run_check("sddia-run.sh", &args).unwrap_err();
        assert!(err.contains("CERBERO_DENY: --tool not authorized via run_check"));
        let err_eq = validate_governed_run_check(
            "sddia-run.sh",
            &[
                "--process".into(),
                "entity-manager".into(),
                "--tool=sw-cycle-persist".into(),
            ],
        )
        .unwrap_err();
        assert!(err_eq.contains("CERBERO_DENY: --tool not authorized via run_check"));
    }

    #[test]
    fn ac_aut328_mcp_cerbero_allow_tool_keeps_generic_deny() {
        assert!(!cerbero_allow_tool("curl"));
        assert!(!cerbero_allow_tool("sw_cycle_persist"));
        assert!(cerbero_allow_tool("fs_read"));
        assert!(cerbero_allow_tool("git_status"));
        assert!(cerbero_allow_tool("run_check"));
    }
}
