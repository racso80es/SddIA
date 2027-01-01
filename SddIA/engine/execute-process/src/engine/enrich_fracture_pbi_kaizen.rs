//! Handler nativo `enrich-fracture-pbi-kaizen` — síntesis Mayeuta sobre PBI Cúmulo (D-P6T.1).

use crate::core::fracture_pbi::{
    fracture_trace_hash, resolve_enrich_target, scan_fracture_ledger, slugify_process_name,
};
use crate::core::fracture_signatures::{
    build_match_surfaces, extract_evidence_lines, load_fracture_catalog,
    resolve_refined_diagnosis, shared_default_catalog, signature_matches_mayeuta,
    DccMatchContext, Diagnosis, FractureCatalog,
};
use std::collections::HashSet;
use chrono::Utc;
use serde_json::{json, Value};
use std::fs;
use std::path::Path;
use uuid::Uuid;

use super::fractal::{load_fractal_dirs, write_fractal_event};

fn required_str(inputs: &Value, key: &str) -> Result<String, String> {
    match inputs.get(key).and_then(|v| v.as_str()) {
        Some(s) if !s.trim().is_empty() => Ok(s.trim().to_string()),
        _ => Err(format!("{key} es obligatorio (string)")),
    }
}

fn optional_str(inputs: &Value, key: &str) -> Option<String> {
    inputs
        .get(key)
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn verdict_label(v: &str) -> &str {
    match v {
        "new_norm" => "Nueva norma o endurecimiento normativo",
        "refactor_tool" => "Refactor de herramienta / cápsula / handler lab",
        "prompt_adjustment" => "Ajuste de prompt o regla operador IA",
        "process_fix" => "Corrección de proceso oficial",
        other => other,
    }
}

fn build_kaizen_section(
    classification: &str,
    primary_id: Option<&str>,
    evidence: &[String],
    secondary: &[String],
    diagnosis: &Diagnosis,
    verdict: &str,
    extra_proposals: &[(String, String)],
) -> String {
    let root_md = format!("- {}", diagnosis.root_cause);
    let mut meta = format!(
        "- **Clasificación:** `{classification}`\n",
        classification = classification
    );
    if let Some(id) = primary_id {
        meta.push_str(&format!("- **Firma:** `{id}`\n"));
    }
    if !evidence.is_empty() {
        let ev = evidence.join(" / ");
        meta.push_str(&format!("- **Evidencia:** `{ev}`\n"));
    }
    if !secondary.is_empty() {
        meta.push_str(&format!(
            "- **Señales secundarias:** `{}`\n",
            secondary.join("`, `")
        ));
    }
    let proposal_md = std::iter::once(format!(
        "- **{}:** {}",
        verdict_label(verdict),
        diagnosis.proposal
    ))
    .chain(
        extra_proposals
            .iter()
            .map(|(v, p)| format!("- **{}:** {p}", verdict_label(v))),
    )
    .collect::<Vec<_>>()
    .join("\n");

    format!(
        r#"## Conclusión Analítica y Propuesta Evolutiva

*(Síntesis Mayeuta — Kintsugi async)*

{meta}
### Diagnóstico de causa raíz

{root_md}

### Veredicto evolutivo

**{verdict_label}** (`{verdict}`)

### Propuestas

{proposal_md}

> Mayeuta transforma la fractura en deuda accionable; el Vértice Biológico valida antes de ejecutar."#,
        verdict_label = verdict_label(verdict),
    )
}

/// Paridad `execute-action.py::_analyze_fracture_kaizen` → (veredicto, root_md, section, unclassified).
pub fn analyze_fracture_kaizen(
    process_name: &str,
    error_trace: &str,
    attempted_action: &str,
    agent_emitter: &str,
) -> (String, String, String, bool) {
    analyze_fracture_kaizen_with_options(
        process_name,
        error_trace,
        attempted_action,
        agent_emitter,
        None,
        None,
    )
}

pub fn analyze_fracture_kaizen_with_options(
    process_name: &str,
    error_trace: &str,
    attempted_action: &str,
    agent_emitter: &str,
    friction_id: Option<&str>,
    catalog: Option<&FractureCatalog>,
) -> (String, String, String, bool) {
    let catalog = match catalog {
        Some(c) => c,
        None => shared_default_catalog(),
    };
    let surfaces = build_match_surfaces(process_name, error_trace, attempted_action, true);
    let ctx = DccMatchContext {
        process_name,
        attempted_action,
        status: "",
        error_trace,
        report_friction_id: None,
        report_error_code: None,
    };

    if let Some(fid) = friction_id.filter(|id| catalog.catalog_contains_id(id)) {
        let sig = catalog.get(fid).expect("catalog id");
        let diagnosis = sig.diagnosis.clone().unwrap_or_else(|| Diagnosis {
            root_cause: sig.id.clone(),
            verdict: "process_fix".into(),
            proposal: "Revisar catálogo.".into(),
        });
        let evidence = extract_evidence_lines(&surfaces.error_trace_norm, 2);
        let section = build_kaizen_section(
            "structured",
            Some(fid),
            &evidence,
            &[],
            &diagnosis,
            &diagnosis.verdict,
            &[],
        );
        let root_md = format!("- {}", diagnosis.root_cause);
        return (diagnosis.verdict.clone(), root_md, section, false);
    }

    let mut matched: Vec<String> = Vec::new();
    let mut matched_set = HashSet::new();
    for sig in catalog.signatures() {
        if sig.refine_only {
            continue;
        }
        if signature_matches_mayeuta(catalog, sig, &surfaces, &ctx, &matched_set) {
            matched.push(sig.id.clone());
            matched_set.insert(sig.id.clone());
        }
    }

    let unclassified = matched.is_empty();
    if unclassified {
        let root = format!(
            "Causa raíz no clasificada automáticamente para `{process_name}`; requiere laudo humano."
        );
        let diagnosis = Diagnosis {
            root_cause: root,
            verdict: "process_fix".into(),
            proposal: format!(
                "Auditar proceso `{process_name}`, acción `{attempted_action}` y emisor `{agent_emitter}`."
            ),
        };
        let section = build_kaizen_section(
            "unclassified",
            None,
            &[],
            &[],
            &diagnosis,
            "process_fix",
            &[],
        );
        let root_md = format!("- {}", diagnosis.root_cause);
        return ("process_fix".into(), root_md, section, true);
    }

    let primary_id = matched[0].clone();
    let secondary = matched.iter().skip(1).cloned().collect::<Vec<_>>();
    let primary_sig = catalog.get(&primary_id).expect("primary sig");
    let (effective_id, diagnosis) = if !primary_sig.refine.is_empty() {
        resolve_refined_diagnosis(catalog, primary_sig, &surfaces, &ctx)
    } else {
        (
            primary_sig.id.clone(),
            primary_sig.diagnosis.clone().unwrap_or_else(|| Diagnosis {
                root_cause: primary_sig.id.clone(),
                verdict: "process_fix".into(),
                proposal: "Revisar catálogo.".into(),
            }),
        )
    };
    let verdict = diagnosis.verdict.clone();
    let evidence = extract_evidence_lines(&surfaces.error_trace_norm, 2);
    let section = build_kaizen_section(
        "signature",
        Some(&effective_id),
        &evidence,
        &secondary,
        &diagnosis,
        &verdict,
        &[],
    );
    let root_md = format!("- {}", diagnosis.root_cause);
    (verdict, root_md, section, false)
}


fn iso_now() -> String {
    Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

fn emit_clarification_requested(
    repo: &Path,
    target_rel: &str,
    process_name: &str,
    trace_hash: &str,
    attempted_action: &str,
    agent_emitter: &str,
) {
    let orch_dir = load_fractal_dirs(repo).1;
    let event = json!({
        "event_id": Uuid::new_v4().to_string(),
        "event_type": "Fracture_Clarification_Requested",
        "event_family": "orchestration",
        "timestamp": iso_now(),
        "emitter_agent": "enrich-fracture-pbi-kaizen",
        "payload": {
            "fracture_pbi_path": target_rel,
            "process_name": process_name,
            "error_trace_hash": trace_hash,
            "attempted_action": attempted_action,
            "agent_emitter": agent_emitter,
        },
        "delivery_state": {},
    });
    if let Err(e) = write_fractal_event(repo, &event, &orch_dir) {
        eprintln!("[enrich-fracture-pbi-kaizen] fail-soft Fracture_Clarification_Requested: {e}");
    }
}

/// Paridad `execute-action.py::_upsert_fracture_kaizen_section`.
pub fn upsert_fracture_kaizen_section(content: &str, section: &str) -> String {
    const MARKER: &str = "## Conclusión Analítica y Propuesta Evolutiva";

    if let Some((before, after)) = content.split_once(MARKER) {
        let remainder = after.find("\n## ").map(|i| &after[i..]).unwrap_or("");
        let before = before.trim_end();
        if remainder.is_empty() {
            format!("{before}\n\n{section}\n")
        } else {
            format!("{before}\n\n{section}{remainder}")
        }
    } else {
        format!("{}\n\n{section}\n", content.trim_end())
    }
}

fn enrich_notice(base: &str, fallback: Option<&str>) -> String {
    match fallback {
        Some(err) => format!("{base}; catálogo por defecto: {err}"),
        None => base.to_string(),
    }
}

fn catalog_for_enrich(repo: &Path) -> (FractureCatalog, Option<String>) {
    match load_fracture_catalog(repo) {
        Ok(catalog) => (catalog, None),
        Err(err) => (shared_default_catalog().clone(), Some(err)),
    }
}

/// Ejecuta `enrich-fracture-pbi-kaizen` (paridad `execute-action.py::_run_enrich_fracture_pbi_kaizen`).
pub fn run(repo: &Path, inputs: &Value) -> Result<Value, String> {
    let process_name = required_str(inputs, "process_name")?;
    let error_trace = required_str(inputs, "error_trace")?;
    let agent_emitter = required_str(inputs, "agent_emitter")?;
    let attempted_action = required_str(inputs, "attempted_action")?;

    let bound = super::project_binding::inputs_with_self_hosted_slug(repo, inputs)?;
    let trace_hash = fracture_trace_hash(&error_trace);
    let fracture_process = slugify_process_name(&process_name);

    if let Some(issue) = optional_str(&bound, "tracker_ref").or_else(|| {
        optional_str(&bound, "target_path")
            .filter(|p| !p.contains('/') && !p.ends_with(".md"))
    }) {
        if let Some(tc) = super::project_binding::tracker_config_for_inputs(repo, &bound)? {
            let (catalog, catalog_fallback) = catalog_for_enrich(repo);
            let (verdict, _, section, unclassified) = analyze_fracture_kaizen_with_options(
                &process_name,
                &error_trace,
                &attempted_action,
                &agent_emitter,
                optional_str(&bound, "friction_id").as_deref(),
                Some(&catalog),
            );
            let tool = super::handlers::tracker_stamp::lifecycle_tool_name(repo)?;
            super::capsules::invoke_tool_for_process(
                repo,
                &tool,
                &json!({
                    "request": {
                        "operation": "create_comment",
                        "issue_ref": issue,
                        "body": section,
                        "project_id": tc.project_id,
                    }
                }),
                Some("enrich-fracture-pbi-kaizen"),
            )?;
            return Ok(json!({
                "success": true,
                "target_path": issue,
                "issue_ref": issue,
                "message": enrich_notice("issue enriquecido", catalog_fallback.as_deref()),
                "evolution_verdict": verdict,
                "unclassified": unclassified,
            }));
        }
    }

    let scan = scan_fracture_ledger(repo)?;
    let hinted = optional_str(&bound, "cumulo_pbi_path").or_else(|| {
        optional_str(&bound, "target_path").filter(|p| p.contains('/') || p.ends_with(".md"))
    });

    let target_rel = match resolve_enrich_target(
        repo,
        &scan,
        hinted.as_deref(),
        &trace_hash,
        &fracture_process,
    ) {
        Some(rel) => rel,
        None => {
            return Ok(json!({
                "success": true,
                "reason": "no_target",
                "message": "no_target",
            }));
        }
    };

    let (catalog, catalog_fallback) = catalog_for_enrich(repo);
    let friction_id = optional_str(&bound, "friction_id");
    let target = repo.join(&target_rel);
    if super::project_binding::tracker_config_for_inputs(repo, &bound)?.is_some() && !target.is_file() {
        return Ok(json!({
            "success": true,
            "reason": "no_target",
            "message": "no_target",
        }));
    }
    let (verdict, _, section, unclassified) = analyze_fracture_kaizen_with_options(
        &process_name,
        &error_trace,
        &attempted_action,
        &agent_emitter,
        friction_id.as_deref(),
        Some(&catalog),
    );
    let content = fs::read_to_string(&target).map_err(|e| e.to_string())?;
    fs::write(&target, upsert_fracture_kaizen_section(&content, &section))
        .map_err(|e| e.to_string())?;

    if unclassified {
        emit_clarification_requested(
            repo,
            &target_rel,
            &process_name,
            &trace_hash,
            &attempted_action,
            &agent_emitter,
        );
    }

    Ok(json!({
        "success": true,
        "target_path": target_rel,
        "message": enrich_notice(
            "PBI enriquecido con síntesis Kaizen",
            catalog_fallback.as_deref(),
        ),
        "evolution_verdict": verdict,
        "unclassified": unclassified,
    }))
}
