use serde_json::{json, Value};
use sddia_io::cycle_emit::{
    emit_artifact_ref_schema, emit_criteria_state_schema, emit_scope_trim_evidence_schema,
    emit_validation_verdict_schema,
};
use sddia_io::{
    emit_evolution_intent_schema, emit_imprenta_artifact_schema,
    emit_process_execution_telemetry_schema, emit_process_fractured_schema,
    emit_process_heartbeat_schema, emit_process_loop_fingerprint_schema, emit_refine_input_schema,
    emit_refine_output_schema, emit_review_verdict_schema, emit_typed_envelope_schema,
    execution_telemetry_schema_catalog, ola0_schema_catalog, process_schema_catalog,
};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

const ENTITY_CONTRACTS: &[&str] = &[
    "SddIA/process/process-contract.md",
    "SddIA/agents/agents-contract.md",
    "SddIA/actions/actions-contract.md",
    "SddIA/skills/skills-contract.md",
    "SddIA/tools/tools-contract.md",
];

const SE_SCHEMA_CATALOG_V2: &[(&str, &str, &str)] = &[
    ("sddia.se.objectives", "2.0.0", "sddia.se.objectives"),
    ("sddia.se.plan", "2.0.0", "sddia.se.plan"),
    ("sddia.se.execution", "2.0.0", "sddia.se.execution"),
    ("sddia.se.validacion", "2.0.0", "sddia.se.validacion"),
];

const CYCLE_SCHEMA_CATALOG: &[(&str, &str, &str)] = &[
    ("sddia.cycle.artifact-ref", "1.0.0", "sddia.cycle.artifact-ref"),
    ("sddia.cycle.criteria-state", "1.0.0", "sddia.cycle.criteria-state"),
    ("sddia.cycle.validation-verdict", "1.0.0", "sddia.cycle.validation-verdict"),
    (
        "sddia.cycle.scope-trim-evidence",
        "1.0.0",
        "sddia.cycle.scope-trim-evidence",
    ),
];

const AUDIT_SCHEMA_CATALOG: &[(&str, &str, &str)] = &[
    ("sddia.audit.report", "1.0.0", "sddia.audit.report"),
];

const TOPOLOGY_CONTRACT_KEYS: &[&str] = &[
    "agents",
    "actions",
    "process",
    "skills",
    "tools",
    "knowledge",
    "patterns",
    "templates",
    "tokens",
    "library_norms",
    "capability_contracts",
    "library_codexes",
    "events",
    "suites",
    "daemons",
    "infrastructure_adapters",
];

fn load_paths(repo: &Path) -> Result<Value, String> {
    let p = repo.join("SddIA/core/cumulo.paths.json");
    let raw = fs::read_to_string(&p).map_err(|e| format!("{p:?}: {e}"))?;
    serde_json::from_str(&raw).map_err(|e| format!("paths JSON: {e}"))
}

fn strip_vendor_extensions(schema: &Value) -> Value {
    let mut v = schema.clone();
    if let Some(obj) = v.as_object_mut() {
        obj.remove("x-sddia");
    }
    v
}

