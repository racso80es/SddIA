//! Resolución MAN-36 del proveedor de memoria (tool id) para invoke de cápsulas.

use super::capability_di_resolver::{load_binding_rows, DiResolveCode};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

pub const ENV_MEMORY_PROVIDER: &str = "SDDIA_MEMORY_PROVIDER";
pub const VAULT_MEMORY_PROVIDER: &str = "memory.provider";

pub const CAP_EVOLUTION_STORE: &str = "memory:evolution-store";
pub const CAP_PREF_VECTOR: &str = "memory:pref-vector";
pub const CAP_THOUGHT_GRAPH: &str = "memory:thought-graph";

/// Lectura dotenv de bóveda (claves con `.` permitidas; espejo MAN-36).
fn parse_dotenv_optional(path: &Path) -> HashMap<String, String> {
    if !path.is_file() {
        return HashMap::new();
    }
    let Ok(raw) = fs::read_to_string(path) else {
        return HashMap::new();
    };
    let mut out = HashMap::new();
    for line in raw.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let key = k.trim();
        if key.is_empty() {
            continue;
        }
        let mut val = v.trim().to_string();
        if (val.starts_with('"') && val.ends_with('"'))
            || (val.starts_with('\'') && val.ends_with('\''))
        {
            val = val[1..val.len() - 1].to_string();
        }
        out.insert(key.to_string(), val);
    }
    out
}

fn vault_layers(repo: &Path) -> (HashMap<String, String>, HashMap<String, String>) {
    let global = parse_dotenv_optional(&repo.join(".dev/.env"));
    let instance = parse_dotenv_optional(&repo.join(".SddIA/.dev/.env"));
    (global, instance)
}

fn nonempty_trimmed(raw: &str) -> Option<String> {
    let t = raw.trim();
    if t.is_empty() {
        None
    } else {
        Some(t.to_string())
    }
}

fn vault_provider_value(layer: &HashMap<String, String>) -> Option<String> {
    layer
        .get(VAULT_MEMORY_PROVIDER)
        .and_then(|v| nonempty_trimmed(v))
        .or_else(|| {
            layer
                .get(ENV_MEMORY_PROVIDER)
                .and_then(|v| nonempty_trimmed(v))
        })
}

/// Acepta `tool:<name>` o `<name>`; devuelve `<name>` para `invoke_tool_capsule_json`.
pub fn normalize_memory_provider(raw: &str) -> Result<String, String> {
    let t = raw.trim();
    if t.is_empty() {
        return Err("memory provider empty".into());
    }
    let name = t
        .strip_prefix("tool:")
        .or_else(|| t.strip_prefix("skill:"))
        .or_else(|| t.strip_prefix("action:"))
        .map(str::trim)
        .unwrap_or(t);
    if name.is_empty() {
        return Err("memory provider empty after normalize".into());
    }
    Ok(name.to_string())
}

fn binding_tool_id(repo: &Path, capability_id: &str) -> Result<String, String> {
    let rows = load_binding_rows(repo).map_err(|e| match e.code {
        DiResolveCode::BindingMissing => format!("memory provider unresolved: {capability_id}"),
        _ => format!("memory provider config: {}", e.message),
    })?;
    let row = rows.get(capability_id).ok_or_else(|| {
        format!("memory provider unresolved: binding missing for {capability_id}")
    })?;
    normalize_memory_provider(&row.provider)
}

