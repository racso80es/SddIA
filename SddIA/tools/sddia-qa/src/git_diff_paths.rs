//! Lectura determinista de paths ACMRD (AUT-192).
//!
//! Política: siempre `git diff --name-status --no-renames --diff-filter=ACMRD`.
//! No muta ni depende de `git config` / `diff.renames`. Un rename se materializa
//! como `D` + `A`. Vacuna: si aparece `Rxxx`/`Cxxx` (3 columnas), se emiten ambos paths.

use std::path::Path;
use std::process::Command;

/// Par `(path, status)` donde `status` es el primer carácter (`A`/`C`/`M`/`R`/`D`).
pub type DiffPathStatus = (String, String);

/// Modo de invocación Git para listar paths de evolution.
#[derive(Debug, Clone, Copy)]
pub enum DiffMode<'a> {
    /// Diff de rango (`origin/main...HEAD`, etc.).
    Range(&'a str),
    /// Diff del índice (`--cached`).
    Cached,
}

fn normalize_path(path: &str) -> String {
    path.trim().replace('\\', "/")
}

/// Parsea una línea `--name-status` (2 columnas o 3 columnas Rxxx/Cxxx).
///
/// - `M\tpath` → `[(path, M)]`
/// - `R100\told\tnew` → `[(old, R), (new, R)]`
/// - `C050\told\tnew` → `[(old, C), (new, C)]`
pub fn parse_name_status_line(line: &str) -> Vec<DiffPathStatus> {
    let line = line.trim();
    if line.is_empty() {
        return Vec::new();
    }
    let parts: Vec<&str> = line.split('\t').collect();
    if parts.is_empty() {
        return Vec::new();
    }
    let status_code = parts[0];
    let status = status_code
        .chars()
        .next()
        .unwrap_or('M')
        .to_string();
    match parts.len() {
        1 => Vec::new(),
        2 => {
            let path = normalize_path(parts[1]);
            if path.is_empty() {
                Vec::new()
            } else {
                vec![(path, status)]
            }
        }
        _ => {
            // 3+ columnas: Rxxx/Cxxx → old + new (vacuna).
            let mut out = Vec::new();
            let old = normalize_path(parts[1]);
            let new = normalize_path(parts[2]);
            if !old.is_empty() {
                out.push((old, status.clone()));
            }
            if !new.is_empty() {
                out.push((new, status));
            }
            out
        }
    }
}

/// Parsea el stdout completo de `git diff --name-status`.
pub fn parse_name_status(stdout: &str) -> Vec<DiffPathStatus> {
    let mut rows = Vec::new();
    for line in stdout.lines() {
        rows.extend(parse_name_status_line(line));
    }
    rows
}

/// Proyección solo-paths: orden de aparición, dedupe estable.
pub fn paths_only(rows: &[DiffPathStatus]) -> Vec<String> {
    let mut paths = Vec::new();
    for (path, _) in rows {
        if !path.is_empty() && !paths.iter().any(|p| p == path) {
            paths.push(path.clone());
        }
    }
    paths
}

fn git(repo: &Path, args: &[&str]) -> Result<(String, i32), String> {
    let out = Command::new("git")
        .args(args)
        .current_dir(repo)
        .output()
        .map_err(|e| format!("git spawn: {e}"))?;
    Ok((
        String::from_utf8_lossy(&out.stdout).to_string(),
        out.status.code().unwrap_or(1),
    ))
}

/// Invoca `git diff --name-status --no-renames --diff-filter=ACMRD` (+ rango o `--cached`).
pub fn diff_name_status(repo: &Path, mode: DiffMode<'_>) -> Result<Vec<DiffPathStatus>, String> {
    let (stdout, code) = match mode {
        DiffMode::Range(spec) => git(
            repo,
            &[
                "diff",
                "--name-status",
                "--no-renames",
                "--diff-filter=ACMRD",
                spec,
            ],
        )?,
        DiffMode::Cached => git(
            repo,
            &[
                "diff",
                "--cached",
                "--name-status",
                "--no-renames",
                "--diff-filter=ACMRD",
            ],
        )?,
    };
    if code != 0 && stdout.trim().is_empty() {
        return Err("git diff falló".into());
    }
    Ok(parse_name_status(&stdout))
}

