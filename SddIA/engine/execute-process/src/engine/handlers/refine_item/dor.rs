//! Definición de Ready determinista por tipo de ítem (AUT-19).

use std::collections::{HashMap, HashSet};

pub fn required_sections(item_type: &str) -> &'static [&'static str] {
    match item_type {
        "hu" => &[
            "Rol",
            "Necesidad",
            "Valor",
            "Criterios de aceptación",
        ],
        "fix" => &[
            "Síntoma",
            "Reproducción",
            "Impacto",
            "Criterio de cierre",
        ],
        "kaizen" => &["Fricción", "Propuesta", "Métrica de mejora"],
        "deuda" => &["Origen", "Coste de mantenerla", "Propuesta"],
        "spike" => &["Pregunta", "Timebox", "Entregable"],
        _ => &[
            "Objetivo",
            "Alcance",
            "Criterios de aceptación",
            "Dependencias",
        ],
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

/// Huecos de DoR: títulos canónicos ausentes o con cuerpo vacío.
pub fn dor_gaps(item_type: &str, body: &str) -> Vec<String> {
    let mut gaps = Vec::new();
    for sec in required_sections(item_type) {
        if section_body(body, sec).is_none() {
            gaps.push(sec.to_string());
        }
    }
    gaps
}

pub fn dor_ok(item_type: &str, body: &str) -> bool {
    dor_gaps(item_type, body).is_empty()
}

const ITEM_TYPE_ORDER: &[&str] = &["hu", "fix", "kaizen", "deuda", "spike", "pbi"];

/// Tipo: frontmatter `type` → `process: bug-fix` → etiquetas vía manifiesto → claves legadas → `pbi`.
pub fn resolve_item_type(
    fm_type: Option<&str>,
    fm_process: Option<&str>,
    labels: &[String],
    tracker_type_labels: Option<&HashMap<String, String>>,
) -> String {
    if let Some(t) = fm_type.map(str::trim).filter(|s| !s.is_empty()) {
        return t.to_string();
    }
    if fm_process.map(str::trim) == Some("bug-fix") {
        return "fix".to_string();
    }
    let label_set: HashSet<String> = labels
        .iter()
        .map(|l| l.to_lowercase())
        .collect();
    if let Some(map) = tracker_type_labels {
        for key in ITEM_TYPE_ORDER {
            if let Some(display) = map.get(*key) {
                if label_set.contains(&display.to_lowercase()) {
                    return (*key).to_string();
                }
            }
        }
    }
    for key in ITEM_TYPE_ORDER {
        if label_set.contains(*key) {
            return (*key).to_string();
        }
    }
    "pbi".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dor_pbi_requires_four_sections() {
        let body = "## Objetivo\n\nx\n## Alcance\n\ny\n";
        assert!(!dor_ok("pbi", body));
        let full = "## Objetivo\n\nx\n## Alcance\n\ny\n## Criterios de aceptación\n\nz\n## Dependencias\n\nw\n";
        assert!(dor_ok("pbi", full));
    }

    #[test]
    fn type_from_labels() {
        assert_eq!(
            resolve_item_type(None, None, &["fix".into()], None),
            "fix"
        );
        assert_eq!(
            resolve_item_type(Some("spike"), None, &["pbi".into()], None),
            "spike"
        );
    }

    #[test]
    fn aut139_pbi_and_bug_label_resolves_fix_via_manifest() {
        let mut map = HashMap::new();
        map.insert("fix".into(), "Bug".into());
        map.insert("pbi".into(), "Pbi".into());
        assert_eq!(
            resolve_item_type(None, None, &["Pbi".into(), "Bug".into()], Some(&map)),
            "fix"
        );
    }

    #[test]
    fn aut139_bug_fix_process_without_type_resolves_fix() {
        assert_eq!(
            resolve_item_type(None, Some("bug-fix"), &["Pbi".into(), "Bug".into()], None),
            "fix"
        );
    }

    #[test]
    fn aut139_section_body_keeps_h3_under_h2() {
        let body = "## Reproducción\n### Subsección\n\npasos\n## Impacto\n\nnada\n";
        let section = section_body(body, "Reproducción").expect("contenido");
        assert!(section.contains("### Subsección"));
        assert!(section.contains("pasos"));
        assert!(!section.contains("Impacto"));
    }

    #[test]
    fn aut139_dor_ok_fix_with_h3_under_reproduccion() {
        let body = "## Síntoma\n\ns\n## Reproducción\n### Sub\n\ndetalle\n## Impacto\n\ni\n## Criterio de cierre\n\nc\n";
        assert!(dor_ok("fix", body));
        assert!(!dor_gaps("fix", body).iter().any(|g| g == "Reproducción"));
    }
}
