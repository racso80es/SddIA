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

fn path_is_material(path: &str, evo_rel: &str) -> bool {
    let p = path.replace('\\', "/");
    let evo = evo_rel.trim_end_matches('/');
    if !p.starts_with("SddIA/") {
        return false;
    }
    if p == evo || p.starts_with(&format!("{evo}/")) {
        return false; // L-EXCL / L-SELF
    }
    if p == "SddIA/core/eda-coverage.json" {
        return false;
    }
    true
}

/// Deriva `relacionado` material (L-EXCL/L-SELF) desde diff `origin/main...HEAD`.
pub fn derive_relacionado(repo: &Path, _cfg: &Value, evo_rel: &str) -> Result<(Vec<String>, Value), String> {
    let (spec, base) = resolve_range_spec(repo)?;
    let (stdout, code) = git(
        repo,
        &["diff", "--name-only", "--diff-filter=ACMRD", &spec],
    )?;
    if code != 0 && stdout.trim().is_empty() {
        return Err("git diff falló".into());
    }
    let diff_all: Vec<String> = stdout
        .lines()
        .map(|l| l.trim().replace('\\', "/"))
        .filter(|p| !p.is_empty())
        .collect();
    let mut paths: Vec<String> = diff_all
        .iter()
        .filter(|p| path_is_material(p, evo_rel))
        .cloned()
        .collect();
    let complements =
        sddia_evolution_register::suggest_relacionado_complements(&diff_all, &paths);
    paths.extend(complements);
    paths.sort();
    paths.dedup();
    Ok((paths, base))
}

fn build_registry(repo: &Path, evo_rel: &str, log_rel: &str) -> Result<(Value, String), String> {
    let (spec, _) = resolve_range_spec(repo)?;
    let registry =
        crate::gate_evolution::build_registry_branch_range(repo, evo_rel, log_rel, &spec);
    Ok((registry, spec))
}

fn material_paths_in_range(repo: &Path, evo_rel: &str) -> Result<Vec<String>, String> {
    let (spec, _) = resolve_range_spec(repo)?;
    let (stdout, code) = git(
        repo,
        &["diff", "--name-only", "--diff-filter=ACMRD", &spec],
    )?;
    if code != 0 && stdout.trim().is_empty() {
        return Err("git diff name-only falló".into());
    }
    let mut paths: Vec<String> = stdout
        .lines()
        .map(|l| l.trim().replace('\\', "/"))
        .filter(|p| path_is_material(p, evo_rel))
        .collect();
    let diff_all: Vec<String> = stdout
        .lines()
        .map(|l| l.trim().replace('\\', "/"))
        .filter(|p| !p.is_empty())
        .collect();
    paths.extend(sddia_evolution_register::suggest_relacionado_complements(
        &diff_all,
        &paths,
    ));
    paths.sort();
    paths.dedup();
    Ok(paths)
}