/// Atajo: paths deduplicados del modo indicado.
pub fn diff_paths_only(repo: &Path, mode: DiffMode<'_>) -> Result<Vec<String>, String> {
    Ok(paths_only(&diff_name_status(repo, mode)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::fs;
    use std::process::Command;

    #[test]
    fn parse_two_columns_emits_single_path() {
        let rows = parse_name_status_line("M\tSddIA/tools/sddia-qa/src/main.rs");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].0, "SddIA/tools/sddia-qa/src/main.rs");
        assert_eq!(rows[0].1, "M");
    }

    #[test]
    fn parse_rename_three_columns_emits_both_paths() {
        let rows = parse_name_status_line("R100\told/path.rs\tnew/path.rs");
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0], ("old/path.rs".into(), "R".into()));
        assert_eq!(rows[1], ("new/path.rs".into(), "R".into()));
    }

    #[test]
    fn parse_copy_three_columns_emits_both_paths() {
        let rows = parse_name_status_line("C050\tsrc/a.rs\tsrc/b.rs");
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].1, "C");
        assert_eq!(rows[1].0, "src/b.rs");
    }

    #[test]
    fn parse_normalizes_backslashes() {
        let rows = parse_name_status_line("A\tSddIA\\tools\\x.rs");
        assert_eq!(rows[0].0, "SddIA/tools/x.rs");
    }

    #[test]
    fn paths_only_dedupes_stable() {
        let rows = vec![
            ("a".into(), "D".into()),
            ("b".into(), "A".into()),
            ("a".into(), "M".into()),
        ];
        assert_eq!(paths_only(&rows), vec!["a".to_string(), "b".to_string()]);
    }

    fn git_ok(repo: &Path, args: &[&str]) {
        let st = Command::new("git")
            .args(args)
            .current_dir(repo)
            .status()
            .expect("git");
        assert!(st.success(), "git {args:?}");
    }

    fn init_repo(repo: &Path) {
        git_ok(repo, &["init", "-b", "main"]);
        git_ok(repo, &["config", "user.email", "aut192@test"]);
        git_ok(repo, &["config", "user.name", "aut192"]);
        // AC-1: no persistir diff.renames; el contraste usa -c solo abajo.
    }

    #[test]
    fn no_renames_flag_neutralizes_diff_renames_true() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        init_repo(repo);

        let old = repo.join("SddIA/tools/_aut192_old.txt");
        fs::create_dir_all(old.parent().unwrap()).unwrap();
        fs::write(&old, "body\n").unwrap();
        git_ok(repo, &["add", "SddIA/tools/_aut192_old.txt"]);
        git_ok(repo, &["commit", "-m", "base", "--no-verify"]);

        git_ok(
            repo,
            &[
                "mv",
                "SddIA/tools/_aut192_old.txt",
                "SddIA/tools/_aut192_new.txt",
            ],
        );
        git_ok(repo, &["commit", "-m", "rename", "--no-verify"]);

        // Sin --no-renames + renames=true → Rxxx (una fila, 3 cols).
        let (raw, code) = git(
            repo,
            &[
                "-c",
                "diff.renames=true",
                "diff",
                "--name-status",
                "--diff-filter=ACMRD",
                "HEAD~1...HEAD",
            ],
        )
        .expect("git diff raw");
        assert_eq!(code, 0);
        assert!(
            raw.lines().any(|l| l.starts_with('R')),
            "esperado Rxxx con renames=true: {raw}"
        );

        // Helper con --no-renames → D + A (ambos paths), aunque config diga renames=true.
        let rows = diff_name_status(repo, DiffMode::Range("HEAD~1...HEAD")).expect("helper");
        let paths = paths_only(&rows);
        assert!(
            paths.contains(&"SddIA/tools/_aut192_old.txt".to_string()),
            "falta old: {paths:?}"
        );
        assert!(
            paths.contains(&"SddIA/tools/_aut192_new.txt".to_string()),
            "falta new: {paths:?}"
        );
        assert!(
            !rows.iter().any(|(_, s)| s == "R"),
            "no debe aparecer status R con --no-renames: {rows:?}"
        );
    }

    #[test]
    fn rename_material_write_and_gate_paths_align_evol_ok() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        init_repo(repo);

        let old_rel = "SddIA/tools/_aut192_mat_old.rs";
        let new_rel = "SddIA/tools/_aut192_mat_new.rs";
        let old = repo.join(old_rel);
        fs::create_dir_all(old.parent().unwrap()).unwrap();
        fs::write(&old, "fn probe() {}\n").unwrap();
        git_ok(repo, &["add", old_rel]);
        git_ok(repo, &["commit", "-m", "material-base", "--no-verify"]);

        // origin/main = base del rango (paridad evolution-write).
        git_ok(repo, &["update-ref", "refs/remotes/origin/main", "HEAD"]);

        git_ok(repo, &["mv", old_rel, new_rel]);
        git_ok(repo, &["commit", "-m", "material-rename", "--no-verify"]);

        let spec = "origin/main...HEAD";
        // Write-style (solo paths) y gate-style (pares) deben coincidir en el set.
        let write_paths = diff_paths_only(repo, DiffMode::Range(spec)).expect("write paths");
        let gate_rows = diff_name_status(repo, DiffMode::Range(spec)).expect("gate rows");
        let gate_paths = paths_only(&gate_rows);
        assert_eq!(write_paths, gate_paths, "write vs gate path set");
        assert!(write_paths.contains(&old_rel.to_string()));
        assert!(write_paths.contains(&new_rel.to_string()));

        // Alta + verdict: relacionado cubre ambos paths del rename → EVOL_OK.
        let evo = "SddIA/evolution";
        let empty_registry = json!({
            "evolution_dir": evo,
            "records": [],
            "index": { "content": "", "rows": [] }
        });
        let alta = sddia_evolution_register::execute(&json!({
            "request": {
                "operation": "alta",
                "tipo_operacion": "modificacion",
                "fecha": "2026-12-21",
                "descripcion_breve": "AUT-192 rename align",
                "relacionado": write_paths,
                "registry": empty_registry,
                "contrato_version": "1.1.2"
            }
        }));
        assert!(alta.success, "alta: {}", alta.message);
        let id = alta.result["id_cambio"].as_str().expect("id");
        let detail = alta.result["detail"].as_str().expect("detail").to_string();
        let index = alta.result["index"].as_str().expect("index").to_string();

        let mut diff_paths: Vec<serde_json::Value> = gate_rows
            .iter()
            .map(|(p, s)| json!({"path": p, "status": s}))
            .collect();
        diff_paths.push(json!({"path": format!("{evo}/{id}.md"), "status": "A"}));

        let registry = json!({
            "evolution_dir": evo,
            "records": [{
                "path": format!("{evo}/{id}.md"),
                "filename": format!("{id}.md"),
                "in_diff": true,
                "diff_status": "A",
                "frontmatter": {
                    "id_cambio": id,
                    "fecha": "2026-12-21",
                    "tipo_operacion": "modificacion",
                    "descripcion_breve": "AUT-192 rename align",
                    "hash_integrity": alta.result["hash_integrity"],
                    "relacionado": write_paths
                },
                "raw": detail
            }],
            "index": { "content": index, "rows": [{"id_cambio": id}] }
        });

        let verdict = sddia_evolution_register::execute(&json!({
            "request": {
                "operation": "verdict",
                "diff": { "paths": diff_paths },
                "registry": registry
            }
        }));
        assert!(verdict.success, "verdict: {} {:?}", verdict.message, verdict.result);
        let codes = verdict.result["reason_codes"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        assert!(
            codes.iter().any(|c| c.as_str() == Some(sddia_evolution_register::REASON_OK)),
            "esperado EVOL_OK: {codes:?}"
        );
        assert!(
            !codes.iter().any(|c| {
                c.as_str() == Some(sddia_evolution_register::REASON_UNREGISTERED)
            }),
            "0 EVOL_MATERIAL_UNREGISTERED: {codes:?}"
        );
        let findings = verdict.result["findings"].as_array().cloned().unwrap_or_default();
        let unreg = findings.iter().filter(|f| {
            f.get("reason_code").and_then(|v| v.as_str())
                == Some(sddia_evolution_register::REASON_UNREGISTERED)
        }).count();
        assert_eq!(unreg, 0, "findings unregistered: {findings:?}");
    }
}
