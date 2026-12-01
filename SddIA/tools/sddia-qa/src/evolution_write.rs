//! Host `sddia-qa evolution-write` — orquestación atómica intent → registro v1.1.2.

use crate::resolve::has_flag;
use chrono::Utc;
use execute_process::core::paths::load_paths_config;
use serde_json::{json, Value};
use sddia_evolution_register::execute as register_execute;
use sddia_io::{
    validate_data_against_schema, validate_envelope, ContractError, EvolutionIntentDto,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn emit(body: &Value, code: i32) -> i32 {
    println!("{}", serde_json::to_string(body).unwrap_or_else(|_| "{}".into()));
    code
}

fn fail(code: i32, message: impl Into<String>, reason: &str, extra: Value) -> i32 {
    let mut result = extra;
    if let Some(obj) = result.as_object_mut() {
        obj.insert("reason_codes".into(), json!([reason]));
    } else {
        result = json!({"reason_codes": [reason]});
    }
    emit(
        &json!({
            "meta": {"schemaVersion": "2.0", "entityKind": "tool", "entityId": "sddia-qa"},
            "success": false,
            "exitCode": code,
            "message": message.into(),
            "result": result
        }),
        code,
    )
}

fn contract_fail(err: ContractError) -> i32 {
    fail(
        1,
        err.to_feedback(),
        &err.code,
        json!({
            "schema": err.schema,
            "version": err.version,
            "json_pointer": err.json_pointer
        }),
    )
}

/// Proyecta `change_type` → `tipo_operacion` canónico (D-E2 / evolution_contract §3).
pub fn map_change_type(raw: &str) -> Result<&'static str, String> {
    let t = raw.trim().to_ascii_lowercase();
    match t.as_str() {
        "alta" => Ok("alta"),
        "baja" => Ok("baja"),
        "modificacion" | "modificación" => Ok("modificacion"),
        "feature"
        | "bug-fix"
        | "refactorizacion"
        | "refactorización"
        | "feature-milestone"
        | "process"
        | "type" => Ok("modificacion"),
        "" => Err("change_type vacío".into()),
        other => Err(format!(
            "change_type fuera de mapa tipológico: '{other}' (esperados alta|baja|modificacion o aliases legacy)"
        )),
    }
}

fn derive_descripcion(intent: &EvolutionIntentDto) -> String {
    let title = intent.title.trim();
    let motive = intent.motive.trim();
    if motive.is_empty() {
        title.to_string()
    } else if title.is_empty() {
        motive.to_string()
    } else {
        format!("{title} — {motive}")
    }
}

