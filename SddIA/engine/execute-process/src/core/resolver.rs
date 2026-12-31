use crate::core::parser::load_frontmatter_yaml;
use crate::core::paths::load_paths_config;
use regex::Regex;
use serde_json::{json, Value};
use serde_yaml::Value as YamlValue;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

static INPUT_KEY_RE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();

fn input_key_re() -> &'static Regex {
    INPUT_KEY_RE.get_or_init(|| Regex::new(r#""([A-Za-z_][A-Za-z0-9_]*)"\s*:"#).unwrap())
}

const RUNTIME_INJECTED: &[&str] = &[
    "cumulo_topology",
    "active_norm_pack",
    "active_norms",
    "target_executor_rbac",
];

const DEFAULTABLE: &[&str] = &[
    "persist_ref",
    "base_branch",
    "branch_name",
    "pbi_ref",
    "refined_requirements",
    "description",
    "pr_title",
    "pr_body",
    "target_branch",
    // accept-pr: author se hidrata desde qa-attestation/1.0 (AUT-276).
    "author",
    // pull-request-review v1.1 / genoma: opcional hasta que delivery-close aporte URL
    "pr_url",
    "document_context",
    // process-creator v1.2: ambos son opcionales; la jurisdicción se infiere y el root usa [0].
    "process_jurisdiction",
    "process_domain_root",
    // bug-fix meta-inputs orquestación (AUT-288 / process-contract v1.5.0 universales).
    "tracker_ref",
    "project_slug",
    "resume",
    "stop_after",
    "audit_report_payload",
    "narrative_md",
];

pub type ProcessDef = HashMap<String, YamlValue>;

/// Raíces de resolución process: domain roots (orden Cúmulo) + Core `directories.process`.
pub fn process_search_roots(repo: &Path) -> Result<Vec<PathBuf>, String> {
    let cfg = load_paths_config(repo)?;
    let dirs = cfg.get("directories");
    let mut roots: Vec<PathBuf> = Vec::new();
    if let Some(arr) = dirs
        .and_then(|d| d.get("process_domain_roots"))
        .and_then(|v| v.as_array())
    {
        for item in arr {
            if let Some(rel) = item.as_str() {
                let rel = rel.trim().trim_end_matches('/').replace('\\', "/");
                if !rel.is_empty() {
                    roots.push(repo.join(rel));
                }
            }
        }
    }
    let core_rel = dirs
        .and_then(|d| d.get("process"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim().trim_end_matches('/').replace('\\', "/"))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "SddIA/process".to_string());
    roots.push(repo.join(core_rel));
    Ok(roots)
}

fn resolve_in_root(root: &Path, process_name: &str) -> Result<Option<PathBuf>, String> {
    if !root.is_dir() {
        return Ok(None);
    }
    let direct = root.join(format!("{process_name}.md"));
    if direct.is_file() {
        return Ok(Some(direct));
    }

    let mut by_name: Option<PathBuf> = None;
    let mut by_alias: Option<PathBuf> = None;

    for entry in std::fs::read_dir(root)
        .map_err(|e| format!("read_dir {}: {e}", root.display()))?
    {
        let entry = entry.map_err(|e| format!("read_dir {} entry: {e}", root.display()))?;
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("md") {
            continue;
        }
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
        if stem == "index" || stem == "process-contract" {
            continue;
        }
        let fm = load_frontmatter_yaml(&path)?;
        if yaml_str(&fm, "name").as_deref() == Some(process_name) {
            by_name = Some(path);
            break;
        }
        if by_alias.is_none() {
            if let Some(YamlValue::Sequence(aliases)) = fm.get("aliases") {
                for a in aliases {
                    if a.as_str() == Some(process_name) {
                        by_alias = Some(path.clone());
                        break;
                    }
                }
            }
        }
    }

    Ok(by_name.or(by_alias))
}

pub fn resolve_process_path(repo: &Path, process_name: &str) -> Result<PathBuf, String> {
    let roots = process_search_roots(repo)?;
    for root in roots {
        if let Some(path) = resolve_in_root(&root, process_name)? {
            return Ok(path);
        }
    }
    Err(format!("Proceso no encontrado: {process_name}"))
}

/// Contrato ECST: `events_domain_roots` primero, luego `directories.events`.
pub fn resolve_event_contract(repo: &Path, event_name: &str) -> Result<PathBuf, String> {
    let cfg = load_paths_config(repo)?;
    let dirs = cfg.get("directories");
    let mut roots: Vec<PathBuf> = Vec::new();
    if let Some(arr) = dirs
        .and_then(|d| d.get("events_domain_roots"))
        .and_then(|v| v.as_array())
    {
        for item in arr {
            if let Some(rel) = item.as_str() {
                let rel = rel.trim().trim_end_matches('/').replace('\\', "/");
                if !rel.is_empty() {
                    roots.push(repo.join(rel));
                }
            }
        }
    }
    let core_rel = dirs
        .and_then(|d| d.get("events"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim().trim_end_matches('/').replace('\\', "/"))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "SddIA/events".to_string());
    roots.push(repo.join(core_rel));
    let file = format!("{event_name}.md");
    for root in roots {
        if let Some(found) = find_named_md(&root, &file) {
            return Ok(found);
        }
    }
    Err(format!("Contrato de evento no encontrado: {event_name}"))
}

fn find_named_md(dir: &Path, file: &str) -> Option<PathBuf> {
    if !dir.is_dir() {
        return None;
    }
    let direct = dir.join(file);
    if direct.is_file() {
        return Some(direct);
    }
    let entries = std::fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if let Some(found) = find_named_md(&path, file) {
                return Some(found);
            }
        }
    }
    None
}