fn schema_parity(file: &Value, emitted: &Value) -> Result<(), String> {
    let file = strip_vendor_extensions(file);
    let req_disk: BTreeSet<String> = file
        .get("required")
        .and_then(|v| v.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    let req_emit: BTreeSet<String> = emitted
        .get("required")
        .and_then(|v| v.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    if req_disk != req_emit {
        return Err(format!(
            "required distinto: disco={req_disk:?} emitido={req_emit:?}"
        ));
    }
    let keys_disk: BTreeSet<String> = file
        .get("properties")
        .and_then(|v| v.as_object())
        .map(|m| m.keys().cloned().collect())
        .unwrap_or_default();
    let keys_emit: BTreeSet<String> = emitted
        .get("properties")
        .and_then(|v| v.as_object())
        .map(|m| m.keys().cloned().collect())
        .unwrap_or_default();
    if keys_disk != keys_emit {
        return Err(format!(
            "properties keys distinto: disco={keys_disk:?} emitido={keys_emit:?}"
        ));
    }
    Ok(())
}

fn check_entity_schema_pointers(repo: &Path, errors: &mut Vec<String>) {
    for rel in ENTITY_CONTRACTS {
        let path = repo.join(rel);
        let raw = match fs::read_to_string(&path) {
            Ok(s) => s,
            Err(e) => {
                errors.push(format!("{rel}: {e}"));
                continue;
            }
        };
        for key in ["input_schema", "output_schema"] {
            if !raw.contains(key) {
                errors.push(format!("{rel}: falta campo declarativo {key}"));
            }
        }
        for needle in [
            "SddIA/contracts/sddia.envelope.schema.json",
            "SddIA/contracts/imprenta.artifact.schema.json",
        ] {
            if !raw.contains(needle) {
                errors.push(format!("{rel}: falta puntero a {needle}"));
            }
        }
    }
}

fn check_topology_contracts_map(paths: &Value, errors: &mut Vec<String>) {
    let contracts = paths
        .get("contracts")
        .and_then(|v| v.as_object())
        .cloned()
        .unwrap_or_default();
    for key in TOPOLOGY_CONTRACT_KEYS {
        if !contracts.contains_key(*key) {
            errors.push(format!("contracts topológico: falta clave histórica '{key}'"));
        }
    }
}

fn emit_for(schema_id: &str, version: &str) -> Result<Value, String> {
    match (schema_id, version) {
        ("sddia.envelope", "1.0.0") => Ok(emit_typed_envelope_schema()),
        ("imprenta.artifact", "1.0.0") => Ok(emit_imprenta_artifact_schema()),
        ("sddia.agent.review-verdict", "1.0.0") => Ok(emit_review_verdict_schema()),
        ("sddia.agent.refine-input", "1.0.0") => Ok(emit_refine_input_schema()),
        ("sddia.agent.refine-output", "1.0.0") => Ok(emit_refine_output_schema()),
        ("sddia.evolution.intent", "1.0.0") => Ok(emit_evolution_intent_schema()),
        ("sddia.cycle.artifact-ref", "1.0.0") => Ok(emit_artifact_ref_schema()),
        ("sddia.cycle.criteria-state", "1.0.0") => Ok(emit_criteria_state_schema()),
        ("sddia.cycle.validation-verdict", "1.0.0") => Ok(emit_validation_verdict_schema()),
        ("sddia.cycle.scope-trim-evidence", "1.0.0") => Ok(emit_scope_trim_evidence_schema()),
        ("sddia.process.heartbeat", "1.0.0") => Ok(emit_process_heartbeat_schema()),
        ("sddia.process.fractured", "1.1.0") => Ok(emit_process_fractured_schema()),
        ("sddia.process.loop-fingerprint", "1.0.0") => {
            Ok(emit_process_loop_fingerprint_schema())
        }
        ("sddia.process.execution-telemetry", "1.1.0") => {
            Ok(emit_process_execution_telemetry_schema())
        }
        ("sddia.se.objectives", "2.0.0") => Ok(sw_cycle_persist::emit_objectives_schema()),
        ("sddia.se.plan", "2.0.0") => Ok(sw_cycle_persist::emit_plan_schema()),
        ("sddia.se.execution", "2.0.0") => Ok(sw_cycle_persist::emit_execution_schema()),
        ("sddia.se.validacion", "2.0.0") => Ok(sw_cycle_persist::emit_validacion_schema()),
        ("sddia.audit.report", "1.0.0") => Ok(sddia_audit_contracts::emit_audit_report_schema()),
        _ => Err(format!("catálogo desconocido: {schema_id}@{version}")),
    }
}

fn check_catalog(
    contracts_dir: &Path,
    catalog: &[(&str, &str, &str)],
    errors: &mut Vec<String>,
    checked: &mut usize,
) {
    for (schema_id, version, stem) in catalog {
        let path = contracts_dir.join(format!("{stem}.schema.json"));
        if !path.is_file() {
            errors.push(format!("schema ausente: {path:?}"));
            continue;
        }
        let disk: Value = match fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|s| serde_json::from_str(&s).map_err(|e| e.to_string()))
        {
            Ok(v) => v,
            Err(e) => {
                errors.push(format!("{path:?}: {e}"));
                continue;
            }
        };

        let emitted = match emit_for(schema_id, version) {
            Ok(v) => v,
            Err(e) => {
                errors.push(e);
                continue;
            }
        };

        if let Err(e) = schema_parity(&disk, &emitted) {
            errors.push(format!("{schema_id}@{version}: {e}"));
        }
        *checked += 1;
    }
}

pub fn run(repo: &Path, json_out: bool) -> i32 {
    let mut errors: Vec<String> = Vec::new();
    let paths = match load_paths(repo) {
        Ok(v) => v,
        Err(e) => {
            if json_out {
                println!(
                    "{}",
                    serde_json::to_string(&json!({"ok": false, "errors": [e]})).unwrap()
                );
            } else {
                eprintln!("{e}");
            }
            return 1;
        }
    };

    let contracts_dir = paths
        .get("directories")
        .and_then(|d| d.get("contracts"))
        .and_then(|v| v.as_str())
        .map(|s| repo.join(s.trim_start_matches("./")))
        .unwrap_or_else(|| repo.join("SddIA/contracts"));

    if !contracts_dir.is_dir() {
        errors.push(format!(
            "directories.contracts ausente o no es directorio: {}",
            contracts_dir.display()
        ));
    }

    let family = contracts_dir.join("contracts-contract.md");
    if !family.is_file() {
        errors.push(format!(
            "falta contracts-contract.md en {}",
            contracts_dir.display()
        ));
    }

    let mut checked = 0usize;
    check_catalog(
        &contracts_dir,
        ola0_schema_catalog(),
        &mut errors,
        &mut checked,
    );
    check_catalog(
        &contracts_dir,
        CYCLE_SCHEMA_CATALOG,
        &mut errors,
        &mut checked,
    );
    check_catalog(
        &contracts_dir,
        SE_SCHEMA_CATALOG_V2,
        &mut errors,
        &mut checked,
    );
    check_catalog(
        &contracts_dir,
        process_schema_catalog(),
        &mut errors,
        &mut checked,
    );
    check_catalog(
        &contracts_dir,
        execution_telemetry_schema_catalog(),
        &mut errors,
        &mut checked,
    );
    check_catalog(
        &contracts_dir,
        AUDIT_SCHEMA_CATALOG,
        &mut errors,
        &mut checked,
    );

    check_entity_schema_pointers(repo, &mut errors);
    check_topology_contracts_map(&paths, &mut errors);

    let ok = errors.is_empty();
    let payload = json!({
        "ok": ok,
        "checked_schemas": checked,
        "contracts_dir": contracts_dir.strip_prefix(repo).unwrap_or(&contracts_dir).to_string_lossy(),
        "errors": errors,
    });

    if json_out {
        println!("{}", serde_json::to_string(&payload).unwrap_or_default());
    } else if !ok {
        for e in payload["errors"].as_array().unwrap_or(&vec![]) {
            eprintln!("{}", e.as_str().unwrap_or(""));
        }
    }

    if ok {
        if !json_out {
            eprintln!("verify-contracts-parity: ok ({checked} schemas)");
        }
        0
    } else {
        1
    }
}