/// Precedencia MAN-36 → tool id listo para invoke (sin prefijo `tool:`).
pub fn resolve_memory_tool_id(repo: &Path, capability_id: &str) -> Result<String, String> {
    if let Ok(v) = std::env::var(ENV_MEMORY_PROVIDER) {
        if let Some(so) = nonempty_trimmed(&v) {
            return normalize_memory_provider(&so);
        }
    }

    let (global, instance) = vault_layers(repo);
    if let Some(v) = vault_provider_value(&instance) {
        return normalize_memory_provider(&v);
    }
    if let Some(v) = vault_provider_value(&global) {
        return normalize_memory_provider(&v);
    }

    binding_tool_id(repo, capability_id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::{Mutex, MutexGuard, OnceLock};

    static ENV_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

    fn env_lock() -> MutexGuard<'static, ()> {
        ENV_LOCK
            .get_or_init(|| Mutex::new(()))
            .lock()
            .unwrap_or_else(|e| e.into_inner())
    }

    struct EnvRestore {
        _guard: MutexGuard<'static, ()>,
        prev: Option<String>,
    }

    impl EnvRestore {
        fn capture() -> Self {
            let _guard = env_lock();
            let prev = std::env::var(ENV_MEMORY_PROVIDER).ok();
            Self { _guard, prev }
        }
    }

    impl Drop for EnvRestore {
        fn drop(&mut self) {
            if let Some(ref v) = self.prev {
                std::env::set_var(ENV_MEMORY_PROVIDER, v);
            } else {
                std::env::remove_var(ENV_MEMORY_PROVIDER);
            }
        }
    }

    fn write_file(root: &Path, rel: &str, body: &str) {
        let p = root.join(rel);
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(p, body).unwrap();
    }

    fn seed_bindings_repo(td: &Path, provider: &str) {
        write_file(
            td,
            "SddIA/core/cumulo.paths.json",
            r#"{
  "capability_di": { "bindings": "SddIA/core/capability-bindings.md" },
  "directories": {
    "capability_contracts": "SddIA/library/norms/capability-contracts/"
  }
}"#,
        );
        write_file(
            td,
            "SddIA/core/capability-bindings.md",
            &format!(
                r#"---
name: capability-bindings
bindings:
  - capability_id: "{CAP_EVOLUTION_STORE}"
    contract: "memory.evolution_store"
    provider: "{provider}"
  - capability_id: "{CAP_PREF_VECTOR}"
    contract: "memory.pref_vector"
    provider: "{provider}"
  - capability_id: "{CAP_THOUGHT_GRAPH}"
    contract: "memory.thought_graph"
    provider: "{provider}"
---
"#
            ),
        );
    }

    #[test]
    fn normalize_strips_tool_prefix() {
        assert_eq!(
            normalize_memory_provider("tool:mock-memory").unwrap(),
            "mock-memory"
        );
        assert_eq!(normalize_memory_provider("mock-memory").unwrap(), "mock-memory");
    }

    #[test]
    fn precedence_so_over_instance_and_binding() {
        let _env = EnvRestore::capture();
        let td = tempfile::tempdir().unwrap();
        seed_bindings_repo(td.path(), "tool:binding-tool");
        write_file(
            td.path(),
            ".SddIA/.dev/.env",
            "memory.provider=tool:instance-tool\n",
        );
        write_file(td.path(), ".dev/.env", "memory.provider=tool:global-tool\n");
        std::env::set_var(ENV_MEMORY_PROVIDER, "tool:so-tool");
        let got = resolve_memory_tool_id(td.path(), CAP_EVOLUTION_STORE).unwrap();
        assert_eq!(got, "so-tool");
    }

    #[test]
    fn precedence_instance_over_global_and_binding() {
        let _env = EnvRestore::capture();
        let td = tempfile::tempdir().unwrap();
        seed_bindings_repo(td.path(), "tool:binding-tool");
        write_file(
            td.path(),
            ".SddIA/.dev/.env",
            "memory.provider=tool:instance-tool\n",
        );
        write_file(td.path(), ".dev/.env", "memory.provider=tool:global-tool\n");
        std::env::remove_var(ENV_MEMORY_PROVIDER);
        let got = resolve_memory_tool_id(td.path(), CAP_EVOLUTION_STORE).unwrap();
        assert_eq!(got, "instance-tool");
    }

    #[test]
    fn precedence_global_over_binding() {
        let _env = EnvRestore::capture();
        let td = tempfile::tempdir().unwrap();
        seed_bindings_repo(td.path(), "tool:binding-tool");
        write_file(td.path(), ".dev/.env", "memory.provider=tool:global-tool\n");
        std::env::remove_var(ENV_MEMORY_PROVIDER);
        let got = resolve_memory_tool_id(td.path(), CAP_PREF_VECTOR).unwrap();
        assert_eq!(got, "global-tool");
    }

    #[test]
    fn binding_fallback_normalizes_default_provider() {
        let _env = EnvRestore::capture();
        let td = tempfile::tempdir().unwrap();
        seed_bindings_repo(td.path(), "tool:lancedb-memory-adapter");
        std::env::remove_var(ENV_MEMORY_PROVIDER);
        let got = resolve_memory_tool_id(td.path(), CAP_THOUGHT_GRAPH).unwrap();
        assert_eq!(got, "lancedb-memory-adapter");
    }

    #[test]
    fn fail_closed_without_binding_row() {
        let _env = EnvRestore::capture();
        let td = tempfile::tempdir().unwrap();
        write_file(
            td.path(),
            "SddIA/core/cumulo.paths.json",
            r#"{"capability_di":{"bindings":"SddIA/core/capability-bindings.md"}}"#,
        );
        write_file(
            td.path(),
            "SddIA/core/capability-bindings.md",
            "---\nname: capability-bindings\nbindings: []\n---\n",
        );
        std::env::remove_var(ENV_MEMORY_PROVIDER);
        let err = resolve_memory_tool_id(td.path(), CAP_EVOLUTION_STORE).unwrap_err();
        assert!(err.contains("unresolved"));
    }

    const HARD_CODED_ADAPTER: &str = "lancedb-memory-adapter";

    fn line_outside_cfg_test_block(src: &str, needle: &str) -> Option<u32> {
        let lines: Vec<&str> = src.lines().collect();
        let mut in_cfg_test = false;
        let mut depth = 0i32;
        for (idx, line) in lines.iter().enumerate() {
            let trimmed = line.trim();
            if trimmed == "#[cfg(test)]" || trimmed.starts_with("#[cfg(test)]") {
                in_cfg_test = true;
                depth = 0;
                if trimmed.contains('{') {
                    depth += trimmed.matches('{').count() as i32;
                    depth -= trimmed.matches('}').count() as i32;
                }
                continue;
            }
            if in_cfg_test {
                depth += trimmed.matches('{').count() as i32;
                depth -= trimmed.matches('}').count() as i32;
                if depth <= 0 && trimmed.contains('}') {
                    in_cfg_test = false;
                }
                continue;
            }
            if line.contains(needle) {
                return Some((idx + 1) as u32);
            }
        }
        None
    }

    #[test]
    fn ac1_oracle_no_hardcoded_adapter_in_productive_surfaces() {
        let root = crate::core::repo::find_repo_root().expect("repo");
        let paths = [
            "SddIA/engine/execute-process/src/engine/memory_evolution_ingest_core.rs",
            "SddIA/engine/execute-process/src/engine/handlers/user_preference.rs",
            "SddIA/engine/execute-process/src/engine/handlers/aiua_stimulus.rs",
        ];
        for rel in paths {
            let src = fs::read_to_string(root.join(rel)).unwrap_or_else(|_| panic!("read {rel}"));
            if let Some(line) = line_outside_cfg_test_block(&src, HARD_CODED_ADAPTER) {
                panic!("AC-1: literal en {rel} línea {line}");
            }
        }
    }
}