fn parse_intent(payload: &Value) -> Result<(EvolutionIntentDto, &'static str), ContractError> {
    let env = validate_envelope(payload)?;
    if env.schema != EvolutionIntentDto::SCHEMA_ID {
        return Err(ContractError::new(
            "CONTRACT_SCHEMA_MISMATCH",
            format!(
                "schema esperado {}, recibido {}",
                EvolutionIntentDto::SCHEMA_ID,
                env.schema
            ),
        )
        .with_schema(&env.schema, &env.version)
        .with_pointer("/schema"));
    }
    if env.version != EvolutionIntentDto::SCHEMA_VERSION {
        return Err(ContractError::new(
            "CONTRACT_VERSION_MISMATCH",
            format!(
                "version esperada {}, recibida {}",
                EvolutionIntentDto::SCHEMA_VERSION,
                env.version
            ),
        )
        .with_schema(&env.schema, &env.version)
        .with_pointer("/version"));
    }
    validate_data_against_schema(&env.schema, &env.version, &env.data)?;
    let intent = EvolutionIntentDto::from_value(&env.data).map_err(|e| {
        ContractError::new("CONTRACT_DATA_SHAPE", e)
            .with_schema(&env.schema, &env.version)
            .with_pointer("/data")
    })?;
    let tipo = map_change_type(&intent.change_type).map_err(|e| {
        ContractError::new("CONTRACT_CHANGE_TYPE", e)
            .with_schema(
                EvolutionIntentDto::SCHEMA_ID,
                EvolutionIntentDto::SCHEMA_VERSION,
            )
            .with_pointer("/data/change_type")
    })?;
    Ok((intent, tipo))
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

fn ref_exists(repo: &Path, spec: &str) -> bool {
    git(repo, &["rev-parse", "--verify", "--quiet", spec])
        .map(|(stdout, code)| code == 0 && !stdout.trim().is_empty())
        .unwrap_or(false)
}

fn resolve_range_spec(repo: &Path) -> Result<(String, Value), String> {
    let (mode, git_ref) = if ref_exists(repo, "origin/main") {
        ("origin/main", "origin/main".to_string())
    } else if ref_exists(repo, "main") {
        ("local", "main".to_string())
    } else {
        return Err("faltan refs origin/main y main para rango evolution-write".into());
    };
    let spec = format!("{git_ref}...HEAD");
    Ok((
        spec.clone(),
        json!({"mode": mode, "ref": git_ref, "spec": spec}),
    ))
}

fn material_prefixes(cfg: &Value, evo_rel: &str) -> Vec<String> {
    let evo_norm = evo_rel.trim_end_matches('/');
    let mut prefixes = Vec::new();
    let push_prefix = |raw: &str, prefixes: &mut Vec<String>| {
        let norm = raw.trim().trim_end_matches('/');
        if norm.is_empty() || !norm.starts_with("SddIA/") {
            return;
        }
        if norm == evo_norm || norm.starts_with(&format!("{evo_norm}/")) {
            return;
        }
        prefixes.push(format!("{norm}/"));
    };
    if let Some(dirs) = cfg.get("directories").and_then(|v| v.as_object()) {
        for val in dirs.values() {
            if let Some(s) = val.as_str() {
                push_prefix(s, &mut prefixes);
            } else if let Some(arr) = val.as_array() {
                for item in arr {
                    if let Some(s) = item.as_str() {
                        push_prefix(s, &mut prefixes);
                    }
                }
            }
        }
    }
    prefixes.sort_by_key(|p| std::cmp::Reverse(p.len()));
    prefixes.dedup();
    prefixes
}

fn path_is_material(path: &str, prefixes: &[String], evo_rel: &str) -> bool {
    let p = path.replace('\\', "/");
    let evo = evo_rel.trim_end_matches('/');
    if p == evo || p.starts_with(&format!("{evo}/")) {
        return false; // L-EXCL / L-SELF
    }
    if p == "SddIA/core/eda-coverage.json" {
        return false;
    }
    prefixes.iter().any(|prefix| {
        let base = prefix.trim_end_matches('/');
        p == base || p.starts_with(prefix) || p.starts_with(&format!("{base}/"))
    })
}

/// Deriva `relacionado` material (L-EXCL/L-SELF) desde diff `origin/main...HEAD`.
pub fn derive_relacionado(repo: &Path, cfg: &Value, evo_rel: &str) -> Result<(Vec<String>, Value), String> {
    let (spec, base) = resolve_range_spec(repo)?;
    let (stdout, code) = git(
        repo,
        &["diff", "--name-only", "--diff-filter=ACMRD", &spec],
    )?;
    if code != 0 && stdout.trim().is_empty() {
        return Err("git diff falló".into());
    }
    let prefixes = material_prefixes(cfg, evo_rel);
    let mut paths: Vec<String> = stdout
        .lines()
        .map(|l| l.trim().replace('\\', "/"))
        .filter(|p| !p.is_empty())
        .filter(|p| path_is_material(p, &prefixes, evo_rel))
        .collect();
    paths.sort();
    paths.dedup();
    Ok((paths, base))
}

fn parse_index_rows(content: &str) -> Vec<Value> {
    let mut rows = Vec::new();
    for line in content.lines() {
        let t = line.trim();
        if !t.starts_with('|') || t.contains("---") || t.contains("id_cambio") {
            continue;
        }
        let cols: Vec<&str> = t.split('|').map(str::trim).filter(|s| !s.is_empty()).collect();
        if cols.len() < 5 {
            continue;
        }
        let id = cols[0].trim_matches('`');
        rows.push(json!({
            "id_cambio": id,
            "fecha": cols[1],
            "resumen": cols[2],
            "clase_formato": cols[3],
            "ruta_relativa": cols[4].trim_matches('`')
        }));
    }
    rows
}

fn build_registry(repo: &Path, evo_rel: &str, log_rel: &str) -> Value {
    let evo_prefix = evo_rel.trim_end_matches('/');
    let index_raw = fs::read_to_string(repo.join(log_rel)).unwrap_or_default();
    json!({
        "evolution_dir": evo_prefix,
        "records": [],
        "index": {
            "path": log_rel,
            "content": index_raw,
            "rows": parse_index_rows(&index_raw)
        }
    })
}

/// Persistencia atómica detalle + índice (paridad host gate_evolution::persist).
pub fn persist_atomic(repo: &Path, evo_rel: &str, log_rel: &str, body: &Value) -> Result<(), String> {
    let id = body
        .pointer("/result/id_cambio")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "EVOL_ATOMICITY: result.id_cambio ausente".to_string())?;
    let detail = body
        .pointer("/result/detail")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "EVOL_ATOMICITY: result.detail ausente".to_string())?;
    let index = body
        .pointer("/result/index")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "EVOL_ATOMICITY: result.index ausente".to_string())?;
    let detail_path = repo.join(evo_rel).join(format!("{id}.md"));
    let index_path = repo.join(log_rel);
    let bak = PathBuf::from(format!("{}.bak", index_path.display()));
    if index_path.is_file() {
        fs::copy(&index_path, &bak).map_err(|e| format!("EVOL_ATOMICITY: {e}"))?;
    }
    if let Err(e) = fs::write(&detail_path, detail) {
        let _ = fs::remove_file(&detail_path);
        return Err(format!("EVOL_ATOMICITY: {e}"));
    }
    if let Err(e) = fs::write(&index_path, index) {
        let _ = fs::remove_file(&detail_path);
        if bak.is_file() {
            let _ = fs::rename(&bak, &index_path);
        }
        return Err(format!("EVOL_ATOMICITY: {e}"));
    }
    let _ = fs::remove_file(&bak);
    Ok(())
}