pub fn load_process_def(
    repo: &Path,
    process_name: &str,
) -> Result<(String, ProcessDef, Vec<Value>), String> {
    let path = resolve_process_path(repo, process_name)?;
    let fm = load_frontmatter_yaml(&path)?;
    if fm.is_empty() {
        return Err(format!("Frontmatter inválido en {}", path.display()));
    }
    let canonical = yaml_str(&fm, "name")
        .unwrap_or_else(|| path.file_stem().unwrap().to_string_lossy().into_owned());
    let phases: Vec<Value> = match fm.get("phases") {
        Some(YamlValue::Sequence(seq)) => seq
            .iter()
            .filter_map(|v| serde_json::to_value(v).ok())
            .collect(),
        _ => vec![],
    };
    Ok((canonical, fm, phases))
}

fn yaml_str(fm: &ProcessDef, key: &str) -> Option<String> {
    fm.get(key).and_then(|v| v.as_str()).map(str::to_string)
}

pub fn extract_input_keys(process_def: &ProcessDef) -> Vec<String> {
    let raw = process_def
        .get("inputs_schema")
        .or_else(|| process_def.get("inputs"));
    let mut keys = Vec::new();
    match raw {
        Some(YamlValue::Mapping(m)) => {
            for k in m.keys() {
                if let Some(s) = k.as_str() {
                    keys.push(s.to_string());
                }
            }
        }
        Some(YamlValue::Sequence(seq)) => {
            for item in seq {
                match item {
                    YamlValue::Mapping(m) => {
                        for k in m.keys() {
                            if let Some(s) = k.as_str() {
                                keys.push(s.to_string());
                            }
                        }
                    }
                    YamlValue::String(s) => {
                        if let Some(cap) = input_key_re().captures(s) {
                            keys.push(cap[1].to_string());
                        }
                    }
                    _ => {}
                }
            }
        }
        _ => {}
    }
    keys
}

pub fn validate_process_inputs(
    process_def: &ProcessDef,
    process_inputs: &Value,
    canonical: &str,
) -> Result<(), String> {
    validate_process_inputs_ex(process_def, process_inputs, canonical, &[])
}

/// Igual que `validate_process_inputs`, pero trata claves declaradas como opcionales adicionales.
pub fn validate_process_inputs_ex(
    process_def: &ProcessDef,
    process_inputs: &Value,
    canonical: &str,
    also_optional: &[&str],
) -> Result<(), String> {
    let declared = extract_input_keys(process_def);
    if declared.is_empty() {
        return Ok(());
    }
    let injected: HashSet<&str> = RUNTIME_INJECTED.iter().copied().collect();
    let mut defaultable: HashSet<&str> = DEFAULTABLE.iter().copied().collect();
    for key in also_optional {
        defaultable.insert(key);
    }
    let required: Vec<&String> = declared
        .iter()
        .filter(|k| !injected.contains(k.as_str()) && !defaultable.contains(k.as_str()))
        .collect();
    let obj = process_inputs.as_object().ok_or_else(|| {
        format!("process_inputs debe ser objeto JSON para '{canonical}'")
    })?;
    let mut missing: Vec<String> = required
        .iter()
        .filter(|k| {
            obj.get(k.as_str())
                .map(|v| v.is_null() || v.as_str() == Some(""))
                .unwrap_or(true)
        })
        .map(|s| (*s).clone())
        .collect();
    if missing.contains(&"refined_requirements".to_string())
        && obj
            .get("description")
            .and_then(|v| v.as_str())
            .is_some_and(|s| !s.is_empty())
    {
        missing.retain(|k| k != "refined_requirements");
    }
    if !missing.is_empty() {
        return Err(
            serde_json::to_string(&json!({
                "code": "INPUT_VALIDATION",
                "message": format!("Faltan variables obligatorias para proceso '{canonical}'"),
                "missing": missing,
                "declared_inputs": declared,
            }))
            .unwrap_or_else(|_| "INPUT_VALIDATION".into()),
        );
    }
    validate_semantic_from_process_def(process_def, obj)?;
    Ok(())
}

