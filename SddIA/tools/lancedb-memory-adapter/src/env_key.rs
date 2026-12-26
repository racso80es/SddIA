use std::collections::HashMap;
use std::fs;
use std::path::Path;

fn strip_quotes(value: &str) -> String {
    let v = value.trim();
    if v.len() >= 2 {
        let bytes = v.as_bytes();
        if (bytes[0] == b'"' && bytes[v.len() - 1] == b'"')
            || (bytes[0] == b'\'' && bytes[v.len() - 1] == b'\'')
        {
            return v[1..v.len() - 1].to_string();
        }
    }
    v.to_string()
}

fn parse_dotenv_file(path: &Path) -> Result<HashMap<String, String>, String> {
    let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut result = HashMap::new();
    for (lineno, raw_line) in text.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let body = line.strip_prefix("export ").unwrap_or(line);
        let Some((key, value)) = body.split_once('=') else {
            return Err(format!(
                "{}:{}: línea dotenv inválida",
                path.display(),
                lineno + 1
            ));
        };
        let key = key.trim();
        if key.is_empty() {
            continue;
        }
        result.insert(key.to_string(), strip_quotes(value));
    }
    Ok(result)
}

/// Lectura jerárquica read-only (global → instancia; sin mutar `std::env`).
pub fn load_hierarchical_env_merged(repo_root: &Path) -> Result<HashMap<String, String>, String> {
    let mut merged = HashMap::new();
    let global_path = repo_root.join(".dev/.env");
    let local_path = repo_root.join(".SddIA/.dev/.env");
    if global_path.is_file() {
        merged.extend(parse_dotenv_file(&global_path)?);
    }
    if local_path.is_file() {
        merged.extend(parse_dotenv_file(&local_path)?);
    }
    Ok(merged)
}

fn dotenv_key(path: &Path, key: &str) -> Option<String> {
    if !path.is_file() {
        return None;
    }
    let map = parse_dotenv_file(path).ok()?;
    map.get(key)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

/// OS ≻ bóveda jerárquica; nunca expone la clave en logs.
pub fn resolve_gemini_api_key(repo: &Path) -> Option<String> {
    if let Ok(v) = std::env::var("GEMINI_API_KEY") {
        let t = v.trim();
        if !t.is_empty() {
            return Some(t.to_string());
        }
    }
  let merged = load_hierarchical_env_merged(repo).ok()?;
    merged
        .get("GEMINI_API_KEY")
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

pub fn vault_embedding_provider_layers(
    repo: &Path,
) -> (Option<String>, Option<String>) {
    let instance = dotenv_key(&repo.join(".SddIA/.dev/.env"), "embedding.provider");
    let global = dotenv_key(&repo.join(".dev/.env"), "embedding.provider");
    (instance, global)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::Mutex;
    use tempfile::tempdir;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    fn with_env_lock<T>(f: impl FnOnce() -> T) -> T {
        let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        f()
    }

    #[test]
    fn os_gemini_key_wins_over_vault() {
        with_env_lock(|| {
            let dir = tempdir().unwrap();
            let repo = dir.path();
            fs::create_dir_all(repo.join(".dev")).unwrap();
            fs::write(repo.join(".dev/.env"), "GEMINI_API_KEY=from-vault\n").unwrap();
            std::env::set_var("GEMINI_API_KEY", "from-os");
            assert_eq!(
                resolve_gemini_api_key(repo).as_deref(),
                Some("from-os")
            );
            std::env::remove_var("GEMINI_API_KEY");
        });
    }

    #[test]
    fn vault_gemini_key_when_os_absent() {
        with_env_lock(|| {
            let dir = tempdir().unwrap();
            let repo = dir.path();
            fs::create_dir_all(repo.join(".SddIA/.dev")).unwrap();
            fs::write(
                repo.join(".SddIA/.dev/.env"),
                "GEMINI_API_KEY=secret-synth\n",
            )
            .unwrap();
            std::env::remove_var("GEMINI_API_KEY");
            assert_eq!(
                resolve_gemini_api_key(repo).as_deref(),
                Some("secret-synth")
            );
        });
    }
}