pub fn run(repo: &Path, args: &[String]) -> i32 {
    let dry = has_flag(args, "--dry-run");
    let payload = match sddia_io::read_capsule_json_from_args(args, false) {
        Ok(v) => v,
        Err(e) => return fail(1, e, "EVOL_CUMULO", json!({})),
    };

    let (intent, tipo) = match parse_intent(&payload) {
        Ok(v) => v,
        Err(e) => return contract_fail(e),
    };

    let cfg = match load_paths_config(repo) {
        Ok(c) => c,
        Err(e) => return fail(2, e, "EVOL_CUMULO", json!({})),
    };
    let evo = cfg
        .pointer("/directories/evolution")
        .and_then(|v| v.as_str())
        .unwrap_or("SddIA/evolution");
    let log = cfg
        .pointer("/normative_documents/evolution_log")
        .and_then(|v| v.as_str())
        .unwrap_or("SddIA/evolution/Evolution_log.md");

    let (relacionado, base_resolution) = match derive_relacionado(repo, &cfg, evo) {
        Ok(v) => v,
        Err(e) => return fail(2, format!("EVOL_CUMULO: {e}"), "EVOL_CUMULO", json!({})),
    };

    if relacionado.is_empty() {
        return emit(
            &json!({
                "meta": {"schemaVersion": "2.0", "entityKind": "tool", "entityId": "sddia-qa"},
                "success": true,
                "exitCode": 0,
                "message": "skipped: L-SELF / sin material genómico en rango",
                "result": {
                    "reason_codes": ["EVOL_OK"],
                    "skipped": "L-SELF",
                    "base_resolution": base_resolution,
                    "relacionado": []
                }
            }),
            0,
        );
    }

    let fecha = Utc::now().format("%Y-%m-%d").to_string();
    let desc = derive_descripcion(&intent);
    let summary = intent.impact_summary.trim().to_string();
    let registry = build_registry(repo, evo, log);
    let request = json!({
        "operation": "alta",
        "tipo_operacion": tipo,
        "fecha": fecha,
        "descripcion_breve": desc,
        "relacionado": relacionado,
        "registry": registry,
        "contrato_version": "1.1.2"
    });

    let envelope = register_execute(&json!({"request": request}));
    let body = envelope.to_json();
    let success = body.get("success").and_then(|v| v.as_bool()).unwrap_or(false);
    let idem = body
        .pointer("/result/idempotent")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);

    if success && !dry && !idem {
        if let Err(e) = persist_atomic(repo, evo, log, &body) {
            return fail(2, e, "EVOL_ATOMICITY", json!({}));
        }
    }

    let mut out = body;
    if let Some(result) = out.get_mut("result").and_then(|v| v.as_object_mut()) {
        result.insert("dry_run".into(), json!(dry));
        result.insert("contrato_version".into(), json!("1.1.2"));
        result.insert("change_type".into(), json!(intent.change_type));
        result.insert("tipo_operacion".into(), json!(tipo));
        result.insert("relacionado".into(), json!(relacionado));
        result.insert("base_resolution".into(), base_resolution);
        result.insert("impact_summary".into(), json!(summary));
    }
    let code = out
        .get("exitCode")
        .and_then(|v| v.as_i64())
        .unwrap_or(if success { 0 } else { 2 }) as i32;
    emit(&out, code)
}

