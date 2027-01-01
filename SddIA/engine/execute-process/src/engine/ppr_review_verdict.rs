//! AUT-141 — dictamen Argos tipado → Imprenta → `validacion.md`.

use sddia_io::{
    materialize_artifact_markdown, reject_source_code_target, ReviewVerdictDto,
};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

use crate::engine::cycle_persist::{PersistRef, RepoArtifactFs};
use sw_cycle_persist::ops::{close_objectives_criteria_from_validacion, ppr_v2_apply_after_verdict};

pub const FRICTION_REVIEW_VERDICT_CONTRACT: &str = "review_verdict_contract_invalid";

fn str_field(v: &Value, key: &str) -> Option<String> {
    v.get(key)
        .and_then(|x| x.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn resolve_workspace(state: &Value, inputs: &Value) -> Option<PathBuf> {
    str_field(state, "workspace_path")
        .or_else(|| {
            state
                .get("workspace")
                .and_then(|w| str_field(w, "workspace_path"))
        })
        .or_else(|| str_field(inputs, "workspace_path"))
        .map(PathBuf::from)
}

fn resolve_persist(state: &Value, inputs: &Value) -> Option<String> {
    str_field(inputs, "persist_ref").or_else(|| str_field(state, "persist_ref"))
}

fn load_review_verdict(path: &Path) -> Result<ReviewVerdictDto, String> {
    let raw = fs::read_to_string(path)
        .map_err(|e| format!("no se pudo leer {}: {e}", path.display()))?;
    let value: Value = serde_json::from_str(&raw)
        .map_err(|e| format!("verdict.json JSON inválido: {e}"))?;
    // Acepta DTO plano o envelope {schema,version,data}.
    let data = if value.get("data").is_some()
        && value
            .get("schema")
            .and_then(|s| s.as_str())
            .map(|s| s == ReviewVerdictDto::SCHEMA_ID)
            .unwrap_or(false)
    {
        value.get("data").cloned().unwrap_or(Value::Null)
    } else {
        value
    };
    let mut dto = ReviewVerdictDto::from_value(&data)?;
    if dto.schema.trim().is_empty() {
        dto.schema = ReviewVerdictDto::SCHEMA_ID.into();
    }
    if dto.version.trim().is_empty() {
        dto.version = ReviewVerdictDto::SCHEMA_VERSION.into();
    }
    if dto.schema != ReviewVerdictDto::SCHEMA_ID {
        return Err(format!(
            "schema inesperado: {} (esperado {})",
            dto.schema,
            ReviewVerdictDto::SCHEMA_ID
        ));
    }
    if dto.global.trim().is_empty() || dto.verdict.trim().is_empty() {
        return Err("global y verdict son obligatorios".into());
    }
    Ok(dto)
}

/// Tras F5: materializa `{persist_ref}/validacion.md` desde `{workspace}/verdict.json`.
pub fn materialize_validacion_after_veredicto(
    repo: &Path,
    state: &mut Value,
    inputs: &Value,
) -> Result<Value, String> {
    let persist = resolve_persist(state, inputs)
        .ok_or_else(|| "persist_ref ausente para materializar validacion.md".to_string())?;
    let ws = resolve_workspace(state, inputs)
        .ok_or_else(|| "workspace_path ausente para leer verdict.json".to_string())?;
    let verdict_path = ws.join("verdict.json");
    if !verdict_path.is_file() {
        return Err(format!(
            "{}: falta verdict.json en {}",
            FRICTION_REVIEW_VERDICT_CONTRACT,
            verdict_path.display()
        ));
    }
    let dto = load_review_verdict(&verdict_path).map_err(|e| {
        format!("{FRICTION_REVIEW_VERDICT_CONTRACT}: {e}")
    })?;
    let artifact = dto.to_imprenta_artifact(&persist);
    reject_source_code_target(&artifact.target_path, &artifact.template_id)?;
    let markdown = materialize_artifact_markdown(&artifact)?;
    if let Some(pref) = PersistRef::parse_existing(persist.trim()).ok() {
        let art_fs = RepoArtifactFs::new(repo);
        if let Some(phase) = ppr_v2_apply_after_verdict(
            &art_fs,
            &pref,
            &persist,
            &markdown,
            &dto.global,
            &dto.verdict,
            &dto.schema,
            &dto.version,
            &dto.checks,
            dto.git_changes.as_deref(),
            &dto.non_blocking_findings,
            dto.branch.clone(),
            inputs,
            state,
        )
        .map_err(|e| format!("{FRICTION_REVIEW_VERDICT_CONTRACT}: {e}"))?
        {
            if dto.global.eq_ignore_ascii_case("APTO") {
                let eid = str_field(inputs, "execution_id")
                    .or_else(|| str_field(state, "execution_id"))
                    .unwrap_or_else(|| "ppr-review-verdict".into());
                let _ = close_objectives_criteria_from_validacion(
                    &art_fs,
                    &pref,
                    "execute-process:ppr-review-verdict",
                    &eid,
                );
            }
            return Ok(phase);
        }
    }
    let out_path = repo.join(
        persist
            .trim()
            .trim_start_matches("./")
            .trim_end_matches('/'),
    )
    .join("validacion.md");
    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("mkdir {}: {e}", parent.display()))?;
    }
    fs::write(&out_path, markdown.as_bytes())
        .map_err(|e| format!("write {}: {e}", out_path.display()))?;

    if let Some(obj) = state.as_object_mut() {
        obj.insert(
            "validacion_imprenta".into(),
            json!({
                "status": "executed",
                "handler": "ppr-validacion-imprenta",
                "target": out_path.to_string_lossy(),
                "schema": dto.schema,
                "version": dto.version,
                "global": dto.global,
                "verdict": dto.verdict,
            }),
        );
        // Alinear estado temprano con el dictamen tipado (sin promover aprobación en abortos).
        if dto.verdict.eq_ignore_ascii_case("aprobado")
            || dto.global.eq_ignore_ascii_case("APTO")
        {
            // No fuerza `verdict=aprobado` aquí; lo hace promote_ppr_verdict_after_veredicto.
        } else {
            obj.insert("argos_verdict".into(), json!("block"));
        }
    }

    Ok(json!({
        "status": "executed",
        "handler": "ppr-validacion-imprenta",
        "persist_ref": persist,
        "validacion_path": out_path.to_string_lossy(),
        "global": dto.global,
        "verdict": dto.verdict,
    }))
}