fn input_validation_err(message: impl Into<String>) -> String {
    serde_json::to_string(&json!({
        "code": "INPUT_VALIDATION",
        "message": message.into(),
    }))
    .unwrap_or_else(|_| "INPUT_VALIDATION".into())
}

fn yaml_map_get<'a>(m: &'a serde_yaml::Mapping, key: &str) -> Option<&'a YamlValue> {
    m.get(&YamlValue::String(key.into()))
}

fn yaml_enum_values(rule: &YamlValue) -> Vec<String> {
    let Some(m) = rule.as_mapping() else {
        return vec![];
    };
    match yaml_map_get(m, "values") {
        Some(YamlValue::Sequence(seq)) => seq
            .iter()
            .filter_map(|v| v.as_str().map(str::to_string))
            .collect(),
        _ => vec![],
    }
}

/// Validación semántica genérica desde `input_semantics` del frontmatter del proceso (P7).
pub fn validate_semantic_from_process_def(
    process_def: &ProcessDef,
    obj: &serde_json::Map<String, Value>,
) -> Result<(), String> {
    let Some(specs) = process_def.get("input_semantics") else {
        return Ok(());
    };
    let YamlValue::Mapping(map) = specs else {
        return Ok(());
    };
    for (key, rule) in map {
        let Some(field) = key.as_str() else {
            continue;
        };
        let Some(rule_map) = rule.as_mapping() else {
            continue;
        };
        let kind = yaml_map_get(rule_map, "kind")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        match kind {
            "enum" => {
                let allowed: HashSet<String> = yaml_enum_values(rule).into_iter().collect();
                if allowed.is_empty() {
                    continue;
                }
                let Some(raw) = obj.get(field) else {
                    continue;
                };
                let val = raw.as_str().unwrap_or("").trim();
                if val.is_empty() || !allowed.contains(val) {
                    return Err(input_validation_err(format!(
                        "campo '{field}' fuera de enum declarado"
                    )));
                }
            }
            "array" => {
                let len = yaml_map_get(rule_map, "len")
                    .and_then(|v| v.as_u64())
                    .map(|n| n as usize);
                let unique = yaml_map_get(rule_map, "unique")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                let allowed: HashSet<String> = yaml_enum_values(rule).into_iter().collect();
                let Some(raw) = obj.get(field) else {
                    continue;
                };
                let arr = raw.as_array().ok_or_else(|| {
                    input_validation_err(format!("campo '{field}' debe ser array"))
                })?;
                if let Some(n) = len {
                    if arr.len() != n {
                        return Err(input_validation_err(format!(
                            "campo '{field}' debe tener exactamente {n} elementos"
                        )));
                    }
                }
                let mut seen = HashSet::new();
                for item in arr {
                    let s = item.as_str().unwrap_or("").trim();
                    if !allowed.is_empty() && (s.is_empty() || !allowed.contains(s)) {
                        return Err(input_validation_err(format!(
                            "campo '{field}' contiene valor fuera de enum"
                        )));
                    }
                    if unique && !seen.insert(s.to_string()) {
                        return Err(input_validation_err(format!(
                            "campo '{field}' contiene duplicados"
                        )));
                    }
                }
            }
            _ => {}
        }
    }
    Ok(())
}

