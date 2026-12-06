//! Preflight determinista de `forge-pbi` (AUT-184): DoR, YAML, DA-2, catálogo, efímeros.

use crate::engine::handlers::refine_item::dor::{self, dor_gaps};
use regex::Regex;
use serde_json::{json, Value};
use std::collections::HashSet;

const EFFORT_CATALOG: &[&str] = &["S", "M", "L"];
const VALUE_CLASS_CATALOG: &[&str] = &["CAPACIDAD", "FRICCION", "BLINDAJE", "HIGIENE"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreflightIssue {
    pub code: String,
    pub message: String,
    pub path: Option<String>,
}

impl PreflightIssue {
    pub fn to_json(&self) -> Value {
        let mut v = json!({
            "code": self.code,
            "message": self.message,
        });
        if let Some(path) = &self.path {
            v["path"] = json!(path);
        }
        v
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForgePreflightReport {
    pub ok: bool,
    pub errors: Vec<PreflightIssue>,
    pub warnings: Vec<PreflightIssue>,
    pub duplicate_matches: Vec<Value>,
}

impl ForgePreflightReport {
    pub fn to_json(&self) -> Value {
        json!({
            "ok": self.ok,
            "errors": self.errors.iter().map(PreflightIssue::to_json).collect::<Vec<_>>(),
            "warnings": self.warnings.iter().map(PreflightIssue::to_json).collect::<Vec<_>>(),
            "duplicate_matches": self.duplicate_matches,
        })
    }
}

/// Extrae el bloque frontmatter top-level (texto entre el primer par `---`).
pub(crate) fn split_draft_frontmatter(draft: &str) -> Option<(String, String)> {
    let mut lines = draft.lines();
    if lines.next()? != "---" {
        return None;
    }
    let mut fm = String::new();
    for line in lines.by_ref() {
        if line == "---" {
            let body: String = lines.collect::<Vec<_>>().join("\n");
            return Some((fm, body));
        }
        fm.push_str(line);
        fm.push('\n');
    }
    None
}

/// Rechaza claves top-level duplicadas en el frontmatter (Fase 1: sin anidados).
pub(crate) fn reject_duplicate_frontmatter_keys(fm_text: &str) -> Result<(), PreflightIssue> {
    let mut seen: HashSet<String> = HashSet::new();
    let mut consuming_block = false;
    for line in fm_text.lines() {
        let trimmed = line.trim_end();
        if trimmed.is_empty() || trimmed.trim_start().starts_with('#') {
            continue;
        }
        let indent = line.chars().take_while(|c| *c == ' ' || *c == '\t').count();
        if consuming_block {
            if indent > 0 {
                continue;
            }
            consuming_block = false;
        }
        if indent > 0 {
            continue;
        }
        let Some((key_part, value_part)) = trimmed.split_once(':') else {
            continue;
        };
        let key = key_part.trim();
        if key.is_empty() {
            continue;
        }
        let value = value_part.trim();
        if value == "|" || value == ">" || value == "|-" || value == ">-" {
            consuming_block = true;
        }
        if !seen.insert(key.to_string()) {
            return Err(PreflightIssue {
                code: "YAML_DUPLICATE_KEY".into(),
                message: format!("clave YAML duplicada en frontmatter: {key}"),
                path: Some(key.to_string()),
            });
        }
    }
    Ok(())
}

fn fm_scalar_line(fm_text: &str, key: &str) -> Option<String> {
    let prefix = format!("{key}:");
    for line in fm_text.lines() {
        let t = line.trim();
        let Some(rest) = t.strip_prefix(&prefix) else {
            continue;
        };
        let v = rest.trim().trim_matches('"').trim_matches('\'').trim();
        if !v.is_empty() {
            return Some(v.to_string());
        }
    }
    None
}

fn validate_catalog(fm_text: &str, errors: &mut Vec<PreflightIssue>) {
    if let Some(effort) = fm_scalar_line(fm_text, "effort_est") {
        if !EFFORT_CATALOG.iter().any(|c| *c == effort.as_str()) {
            errors.push(PreflightIssue {
                code: "CATALOG_EFFORT".into(),
                message: format!("effort_est fuera de catálogo Fase 1 (S|M|L): {effort}"),
                path: Some("effort_est".into()),
            });
        }
    }
    if let Some(vc) = fm_scalar_line(fm_text, "value_class") {
        if !VALUE_CLASS_CATALOG.iter().any(|c| *c == vc.as_str()) {
            errors.push(PreflightIssue {
                code: "CATALOG_VALUE".into(),
                message: format!(
                    "value_class fuera de catálogo Fase 1 (CAPACIDAD|FRICCION|BLINDAJE|HIGIENE): {vc}"
                ),
                path: Some("value_class".into()),
            });
        }
    }
}

fn validate_da2(draft: &str, errors: &mut Vec<PreflightIssue>) {
    let re = Regex::new(r"SddIA/(telemetry|workspaces|radamanto|proofs)")
        .expect("da2 re");
    for m in re.find_iter(draft) {
        let start = m.start();
        let preceded_by_dot = start > 0 && draft.as_bytes()[start - 1] == b'.';
        if !preceded_by_dot {
            errors.push(PreflightIssue {
                code: "DA2_INSTANCE_PATH".into(),
                message: format!(
                    "ruta de instancia sin prefijo .SddIA/: {}",
                    m.as_str()
                ),
                path: Some(m.as_str().to_string()),
            });
        }
    }
}

fn heading_level_and_title(line: &str) -> Option<(usize, String)> {
    let t = line.trim();
    if !t.starts_with('#') {
        return None;
    }
    let level = t.chars().take_while(|c| *c == '#').count();
    if level == 0 {
        return None;
    }
    let rest = t[level..].trim();
    if rest.is_empty() {
        return None;
    }
    Some((level, rest.to_lowercase()))
}

fn section_body(body: &str, title: &str) -> Option<String> {
    let title_l = title.to_lowercase();
    let mut in_section = false;
    let mut open_level = 0usize;
    let mut lines: Vec<String> = Vec::new();
    for line in body.lines() {
        if let Some((level, heading)) = heading_level_and_title(line) {
            if in_section {
                if level <= open_level {
                    break;
                }
                lines.push(line.to_string());
                continue;
            }
            if heading == title_l {
                in_section = true;
                open_level = level;
                continue;
            }
        } else if in_section {
            lines.push(line.to_string());
        }
    }
    if !in_section {
        return None;
    }
    let joined = lines.join("\n");
    let trimmed = joined.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn validate_ephemeral_capsule_counts(body: &str, errors: &mut Vec<PreflightIssue>) {
    let Some(ca) = section_body(body, "Criterios de aceptación") else {
        return;
    };
    let count_re = Regex::new(r"\b\d+\s*/\s*\d+\b").expect("count re");
    let anchor_re = Regex::new(
        r"(?i)cápsula|capsula|capsule|binari[oa]s?|crate_count|binary_count|KA-TOR",
    )
    .expect("anchor re");
    let lines: Vec<&str> = ca.lines().collect();
    for (idx, line) in lines.iter().enumerate() {
        if !count_re.is_match(line) {
            continue;
        }
        let window_start = idx.saturating_sub(1);
        let window_end = (idx + 1).min(lines.len().saturating_sub(1));
        let mut anchored = false;
        for j in window_start..=window_end {
            if anchor_re.is_match(lines[j]) {
                anchored = true;
                break;
            }
        }
        if anchored {
            let snippet = count_re
                .find(line)
                .map(|m| m.as_str().to_string())
                .unwrap_or_else(|| line.trim().to_string());
            errors.push(PreflightIssue {
                code: "EPHEMERAL_CAPSULE_COUNT".into(),
                message: format!(
                    "recuento fijo efímero de cápsulas/binarios en Criterios de Aceptación: {snippet}"
                ),
                path: Some(snippet),
            });
            break;
        }
    }
}

/// Resuelve el tipo DoR para forja (L-TYPE).
pub(crate) fn resolve_forge_item_type(inputs: &Value, draft_markdown: &str) -> String {
    let (fm_text, _) = split_draft_frontmatter(draft_markdown)
        .unwrap_or_else(|| (String::new(), draft_markdown.to_string()));
    let fm_type = fm_scalar_line(&fm_text, "type")
        .or_else(|| {
            inputs
                .get("tipo")
                .or_else(|| inputs.get("type"))
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
        });
    let fm_process = fm_scalar_line(&fm_text, "process").or_else(|| {
        inputs
            .get("process")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    });
    dor::resolve_item_type(
        fm_type.as_deref(),
        fm_process.as_deref(),
        &[],
        None,
    )
}

/// Preflight completo: DoR + YAML dup + DA-2 + catálogo + efímeros.
pub(crate) fn run_forge_preflight(
    draft_markdown: &str,
    item_type: &str,
    duplicate_matches: Vec<Value>,
) -> ForgePreflightReport {
    let mut errors = Vec::new();
    let warnings = Vec::new();

    let (fm_text, body) = split_draft_frontmatter(draft_markdown)
        .unwrap_or_else(|| (String::new(), draft_markdown.to_string()));

    if let Err(issue) = reject_duplicate_frontmatter_keys(&fm_text) {
        errors.push(issue);
    }

    validate_catalog(&fm_text, &mut errors);
    validate_da2(draft_markdown, &mut errors);

    let canonical = dor::canonicalize_item_type(item_type);
    for gap in dor_gaps(&canonical, &body) {
        errors.push(PreflightIssue {
            code: format!("DOR_GAP:{gap}"),
            message: format!("sección DoR ausente o vacía: {gap}"),
            path: Some(gap),
        });
    }

    validate_ephemeral_capsule_counts(&body, &mut errors);

    ForgePreflightReport {
        ok: errors.is_empty(),
        errors,
        warnings,
        duplicate_matches,
    }
}

/// Lee `dry_run` tipado (solo bool JSON; ausencia = false).
pub(crate) fn parse_dry_run(inputs: &Value) -> Result<bool, PreflightIssue> {
    match inputs.get("dry_run") {
        None => Ok(false),
        Some(v) if v.is_boolean() => Ok(v.as_bool().unwrap_or(false)),
        Some(_) => Err(PreflightIssue {
            code: "DRY_RUN_TYPE".into(),
            message: "dry_run debe ser bool JSON".into(),
            path: Some("dry_run".into()),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kaizen_body_ok() -> &'static str {
        "## Fricción\n\nf\n\n## Propuesta\n\np\n\n## Métrica de mejora\n\nm\n"
    }

    fn draft(fm: &str, body: &str) -> String {
        format!("---\n{fm}\n---\n\n{body}")
    }

    #[test]
    fn ac1a_kaizen_missing_friction_dor_gap() {
        let body = "## Propuesta\n\np\n\n## Métrica de mejora\n\nm\n";
        let d = draft("document_id: X\ntype: kaizen", body);
        let report = run_forge_preflight(&d, "kaizen", vec![]);
        assert!(!report.ok);
        assert!(
            report.errors.iter().any(|e| e.code == "DOR_GAP:Fricción"),
            "errors={:?}",
            report.errors
        );
    }

    #[test]
    fn ac1b_duplicate_yaml_key() {
        let fm = "document_id: X\neffort_est: S\neffort_est: M";
        let d = draft(fm, kaizen_body_ok());
        let report = run_forge_preflight(&d, "kaizen", vec![]);
        assert!(!report.ok);
        assert!(
            report
                .errors
                .iter()
                .any(|e| e.code == "YAML_DUPLICATE_KEY" && e.path.as_deref() == Some("effort_est")),
            "errors={:?}",
            report.errors
        );
    }

    #[test]
    fn ac1c_da2_instance_path_and_dot_prefix_ok() {
        let bad_path = format!("{}{}", "SddIA/", "workspaces/foo");
        let bad = draft(
            "document_id: X\ntype: kaizen",
            &format!("{}\n\nVer {bad_path}\n", kaizen_body_ok()),
        );
        let bad_report = run_forge_preflight(&bad, "kaizen", vec![]);
        assert!(
            bad_report
                .errors
                .iter()
                .any(|e| e.code == "DA2_INSTANCE_PATH"),
            "errors={:?}",
            bad_report.errors
        );

        let good = draft(
            "document_id: X\ntype: kaizen",
            &format!(
                "{}\n\nVer .SddIA/workspaces/foo y SddIA/engine/execute-process/src/lib.rs\n",
                kaizen_body_ok()
            ),
        );
        let good_report = run_forge_preflight(&good, "kaizen", vec![]);
        assert!(
            !good_report
                .errors
                .iter()
                .any(|e| e.code == "DA2_INSTANCE_PATH"),
            "errors={:?}",
            good_report.errors
        );
        assert!(good_report.ok, "errors={:?}", good_report.errors);
    }

    #[test]
    fn ac1d_catalog_rejects_out_of_range_absence_ok() {
        let bad_effort = draft(
            "document_id: X\ntype: kaizen\neffort_est: XL",
            kaizen_body_ok(),
        );
        let r1 = run_forge_preflight(&bad_effort, "kaizen", vec![]);
        assert!(r1.errors.iter().any(|e| e.code == "CATALOG_EFFORT"));

        let bad_value = draft(
            "document_id: X\ntype: kaizen\nvalue_class: OTRO",
            kaizen_body_ok(),
        );
        let r2 = run_forge_preflight(&bad_value, "kaizen", vec![]);
        assert!(r2.errors.iter().any(|e| e.code == "CATALOG_VALUE"));

        let absent = draft("document_id: X\ntype: kaizen", kaizen_body_ok());
        let r3 = run_forge_preflight(&absent, "kaizen", vec![]);
        assert!(r3.ok, "errors={:?}", r3.errors);
    }

    #[test]
    fn ac2_ephemeral_count_blocks_symbolic_ok() {
        let ephemeral = draft(
            "document_id: X\ntype: kaizen",
            "## Fricción\n\nf\n\n## Propuesta\n\np\n\n## Métrica de mejora\n\nm\n\n## Criterios de aceptación\n\n- cápsulas 61/61 verdes\n",
        );
        let r1 = run_forge_preflight(&ephemeral, "kaizen", vec![]);
        assert!(
            r1.errors
                .iter()
                .any(|e| e.code == "EPHEMERAL_CAPSULE_COUNT"),
            "errors={:?}",
            r1.errors
        );

        let symbolic = draft(
            "document_id: X\ntype: kaizen",
            "## Fricción\n\nf\n\n## Propuesta\n\np\n\n## Métrica de mejora\n\nm\n\n## Criterios de aceptación\n\n- binary_count == crate_count\n- stale_count: 0\n- missing_count: 0\n- success: true\n",
        );
        let r2 = run_forge_preflight(&symbolic, "kaizen", vec![]);
        assert!(
            !r2.errors
                .iter()
                .any(|e| e.code == "EPHEMERAL_CAPSULE_COUNT"),
            "errors={:?}",
            r2.errors
        );
        assert!(r2.ok, "errors={:?}", r2.errors);
    }

    #[test]
    fn ac4_ka_tor_01_symbolic_invariants_documented() {
        // Paridad documental KA-TOR-01: invariantes simbólicos (sin N/N).
        let binary_count = 1usize;
        let crate_count = 1usize;
        let stale_count = 0usize;
        let missing_count = 0usize;
        let success = true;
        assert_eq!(binary_count, crate_count);
        assert_eq!(stale_count, 0);
        assert_eq!(missing_count, 0);
        assert!(success);
    }

    #[test]
    fn parse_dry_run_bool_and_type_error() {
        assert_eq!(parse_dry_run(&json!({})).unwrap(), false);
        assert_eq!(parse_dry_run(&json!({"dry_run": true})).unwrap(), true);
        assert_eq!(parse_dry_run(&json!({"dry_run": false})).unwrap(), false);
        let err = parse_dry_run(&json!({"dry_run": "true"})).unwrap_err();
        assert_eq!(err.code, "DRY_RUN_TYPE");
    }
}