fn material_already_covered(repo: &Path, evo_rel: &str, log_rel: &str) -> Result<bool, String> {
    let material = material_paths_in_range(repo, evo_rel)?;
    if material.is_empty() {
        return Ok(false);
    }
    let (registry, _) = build_registry(repo, evo_rel, log_rel)?;
    Ok(sddia_evolution_register::material_fully_registered(
        &registry, &material, true,
    ))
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

    let (registry, _) = match build_registry(repo, evo, log) {
        Ok(v) => v,
        Err(e) => return fail(2, format!("EVOL_CUMULO: {e}"), "EVOL_CUMULO", json!({})),
    };
    match material_already_covered(repo, evo, log) {
        Ok(true) => {
            return emit(
                &json!({
                    "meta": {"schemaVersion": "2.0", "entityKind": "tool", "entityId": "sddia-qa"},
                    "success": true,
                    "exitCode": 0,
                    "message": "idempotent: diff material ya cubierto por evolution existente",
                    "result": {
                        "reason_codes": [sddia_evolution_register::REASON_OK],
                        "idempotent": true,
                        "base_resolution": base_resolution,
                        "relacionado": relacionado
                    }
                }),
                0,
            );
        }
        Ok(false) => {}
        Err(e) => {
            return fail(2, format!("EVOL_CUMULO: {e}"), "EVOL_CUMULO", json!({}));
        }
    }

    let fecha = Utc::now().format("%Y-%m-%d").to_string();
    let desc = derive_descripcion(&intent);
    let summary = intent.impact_summary.trim().to_string();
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
    use std::io::Write;
    use std::path::PathBuf;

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
        assert!(!path_is_material("SddIA/evolution/foo.md", "SddIA/evolution"));
        assert!(path_is_material(
            "SddIA/engine/execute-process/src/lib.rs",
            "SddIA/evolution"
        ));
        assert!(!path_is_material("docs/foo.md", "SddIA/evolution"));
    }

    #[test]
    fn aut244_second_evolution_write_is_idempotent_after_commit() {
        use std::process::Command;
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(|p| p.parent())
            .and_then(|p| p.parent())
            .expect("repo root")
            .to_path_buf();
        let id = format!("aut244-{}", uuid::Uuid::new_v4());
        let wt = root.join("target").join("aut244-evo-test").join(&id);
        let _ = fs::remove_dir_all(&wt);
        assert!(
            Command::new("git")
                .args(["worktree", "add", "-q", wt.to_str().unwrap(), "HEAD"])
                .current_dir(&root)
                .status()
                .unwrap()
                .success()
        );
        let probe = wt.join("SddIA/tools/_aut244_evo_test_probe.txt");
        fs::create_dir_all(probe.parent().unwrap()).unwrap();
        fs::write(&probe, "p\n").unwrap();
        assert!(Command::new("git")
            .args(["add", "SddIA/tools/_aut244_evo_test_probe.txt"])
            .current_dir(&wt)
            .status()
            .unwrap()
            .success());
        assert!(Command::new("git")
            .args([
                "-c",
                "user.email=t@test",
                "-c",
                "user.name=t",
                "commit",
                "-m",
                "probe",
                "--no-verify",
            ])
            .current_dir(&wt)
            .status()
            .unwrap()
            .success());
        let intent = json!({
            "schema": "sddia.evolution.intent",
            "version": "1.0.0",
            "data": {
                "title": "aut244",
                "motive": "test",
                "impact_summary": "AUT-244",
                "change_type": "modificacion"
            }
        });
        let raw = serde_json::to_string(&intent).unwrap();
        let qa = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/release/sddia-qa");
        let qa = if qa.is_file() {
            qa
        } else {
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/debug/sddia-qa")
        };
        if !qa.is_file() {
            let _ = Command::new("git")
                .args(["worktree", "remove", "-f", wt.to_str().unwrap()])
                .current_dir(&root)
                .status();
            eprintln!("skip: build release sddia-qa primero");
            return;
        }
        let mut child = Command::new(&qa)
            .args(["evolution-write", "--json"])
            .current_dir(&wt)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.as_mut().unwrap().write_all(raw.as_bytes()).unwrap();
        let out1 = child.wait_with_output().unwrap();
        let body1: Value = serde_json::from_slice(&out1.stdout).unwrap();
        assert!(body1.get("success").and_then(|v| v.as_bool()) == Some(true), "{body1}");
        assert!(
            body1.pointer("/result/idempotent").and_then(|v| v.as_bool()) != Some(true),
            "primera pasada no idempotente: {body1}"
        );
        assert!(Command::new("git")
            .args(["add", "SddIA/evolution"])
            .current_dir(&wt)
            .status()
            .unwrap()
            .success());
        assert!(Command::new("git")
            .args([
                "-c",
                "user.email=t@test",
                "-c",
                "user.name=t",
                "commit",
                "-m",
                "evo",
                "--no-verify",
            ])
            .current_dir(&wt)
            .status()
            .unwrap()
            .success());
        let mut child2 = Command::new(&qa)
            .args(["evolution-write", "--json"])
            .current_dir(&wt)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        child2.stdin.as_mut().unwrap().write_all(raw.as_bytes()).unwrap();
        let out2 = child2.wait_with_output().unwrap();
        let body2: Value = serde_json::from_slice(&out2.stdout).unwrap();
        let _ = Command::new("git")
            .args(["worktree", "remove", "-f", wt.to_str().unwrap()])
            .current_dir(&root)
            .status();
        assert_eq!(
            body2.get("message").and_then(|v| v.as_str()),
            Some("idempotent: diff material ya cubierto por evolution existente"),
            "body2={body2}"
        );
        assert_eq!(
            body2.pointer("/result/idempotent").and_then(|v| v.as_bool()),
            Some(true)
        );
    }
}
