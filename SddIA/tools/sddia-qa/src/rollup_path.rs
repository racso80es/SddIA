//! AUT-270 / DA-2: `rollup_path` relativo al repo, sin ruta absoluta de host.

use execute_process::engine::diff_seal::{path_for_json, path_str_for_json};
use serde_json::Value;
use std::path::Path;

/// `true` si `raw` es ruta absoluta de host (POSIX `/…` o unidad Windows).
pub fn host_absolute_path(raw: &str) -> bool {
    let t = raw.trim();
    if t.starts_with('/') || t.starts_with("\\\\") {
        return true;
    }
    let b = t.as_bytes();
    b.len() >= 3
        && b[0].is_ascii_alphabetic()
        && b[1] == b':'
        && (b[2] == b'\\' || b[2] == b'/')
}

/// Relativiza `path` contra `repo`. `None` si queda absoluto o fuera del repo.
pub fn rollup_path_for_json(repo: &Path, path: &Path) -> Option<String> {
    let rel = path_for_json(repo, path)?;
    if host_absolute_path(&rel) {
        None
    } else {
        Some(rel)
    }
}

/// Igual que [`rollup_path_for_json`] sobre un string ya serializado.
pub fn rollup_path_str_for_json(repo: &Path, raw: &str) -> Option<String> {
    let rel = path_str_for_json(repo, raw)?;
    if host_absolute_path(&rel) {
        None
    } else {
        Some(rel)
    }
}

/// Reescribe cada clave `rollup_path` (anidada incluida). Omite el campo si no es relativizable.
pub fn relativize_rollup_path_fields(repo: &Path, value: &mut Value) {
    match value {
        Value::Object(map) => {
            let keys: Vec<String> = map.keys().cloned().collect();
            let mut drop_keys = Vec::new();
            for k in keys {
                if k == "rollup_path" {
                    if let Some(s) = map.get(&k).and_then(|v| v.as_str()).map(str::to_string) {
                        match rollup_path_str_for_json(repo, &s) {
                            Some(rel) => {
                                map.insert(k, Value::String(rel));
                            }
                            None => drop_keys.push(k),
                        }
                    } else if let Some(child) = map.get_mut(&k) {
                        relativize_rollup_path_fields(repo, child);
                    }
                } else if let Some(child) = map.get_mut(&k) {
                    relativize_rollup_path_fields(repo, child);
                }
            }
            for k in drop_keys {
                map.remove(&k);
            }
        }
        Value::Array(items) => {
            for item in items {
                relativize_rollup_path_fields(repo, item);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::fs;

    const FILENAME_BUDGET: usize = 128;

    fn posix_abs(rest: &str) -> String {
        format!("/{}", rest.trim_start_matches('/'))
    }

    fn win_drive(letter: &str, slash: &str) -> String {
        format!("{letter}:{slash}telemetry{slash}rollups{slash}2026-12-16.json")
    }

    #[test]
    fn aut270_host_absolute_forms_rejected() {
        assert!(host_absolute_path(&posix_abs(
            "var/telemetry/rollups/2026-12-16.json"
        )));
        assert!(host_absolute_path(&win_drive("C", "\\")));
        assert!(host_absolute_path(&win_drive("D", "/")));
        assert!(!host_absolute_path(
            ".SddIA/telemetry/rollups/2026-12-16.json"
        ));
    }

    #[test]
    fn aut270_absolute_under_repo_is_relative_and_filename_within_budget() {
        let dir = tempfile::tempdir().expect("tempdir");
        let repo = dir.path();
        let rollups = repo.join(".SddIA").join("telemetry").join("rollups");
        fs::create_dir_all(&rollups).expect("mkdir");
        let path = rollups.join("2026-12-16.json");
        let file_name = path.file_name().and_then(|n| n.to_str()).expect("name");
        assert!(file_name.len() <= FILENAME_BUDGET);
        fs::write(&path, b"{}").expect("write rollup");

        let rel = rollup_path_for_json(repo, &path).expect("relative");
        assert!(!rel.starts_with('/'));
        assert!(!host_absolute_path(&rel));
        assert!(!rel.contains("home/"));
        assert_eq!(rel, ".SddIA/telemetry/rollups/2026-12-16.json");
        assert!(
            Path::new(&rel)
                .file_name()
                .and_then(|n| n.to_str())
                .expect("basename")
                .len()
                <= FILENAME_BUDGET
        );

        let stdout_path = rollups.join("emit.json");
        let stdout_name = stdout_path
            .file_name()
            .and_then(|n| n.to_str())
            .expect("stdout name");
        assert!(stdout_name.len() <= FILENAME_BUDGET);
        let body = json!({ "rollup_path": rel }).to_string();
        fs::write(&stdout_path, body.as_bytes()).expect("write stdout mirror");
        let disk = fs::read_to_string(&stdout_path).expect("read");
        assert!(!disk.contains(&repo.display().to_string()));
        assert!(!disk.contains("\"/"));
    }

    #[test]
    fn aut270_outside_repo_and_windows_drive_are_dropped() {
        let dir = tempfile::tempdir().expect("tempdir");
        let repo = dir.path().join("repo");
        fs::create_dir_all(&repo).expect("mkdir");
        let outside = dir.path().join("outside.json");
        assert!(rollup_path_for_json(&repo, &outside).is_none());

        let drive = win_drive("C", "/");
        let mut v = json!({
            "rollup_path": drive,
            "pipeline": {
                "route": {
                    "rollup_path": outside.display().to_string()
                }
            }
        });
        relativize_rollup_path_fields(&repo, &mut v);
        assert!(v.get("rollup_path").is_none());
        assert!(v["pipeline"]["route"].get("rollup_path").is_none());
        let text = v.to_string();
        assert!(!text.contains(&drive));
        assert!(!text.contains(&dir.path().display().to_string()));
    }

    #[test]
    fn aut270_nested_rollup_path_under_repo_is_rewritten() {
        let dir = tempfile::tempdir().expect("tempdir");
        let repo = dir.path();
        let abs = repo
            .join(".SddIA")
            .join("telemetry")
            .join("rollups")
            .join("2026-12-16.json");
        let mut v = json!({
            "rollup_path": abs.display().to_string(),
            "pipeline": { "route": { "rollup_path": abs.display().to_string() } }
        });
        relativize_rollup_path_fields(repo, &mut v);
        let expected = ".SddIA/telemetry/rollups/2026-12-16.json";
        assert_eq!(v["rollup_path"], expected);
        assert_eq!(v["pipeline"]["route"]["rollup_path"], expected);
        let text = v.to_string();
        assert!(!text.contains(&repo.display().to_string()));
        for value in [v["rollup_path"].as_str().unwrap(), v["pipeline"]["route"]["rollup_path"].as_str().unwrap()] {
            assert!(!value.starts_with('/'));
            assert!(!host_absolute_path(value));
        }
    }
}