pub fn normalize_request(raw: &Value) -> Result<(String, Value), String> {
    let _ = raw;
    Err(
        "Entrada inválida o formato legacy no soportado: use estrictamente \
         --process <nombre> --inputs '<json>'"
            .into(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn write_minimal_process(dir: &Path, name: &str) {
        fs::create_dir_all(dir).unwrap();
        fs::write(
            dir.join(format!("{name}.md")),
            format!(
                "---\nname: \"{name}\"\nuuid: \"00000000-0000-4000-8000-000000000001\"\nversion: \"1.0.0\"\nphases: []\n---\n# {name}\n"
            ),
        )
        .unwrap();
    }

    fn fixture_cumulo(repo: &Path, domain_roots: &[&str]) {
        let core = repo.join("SddIA/core");
        fs::create_dir_all(&core).unwrap();
        let roots_json: Value = domain_roots.iter().map(|s| json!(s)).collect();
        let cfg = json!({
            "version": "1.6.0",
            "directories": {
                "process": "SddIA/process",
                "process_domain_roots": roots_json
            }
        });
        fs::write(
            core.join("cumulo.paths.json"),
            serde_json::to_string_pretty(&cfg).unwrap(),
        )
        .unwrap();
    }

    #[test]
    fn resolves_kalma2_by_filename() {
        let repo = crate::core::repo::find_repo_root().unwrap();
        let path = resolve_process_path(&repo, "kalma2-interact").unwrap();
        assert!(path.ends_with("kalma2-interact.md"));
        assert!(
            path.to_string_lossy().contains("SddIA/process"),
            "Core process must resolve under directories.process"
        );
    }

    #[test]
    fn load_kalma2_def() {
        let repo = crate::core::repo::find_repo_root().unwrap();
        let (name, _, phases) = load_process_def(&repo, "kalma2-interact").unwrap();
        assert_eq!(name, "kalma2-interact");
        assert!(!phases.is_empty());
    }

    #[test]
    fn ac_resolve_domain_root_only() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        let domain = "SddIA/library/codexes/codex-software-engineering/process";
        fixture_cumulo(repo, &[domain]);
        write_minimal_process(&repo.join(domain), "feature");
        // Core process dir ausente de feature — solo domain
        fs::create_dir_all(repo.join("SddIA/process")).unwrap();

        let path = resolve_process_path(repo, "feature").unwrap();
        assert!(
            path.ends_with("codex-software-engineering/process/feature.md"),
            "got {}",
            path.display()
        );
    }

    #[test]
    fn ac_resolve_core_when_absent_from_domain() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        let domain = "SddIA/library/codexes/codex-software-engineering/process";
        fixture_cumulo(repo, &[domain]);
        fs::create_dir_all(repo.join(domain)).unwrap();
        write_minimal_process(&repo.join("SddIA/process"), "kalma2-interact");

        let path = resolve_process_path(repo, "kalma2-interact").unwrap();
        assert!(path.ends_with("SddIA/process/kalma2-interact.md"));
    }

    #[test]
    fn ac_resolve_missing_errors() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        fixture_cumulo(
            repo,
            &["SddIA/library/codexes/codex-software-engineering/process"],
        );
        fs::create_dir_all(repo.join("SddIA/process")).unwrap();
        let err = resolve_process_path(repo, "no-such-process").unwrap_err();
        assert!(err.contains("Proceso no encontrado"));
    }

    #[test]
    fn ac_resolve_domain_precedes_core() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        let domain = "SddIA/library/codexes/codex-software-engineering/process";
        fixture_cumulo(repo, &[domain]);
        write_minimal_process(&repo.join(domain), "feature");
        write_minimal_process(&repo.join("SddIA/process"), "feature");

        let path = resolve_process_path(repo, "feature").unwrap();
        assert!(
            path.to_string_lossy()
                .contains("codex-software-engineering/process"),
            "domain-first; got {}",
            path.display()
        );
    }

    #[test]
    fn ac_resolve_no_single_core_hardcode() {
        let td = tempfile::tempdir().unwrap();
        let repo = td.path();
        // Solo domain root; sin SddIA/process en absoluto
        let domain = "pack/domain-process";
        let core = repo.join("SddIA/core");
        fs::create_dir_all(&core).unwrap();
        fs::write(
            core.join("cumulo.paths.json"),
            serde_json::to_string_pretty(&json!({
                "directories": {
                    "process": "SddIA/process",
                    "process_domain_roots": [domain]
                }
            }))
            .unwrap(),
        )
        .unwrap();
        write_minimal_process(&repo.join(domain), "refactorization");

        let path = resolve_process_path(repo, "refactorization").unwrap();
        assert!(path.ends_with("pack/domain-process/refactorization.md"));
    }

    fn bug_fix_input_def() -> ProcessDef {
        serde_yaml::from_str(
            r#"
inputs:
  - bug_summary: Semilla del defecto
  - cumulo_topology: inyectada
"#,
        )
        .unwrap()
    }

    #[test]
    fn aut237_bug_summary_required_on_fresh_start() {
        let def = bug_fix_input_def();
        let err = validate_process_inputs(&def, &json!({"tracker_ref": "AUT-237"}), "bug-fix")
            .unwrap_err();
        assert!(err.contains("INPUT_VALIDATION"));
        let parsed: Value = serde_json::from_str(&err).unwrap();
        assert_eq!(parsed["missing"], json!(["bug_summary"]));
    }

    #[test]
    fn aut237_bug_summary_waived_on_resume_with_phase_reports() {
        let def = bug_fix_input_def();
        validate_process_inputs_ex(
            &def,
            &json!({"resume": true, "tracker_ref": "AUT-237"}),
            "bug-fix",
            &["bug_summary"],
        )
        .expect("resume con workspace ya materializado");
    }

    #[test]
    fn aut237_bug_summary_still_required_resume_without_waiver_ctx() {
        let def = bug_fix_input_def();
        let err = validate_process_inputs(
            &def,
            &json!({"resume": true, "tracker_ref": "AUT-237"}),
            "bug-fix",
        )
        .unwrap_err();
        assert!(err.contains("INPUT_VALIDATION"));
        let parsed: Value = serde_json::from_str(&err).unwrap();
        assert_eq!(parsed["missing"], json!(["bug_summary"]));
    }

    #[test]
    fn aut237_refined_requirements_defaultable_regression() {
        let def: ProcessDef = serde_yaml::from_str(
            r#"
inputs:
  - refined_requirements: Semilla feature
  - cumulo_topology: inyectada
"#,
        )
        .unwrap();
        validate_process_inputs(
            &def,
            &json!({"description": "alias cubre refined_requirements"}),
            "feature",
        )
        .expect("description alias / DEFAULTABLE intactos");
    }

    #[test]
    fn process_creator_optional_jurisdiction_inputs_are_defaultable() {
        let def: ProcessDef = serde_yaml::from_str(
            r#"
inputs:
  - process_name: "Nombre requerido"
  - process_jurisdiction: "Opcional"
  - process_domain_root: "Opcional"
"#,
        )
        .expect("process def");

        validate_process_inputs(&def, &json!({"process_name": "audit"}), "process-creator")
            .expect("optional creator inputs");
    }

    #[test]
    fn aut288_bug_fix_meta_inputs_are_defaultable() {
        let def: ProcessDef = serde_yaml::from_str(
            r#"
inputs:
  - bug_summary: Semilla del defecto
  - cumulo_topology: inyectada
  - tracker_ref: Referencia opaca tracker; opcional
  - project_slug: Slug proyecto; opcional
  - resume: Reanudar; opcional
"#,
        )
        .expect("process def");

        validate_process_inputs(
            &def,
            &json!({"bug_summary": "semilla fresca sin meta-keys"}),
            "bug-fix",
        )
        .expect("tracker_ref/project_slug/resume DEFAULTABLE (AUT-288)");
    }

  #[test]
    fn semantic_profile_enum_from_input_semantics() {
        let def: ProcessDef = serde_yaml::from_str(
            r#"
inputs:
  - profile: enum a|b
input_semantics:
  profile:
    kind: enum
    values: [alpha, beta]
"#,
        )
        .unwrap();
        let ok = json!({"profile": "alpha"});
        validate_process_inputs(&def, &ok, "any-process").expect("profile válido");
        let bad = json!({"profile": "gamma"});
        assert!(validate_process_inputs(&def, &bad, "any-process").is_err());
    }

    #[test]
    fn semantic_axes_array_len_unique_from_input_semantics() {
        let def: ProcessDef = serde_yaml::from_str(
            r#"
inputs:
  - axes: array
input_semantics:
  axes:
    kind: array
    len: 4
    unique: true
    values: [a, b, c, d]
"#,
        )
        .unwrap();
        validate_process_inputs(
            &def,
            &json!({"axes": ["a", "b", "c", "d"]}),
            "any-process",
        )
        .expect("axes válidos");
        assert!(validate_process_inputs(
            &def,
            &json!({"axes": ["a", "a", "c", "d"]}),
            "any-process",
        )
        .is_err());
        assert!(validate_process_inputs(
            &def,
            &json!({"axes": ["a", "b"]}),
            "any-process",
        )
        .is_err());
    }

    #[test]
    fn process_without_input_semantics_has_no_extra_validation() {
        let def: ProcessDef = serde_yaml::from_str(
            r#"
inputs:
  - foo: bar
"#,
        )
        .unwrap();
        validate_process_inputs(&def, &json!({"foo": "x", "extra": 1}), "generic")
            .expect("sin semántica extra");
    }
}