#[cfg(test)]
mod evolution_write {
    use super::*;
    use serde_json::json;

    #[test]
    fn map_change_type_canonical_and_legacy() {
        assert_eq!(map_change_type("alta").unwrap(), "alta");
        assert_eq!(map_change_type("baja").unwrap(), "baja");
        assert_eq!(map_change_type("modificacion").unwrap(), "modificacion");
        assert_eq!(map_change_type("feature").unwrap(), "modificacion");
        assert_eq!(map_change_type("bug-fix").unwrap(), "modificacion");
        assert_eq!(map_change_type("refactorizacion").unwrap(), "modificacion");
        assert!(map_change_type("inventado").is_err());
    }

    #[test]
    fn parse_intent_rejects_mechanical_fields() {
        let bad = json!({
            "schema": "sddia.evolution.intent",
            "version": "1.0.0",
            "data": {
                "title": "t",
                "motive": "m",
                "impact_summary": "i",
                "change_type": "modificacion",
                "hash_integrity": "sha256:dead",
                "relacionado": ["SddIA/x"],
                "id_cambio": "11111111-1111-4111-8111-111111111111"
            }
        });
        let err = parse_intent(&bad).expect_err("mecánicos prohibidos");
        assert_eq!(err.code, "CONTRACT_FORBIDDEN_FIELD");
    }

    #[test]
    fn parse_intent_accepts_semantic_only() {
        let ok = json!({
            "schema": "sddia.evolution.intent",
            "version": "1.0.0",
            "data": {
                "title": "MAN-58 write",
                "motive": "determinismo",
                "impact_summary": "cápsula host",
                "change_type": "feature"
            }
        });
        let (intent, tipo) = parse_intent(&ok).expect("intent válido");
        assert_eq!(tipo, "modificacion");
        assert_eq!(intent.title, "MAN-58 write");
    }

    #[test]
    fn atomic_failure_leaves_zero_mutation() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let evo = repo.join("SddIA/evolution");
        fs::create_dir_all(&evo).unwrap();
        let log = evo.join("Evolution_log.md");
        let before = "# index\n";
        fs::write(&log, before).unwrap();
        let body = json!({
            "success": true,
            "result": {
                "id_cambio": "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa",
                "detail": "broken"
            }
        });
        let err = persist_atomic(
            repo,
            "SddIA/evolution",
            "SddIA/evolution/Evolution_log.md",
            &body,
        )
        .expect_err("debe fallar sin index");
        assert!(err.contains("EVOL_ATOMICITY") || err.contains("index"), "{err}");
        assert!(!evo
            .join("aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa.md")
            .is_file());
        assert_eq!(fs::read_to_string(&log).unwrap(), before);
    }

    #[test]
    fn l_excl_filters_evolution_dir() {
        let prefixes = vec!["SddIA/tools/".to_string(), "SddIA/skills/".to_string()];
        assert!(!path_is_material(
            "SddIA/evolution/foo.md",
            &prefixes,
            "SddIA/evolution"
        ));
        assert!(path_is_material(
            "SddIA/tools/sddia-qa/src/main.rs",
            &prefixes,
            "SddIA/evolution"
        ));
    }
}