/// Marca la entrada de fase «Veredicto y bloqueo» como blocked por contrato.
pub fn mark_veredicto_blocked(phase_reports: &mut [Value], err: &str) {
    if let Some(last) = phase_reports.last_mut() {
        if let Some(obj) = last.as_object_mut() {
            obj.insert("status".into(), json!("blocked"));
            obj.insert("friction_id".into(), json!(FRICTION_REVIEW_VERDICT_CONTRACT));
            obj.insert("message".into(), json!(err));
            obj.insert("argos_verdict".into(), json!("block"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::cycle_persist::{PersistKind, PersistRef};
    use std::collections::BTreeMap;
    use uuid::Uuid;

    fn fix(slug: &str) -> String {
        PersistRef::canonical(PersistKind::Fix, slug)
            .unwrap()
            .as_relative_path()
            .to_string()
    }

    #[test]
    fn materialize_roundtrip_colon_in_formal_evidence() {
        let dir = std::env::temp_dir().join(format!("sddia-ppr-imprenta-{}", Uuid::new_v4()));
        let persist_rel = fix("f-imprenta");
        let persist_rel = persist_rel.as_str();
        let ws = dir.join("ws");
        let persist = dir.join(persist_rel);
        fs::create_dir_all(&ws).unwrap();
        fs::create_dir_all(&persist).unwrap();

        let mut checks = BTreeMap::new();
        checks.insert("TECH".into(), "APTO".into());
        let dto = ReviewVerdictDto {
            schema: ReviewVerdictDto::SCHEMA_ID.into(),
            version: ReviewVerdictDto::SCHEMA_VERSION.into(),
            global: "APTO".into(),
            checks,
            git_changes: Some(vec!["a: b: c".into()]),
            branch: Some("fix/aut-141".into()),
            formal_evidence_detail: Some("verify-process-integrity: OK".into()),
            verdict: "aprobado".into(),
            blocking_findings: vec![],
            non_blocking_findings: vec![],
            body_markdown: "# ok\n".into(),
        };
        fs::write(
            ws.join("verdict.json"),
            serde_json::to_vec_pretty(&dto).unwrap(),
        )
        .unwrap();

        let mut state = json!({
            "workspace_path": ws.to_string_lossy(),
            "persist_ref": persist_rel,
        });
        let inputs = json!({ "persist_ref": persist_rel });
        let rep = materialize_validacion_after_veredicto(&dir, &mut state, &inputs).expect("mat");
        assert_eq!(rep["status"], "executed");

        let md = fs::read_to_string(persist.join("validacion.md")).unwrap();
        let end = md.find("\n---\n").expect("fm");
        let yaml = &md[4..end];
        let parsed: serde_yaml::Value = serde_yaml::from_str(yaml).expect("yaml parse");
        assert_eq!(
            parsed
                .get("formal_evidence_detail")
                .and_then(|v| v.as_str()),
            Some("verify-process-integrity: OK")
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_verdict_json_blocks_with_friction() {
        let dir = std::env::temp_dir().join(format!("sddia-ppr-imprenta-miss-{}", Uuid::new_v4()));
        let ws = dir.join("ws");
        fs::create_dir_all(&ws).unwrap();
        let mut state = json!({
            "workspace_path": ws.to_string_lossy(),
            "persist_ref": fix("x"),
        });
        let inputs = json!({ "persist_ref": fix("x") });
        let err = materialize_validacion_after_veredicto(&dir, &mut state, &inputs).unwrap_err();
        assert!(err.contains(FRICTION_REVIEW_VERDICT_CONTRACT), "{err}");
        let _ = fs::remove_dir_all(&dir);
    }
}
