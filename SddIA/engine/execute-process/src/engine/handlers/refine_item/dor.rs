//! Definición de Ready determinista por tipo de ítem (AUT-19).
//! Evidencia técnica locked / erosión (AUT-140 H2).
//! AUT-309: allowlist de tracker_refs declarados en frontmatter.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use regex::Regex;

pub const FRICTION_EVIDENCE_EROSION: &str = "EVIDENCE_EROSION_DETECTED";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LockedEvidence {
    pub paths: Vec<String>,
    pub line_refs: Vec<String>,
    pub shas: Vec<String>,
    pub symbols: Vec<String>,
    pub tracker_refs: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EvidenceErosion {
    pub missing: Vec<String>,
    pub injected_tracker_refs: Vec<String>,
}

impl LockedEvidence {
    /// Concatena todas las familias en orden estable, sin repetir el mismo string entre familias.
    pub fn all_tokens(&self) -> Vec<String> {
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        for token in self
            .paths
            .iter()
            .chain(self.line_refs.iter())
            .chain(self.shas.iter())
            .chain(self.symbols.iter())
            .chain(self.tracker_refs.iter())
        {
            if seen.insert(token.clone()) {
                out.push(token.clone());
            }
        }
        out
    }
}

fn collect_sorted_unique(iter: impl IntoIterator<Item = String>) -> Vec<String> {
    iter.into_iter().collect::<BTreeSet<_>>().into_iter().collect()
}

fn trim_path_punct(s: &str) -> String {
    s.trim_end_matches(|c| matches!(c, '.' | ',' | ';' | ')' | ']' | '`'))
        .to_string()
}

/// Extrae evidencia técnica locked desde un cuerpo markdown.
pub fn extract_locked_evidence(body: &str) -> LockedEvidence {
    // Alternancia con `.SddIA` primero para no erosionar el punto inicial (AUT-175 / DA-2).
    let path_re = Regex::new(r"(?:\.SddIA|SddIA)(?:/[\w.\-]+)+").expect("path re");
    let line_re = Regex::new(r"L\d+(?:[-–—]\d+)?|l\.\d+(?:-\d+)?").expect("line re");
    let sha_re = Regex::new(r"\b[0-9a-fA-F]{7,40}\b").expect("sha re");
    let symbol_re =
        Regex::new(r"`([A-Za-z_][A-Za-z0-9_:/\.\-]*)`").expect("symbol re");
    let tracker_re = Regex::new(r"\b(?:AUT|MAN)-\d+\b").expect("tracker re");

    let paths = collect_sorted_unique(
        path_re
            .find_iter(body)
            .map(|m| trim_path_punct(m.as_str()))
            .filter(|s| s.contains('/')),
    );
    let line_refs = collect_sorted_unique(line_re.find_iter(body).map(|m| m.as_str().to_string()));
    let shas = collect_sorted_unique(sha_re.find_iter(body).map(|m| m.as_str().to_string()));
    let symbols =
        collect_sorted_unique(symbol_re.captures_iter(body).map(|c| c[1].to_string()));
    let tracker_refs =
        collect_sorted_unique(tracker_re.find_iter(body).map(|m| m.as_str().to_string()));

    LockedEvidence {
        paths,
        line_refs,
        shas,
        symbols,
        tracker_refs,
    }
}

/// Normaliza tokens tracker (`AUT|MAN-\d+`): trim, extrae matches, dedupe ordenado.
pub fn normalize_tracker_ref_tokens(
    iter: impl IntoIterator<Item = impl AsRef<str>>,
) -> Vec<String> {
    let tracker_re = Regex::new(r"\b(?:AUT|MAN)-\d+\b").expect("tracker re");
    collect_sorted_unique(iter.into_iter().flat_map(|s| {
        tracker_re
            .find_iter(s.as_ref())
            .map(|m| m.as_str().to_string())
            .collect::<Vec<_>>()
    }))
}

/// Copia locked con `tracker_refs` = unión body-locked ∪ refs adicionales (DTO / materialize).
pub fn with_additional_tracker_refs(
    locked: &LockedEvidence,
    extra: &[String],
) -> LockedEvidence {
    let mut out = locked.clone();
    out.tracker_refs = normalize_tracker_ref_tokens(
        out.tracker_refs
            .iter()
            .chain(extra.iter())
            .map(String::as_str),
    );
    out
}

/// Comprueba que la evidencia locked sigue presente y no hay refs de tracker inyectadas.
/// `additional_allowed_tracker_refs`: refs declaradas en frontmatter (`depends_on` / `tracker_ref`)
/// que NO entran en el universo `missing` pero sí en el allowlist de inyección (AUT-309).
pub fn assert_evidence_preserved(
    locked: &LockedEvidence,
    body: &str,
    additional_allowed_tracker_refs: &[String],
) -> Result<(), EvidenceErosion> {
    let missing: Vec<String> = locked
        .all_tokens()
        .into_iter()
        .filter(|t| !body.contains(t.as_str()))
        .collect();

    let tracker_re = Regex::new(r"\b(?:AUT|MAN)-\d+\b").expect("tracker re");
    let allowed: HashSet<String> = locked
        .tracker_refs
        .iter()
        .cloned()
        .chain(normalize_tracker_ref_tokens(
            additional_allowed_tracker_refs.iter().map(String::as_str),
        ))
        .collect();
    let injected_tracker_refs = collect_sorted_unique(
        tracker_re
            .find_iter(body)
            .map(|m| m.as_str().to_string())
            .filter(|r| !allowed.contains(r)),
    );

    if missing.is_empty() && injected_tracker_refs.is_empty() {
        Ok(())
    } else {
        Err(EvidenceErosion {
            missing,
            injected_tracker_refs,
        })
    }
}

/// Sección markdown con cada token locked fenceado en su propia línea (round-trip con `symbol_re`).
pub fn format_locked_evidence_section(locked: &LockedEvidence) -> String {
    let mut out = String::from("## Evidencia técnica (locked)\n\n");
    for token in locked.all_tokens() {
        out.push('`');
        out.push_str(&token);
        out.push_str("`\n");
    }
    out
}

/// Materializa el cuerpo refinado con secciones canónicas + evidencia locked.
pub fn materialize_refined_body(
    item_type: &str,
    sections: &BTreeMap<String, String>,
    locked: &LockedEvidence,
) -> String {
    let mut out = String::new();
    let canonical_type = canonicalize_item_type(item_type);
    for title in required_sections(&canonical_type) {
        let content = sections
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(title))
            .map(|(_, v)| v.as_str())
            .unwrap_or("");
        out.push_str("## ");
        out.push_str(title);
        out.push_str("\n\n");
        out.push_str(content);
        out.push_str("\n\n");
    }
    out.push_str(&format_locked_evidence_section(locked));
    out
}

pub fn required_sections(item_type: &str) -> &'static [&'static str] {
    match canonicalize_item_type(item_type).as_str() {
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

/// Alias de defecto (`bug` / `fix`) → tipo DoR canónico `fix` (AUT-175).
pub fn canonicalize_item_type(item_type: &str) -> String {
    let t = item_type.trim();
    if t.eq_ignore_ascii_case("bug") || t.eq_ignore_ascii_case("fix") {
        "fix".to_string()
    } else {
        t.to_string()
    }
}

/// Tipo: frontmatter `type` → `process: bug-fix` → etiquetas vía manifiesto → claves legadas → `pbi`.
pub fn resolve_item_type(
    fm_type: Option<&str>,
    fm_process: Option<&str>,
    labels: &[String],
    tracker_type_labels: Option<&HashMap<String, String>>,
) -> String {
    if let Some(t) = fm_type.map(str::trim).filter(|s| !s.is_empty()) {
        return canonicalize_item_type(t);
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

    #[test]
    fn aut175_type_bug_canonicalizes_to_fix() {
        assert_eq!(canonicalize_item_type("bug"), "fix");
        assert_eq!(canonicalize_item_type("Bug"), "fix");
        assert_eq!(canonicalize_item_type("fix"), "fix");
        assert_eq!(
            resolve_item_type(Some("bug"), Some("bug-fix"), &[], None),
            "fix"
        );
        assert_eq!(
            canonicalize_item_type("bug"),
            canonicalize_item_type("fix")
        );
    }

    #[test]
    fn aut175_dor_profile_bug_matches_item_type_fix() {
        let body = "## Síntoma\n\ns\n## Reproducción\n\nr\n## Impacto\n\ni\n## Criterio de cierre\n\nc\n";
        assert!(dor_ok("bug", body));
        assert_eq!(required_sections("bug"), required_sections("fix"));
        assert_eq!(
            canonicalize_item_type("bug"),
            canonicalize_item_type("fix")
        );
        let msg = format!(
            "dor_profile '{}' no coincide con item_type '{}'",
            "bug",
            "fix"
        );
        // Tras canónica, no debe considerarse colisión.
        assert_eq!(
            canonicalize_item_type("bug"),
            canonicalize_item_type("fix"),
            "no colisión: {msg}"
        );
    }

    #[test]
    fn aut175_extract_preserves_dot_sddia_prefix() {
        let body = "\
Evidencia:\n\
.SddIA/lab-linear-store.json\n\
.SddIA/projects/linear-e2e-ac7.md\n\
También SddIA/engine/execute-process/src/lib.rs\n";
        let locked = extract_locked_evidence(body);
        assert!(
            locked
                .paths
                .iter()
                .any(|p| p == ".SddIA/lab-linear-store.json"),
            "paths={:?}",
            locked.paths
        );
        assert!(
            locked
                .paths
                .iter()
                .any(|p| p == ".SddIA/projects/linear-e2e-ac7.md"),
            "paths={:?}",
            locked.paths
        );
        assert!(
            !locked
                .paths
                .iter()
                .any(|p| p == "SddIA/lab-linear-store.json"),
            "no truncar lab-linear-store: {:?}",
            locked.paths
        );
        assert!(
            !locked
                .paths
                .iter()
                .any(|p| p == "SddIA/projects/linear-e2e-ac7.md"),
            "no truncar linear-e2e: {:?}",
            locked.paths
        );
        assert!(
            locked
                .paths
                .iter()
                .any(|p| p.starts_with("SddIA/engine/")),
            "no-regresión paths canónicos: {:?}",
            locked.paths
        );
    }

    #[test]
    fn aut140_t136_erosion_missing_ranges_and_shas() {
        let original = "\
## Reproducción\n\
Ver L1074–L1080 y L305–L332.\n\
Commits 98fef9d393b60b1fdbefff36f42d4b64abde6abf y \
b5bfd99f61e1d5b5f5e467481728dfd587555ad5.\n";
        let locked = extract_locked_evidence(original);
        assert!(!locked.line_refs.is_empty());
        assert!(!locked.shas.is_empty());
        let eroded = "## Reproducción\n\nPasos genéricos sin rangos ni shas.\n";
        let err = assert_evidence_preserved(&locked, eroded, &[]).expect_err("erosión");
        assert!(
            !err.missing.is_empty(),
            "expected missing tokens, got {err:?}"
        );
        assert!(
            err.missing.iter().any(|m| m.contains('L') || m.chars().all(|c| c.is_ascii_hexdigit())),
            "missing should include line refs or shas: {:?}",
            err.missing
        );
    }

    #[test]
    fn aut140_t136_preserved_with_locked_reinjection() {
        let original = "\
## Reproducción\n\
Ver L1074–L1080 y L305–L332.\n\
Commits 98fef9d393b60b1fdbefff36f42d4b64abde6abf y \
b5bfd99f61e1d5b5f5e467481728dfd587555ad5.\n";
        let locked = extract_locked_evidence(original);
        let mut sections = BTreeMap::new();
        sections.insert("Síntoma".into(), "s".into());
        sections.insert("Reproducción".into(), "detalle".into());
        sections.insert("Impacto".into(), "i".into());
        sections.insert("Criterio de cierre".into(), "c".into());
        let body = materialize_refined_body("fix", &sections, &locked);
        assert_evidence_preserved(&locked, &body, &[]).expect("preserved");
    }

    #[test]
    fn aut140_t137_erosion_missing_l_refs_and_symbols() {
        let original = "\
Fallo en `action_context` y `suite_name` cerca de l.313 y l.663.\n\
También `run_suite` y `expect_status`.\n";
        let locked = extract_locked_evidence(original);
        assert!(locked.line_refs.iter().any(|r| r == "l.313"));
        assert!(locked.line_refs.iter().any(|r| r == "l.663"));
        assert!(locked.symbols.iter().any(|s| s == "action_context"));
        assert!(locked.symbols.iter().any(|s| s == "suite_name"));
        let eroded = "## Reproducción\n\nSin refs ni símbolos.\n";
        let err = assert_evidence_preserved(&locked, eroded, &[]).expect_err("erosión");
        assert!(!err.missing.is_empty());
        assert!(
            err.missing.iter().any(|m| m.starts_with("l.") || m == "action_context"),
            "missing={:?}",
            err.missing
        );
    }

    #[test]
    fn aut140_t146_injected_aut_ref_fails() {
        let locked = LockedEvidence {
            paths: vec![],
            line_refs: vec![],
            shas: vec![],
            symbols: vec![],
            tracker_refs: vec!["AUT-140".into()],
        };
        let body = "Texto válido AUT-140 pero también menciona AUT-147 por error.\n";
        let err = assert_evidence_preserved(&locked, body, &[]).expect_err("inyección");
        assert!(
            err.injected_tracker_refs.iter().any(|r| r == "AUT-147"),
            "injected={:?}",
            err.injected_tracker_refs
        );
    }

    #[test]
    fn aut140_extract_paths_and_tracker_refs() {
        let body = "Ver SddIA/engine/execute-process/src/lib.rs y AUT-140 / MAN-12.";
        let locked = extract_locked_evidence(body);
        assert!(
            locked
                .paths
                .iter()
                .any(|p| p.starts_with("SddIA/engine/execute-process")),
            "paths={:?}",
            locked.paths
        );
        assert!(locked.tracker_refs.iter().any(|r| r == "AUT-140"));
        assert!(locked.tracker_refs.iter().any(|r| r == "MAN-12"));
    }

    #[test]
    fn aut285_o1_all_tokens_global_dedup() {
        let locked = LockedEvidence {
            paths: vec!["AUT-285".into(), "SddIA/foo.rs".into()],
            line_refs: vec!["AUT-285".into()],
            shas: vec![],
            symbols: vec!["AUT-285".into()],
            tracker_refs: vec!["AUT-285".into()],
        };
        let tokens = locked.all_tokens();
        assert_eq!(tokens.iter().filter(|t| t.as_str() == "AUT-285").count(), 1);
        assert!(tokens.contains(&"SddIA/foo.rs".into()));
    }

    #[test]
    fn aut285_o2_format_locked_fenced() {
        let locked = LockedEvidence {
            paths: vec![],
            line_refs: vec!["L102-106".into()],
            shas: vec![],
            symbols: vec!["action_context".into()],
            tracker_refs: vec![],
        };
        let section = format_locked_evidence_section(&locked);
        assert!(section.contains("`L102-106`\n"));
        assert!(section.contains("`action_context`\n"));
        for line in section
            .lines()
            .skip_while(|l| !l.starts_with("## Evidencia"))
            .skip(2)
            .filter(|l| !l.is_empty())
        {
            assert!(
                line.starts_with('`') && line.ends_with('`'),
                "línea locked sin fence: {line}"
            );
        }
    }

    #[test]
    fn aut285_o3_round_trip_extract_preserves_symbols_and_ranges() {
        let original = "\
## Reproducción\n\
`action_context` cerca de L102-106 en SddIA/engine/execute-process/src/lib.rs y AUT-285.\n";
        let locked = extract_locked_evidence(original);
        let mut sections = BTreeMap::new();
        sections.insert("Síntoma".into(), "s".into());
        sections.insert("Reproducción".into(), "detalle".into());
        sections.insert("Impacto".into(), "i".into());
        sections.insert("Criterio de cierre".into(), "c".into());
        let body = materialize_refined_body("fix", &sections, &locked);
        let again = extract_locked_evidence(&body);
        for sym in &locked.symbols {
            assert!(
                again.symbols.iter().any(|s| s == sym),
                "symbol perdido: {sym}, again={:?}",
                again.symbols
            );
        }
        for lr in &locked.line_refs {
            assert!(
                again.line_refs.iter().any(|r| r == lr),
                "line_ref perdido: {lr}, again={:?}",
                again.line_refs
            );
        }
        assert_evidence_preserved(&locked, &body, &[]).expect("fenced locked");
        assert!(
            !again
                .symbols
                .iter()
                .any(|s| s == "generic" || s == "token"),
            "symbols genéricos: {:?}",
            again.symbols
        );
    }

    #[test]
    fn aut285_o4_file_markdown_refined_parses_frontmatter() {
        use crate::engine::item_lifecycle_frontmatter::yaml_patch_refinement_refined;
        use crate::engine::tracker_item_document::{
            parse_item_description, seal_with_refined_body, TrackerDescriptionDialect,
        };

        let canonical = "---\ndocument_id: AUT-285\ntracker_column: backlog\nrefinement: pending\n---\n\n# Bug\n\norigen\n";
        let locked = extract_locked_evidence(
            "Ver `parse_frontmatter` L12-13 SddIA/engine/execute-process/src/lib.rs AUT-285",
        );
        let body = materialize_refined_body("fix", &BTreeMap::new(), &locked);
        let patch = yaml_patch_refinement_refined("2026-12-18");
        let sealed = seal_with_refined_body(
            canonical,
            &patch,
            &body,
            None,
            TrackerDescriptionDialect::FileMarkdown,
        )
        .expect("seal");
        assert!(sealed.starts_with("---"));
        parse_item_description(&sealed).expect("FM+cuerpo FileMarkdown");
    }

    #[test]
    fn aut140_t141_erosion_03a1f402_paths_lines_and_symbols() {
        let original = "\
## Causa 2\n\
* `SddIA/engine/execute-process/src/core/parser.rs` `parse_frontmatter` (L6, L12) y `load_frontmatter_yaml` (L27).\n\
* `SddIA/engine/execute-process/src/engine/apto_coherence.rs` `validate_apto_coherence` (L86) retorna `CoherenceFault` (L102-106).\n\
* `SddIA/engine/execute-process/src/engine/residual_runner.rs` L1152 `try_persist_execution_report`.\n\
Dependencia: MAN-57 y AUT-141.\n";
        let locked = extract_locked_evidence(original);
        assert!(
            locked
                .paths
                .iter()
                .any(|p| p == "SddIA/engine/execute-process/src/core/parser.rs"),
            "paths={:?}",
            locked.paths
        );
        assert!(locked.line_refs.iter().any(|r| r == "L1152"));
        assert!(locked.symbols.iter().any(|s| s == "CoherenceFault"));
        let eroded = "\
## Síntoma\n\
Resumen abreviado en parser.rs, apto_coherence.rs y residual_runner.rs para AUT-141 y MAN-57.\n";
        let err = assert_evidence_preserved(&locked, eroded, &[]).expect_err("erosión 03a1f402");
        assert!(
            err.missing
                .iter()
                .any(|m| m == "SddIA/engine/execute-process/src/core/parser.rs"),
            "missing={:?}",
            err.missing
        );
        assert!(
            err.missing.iter().any(|m| m == "L1152" || m == "CoherenceFault"),
            "missing={:?}",
            err.missing
        );
    }

    #[test]
    fn aut309_o1_fm_depends_on_cited_in_body_not_injected() {
        // Body origen sin AUT-303/304; refs solo en FM allowlist.
        let locked = extract_locked_evidence(
            "Fallo en `extract_locked_evidence` L425 SddIA/engine/execute-process/src/engine/handlers/refine_item/run.rs",
        );
        assert!(!locked.tracker_refs.iter().any(|r| r == "AUT-303" || r == "AUT-304"));
        let fm_allowed = normalize_tracker_ref_tokens(["AUT-303", "AUT-304", "AUT-306"]);
        let refined = "\
## Síntoma\n\
s\n\
## Reproducción\n\
r\n\
## Impacto\n\
i\n\
## Criterio de cierre\n\
c\n\
## Dependencias\n\
Depende de AUT-303 y AUT-304.\n\
## Evidencia técnica (locked)\n\
`extract_locked_evidence`\n\
`L425`\n\
`SddIA/engine/execute-process/src/engine/handlers/refine_item/run.rs`\n";
        assert_evidence_preserved(&locked, refined, &fm_allowed).expect("AC-1: deps FM no injected");
    }

    #[test]
    fn aut309_o2_undeclared_aut999_still_injected() {
        let locked = extract_locked_evidence(
            "Fallo en `extract_locked_evidence` L425 SddIA/engine/execute-process/src/engine/handlers/refine_item/run.rs",
        );
        let fm_allowed = normalize_tracker_ref_tokens(["AUT-303", "AUT-304", "AUT-306"]);
        let refined = "\
## Síntoma\n\
s\n\
## Dependencias\n\
AUT-303, AUT-304 y también AUT-999 inventada.\n\
## Evidencia técnica (locked)\n\
`extract_locked_evidence`\n\
`L425`\n\
`SddIA/engine/execute-process/src/engine/handlers/refine_item/run.rs`\n";
        let err = assert_evidence_preserved(&locked, refined, &fm_allowed).expect_err("AC-3");
        assert!(
            err.injected_tracker_refs.iter().any(|r| r == "AUT-999"),
            "injected={:?}",
            err.injected_tracker_refs
        );
        assert!(!err.injected_tracker_refs.iter().any(|r| r == "AUT-303" || r == "AUT-304"));
    }

    #[test]
    fn aut309_o3_real_erosion_path_still_missing() {
        let locked = extract_locked_evidence(
            "Ver SddIA/engine/execute-process/src/engine/handlers/refine_item/run.rs L425 y `parse_properties`",
        );
        let fm_allowed = normalize_tracker_ref_tokens(["AUT-306"]);
        let eroded = "## Síntoma\n\nResumen sin path ni símbolo.\n";
        let err = assert_evidence_preserved(&locked, eroded, &fm_allowed).expect_err("AC-4");
        assert!(!err.missing.is_empty(), "missing={:?}", err.missing);
        assert!(
            err.missing.iter().any(|m| m.contains("run.rs") || m == "parse_properties" || m == "L425"),
            "missing={:?}",
            err.missing
        );
    }

    #[test]
    fn aut309_o4_scalar_depends_on_and_own_tracker_ref_not_missing() {
        // depends_on escalar + lista mixta; tracker_ref propio solo-FM no fuerza missing.
        let locked = LockedEvidence::default();
        let fm_scalar = normalize_tracker_ref_tokens(["AUT-303, AUT-304"]);
        assert_eq!(fm_scalar, vec!["AUT-303".to_string(), "AUT-304".to_string()]);
        let fm_mixed = normalize_tracker_ref_tokens(["AUT-303", "ver AUT-304 y MAN-1"]);
        assert!(fm_mixed.iter().any(|r| r == "AUT-303"));
        assert!(fm_mixed.iter().any(|r| r == "AUT-304"));
        assert!(fm_mixed.iter().any(|r| r == "MAN-1"));
        let fm_own = normalize_tracker_ref_tokens(["AUT-306"]);
        let refined_no_tracker = "## Dependencias\n\nnada\n";
        assert_evidence_preserved(&locked, refined_no_tracker, &fm_own)
            .expect("AC-2: own tracker_ref no missing");
        let with_dto = with_additional_tracker_refs(&locked, &fm_own);
        assert!(with_dto.tracker_refs.iter().any(|r| r == "AUT-306"));
        let refined = "## Dependencias\n\nAUT-303\n";
        // Sin allowlist, citar AUT-303 sería inyección.
        let err = assert_evidence_preserved(&locked, refined, &[]).expect_err("sin FM inject");
        assert!(err.injected_tracker_refs.iter().any(|r| r == "AUT-303"));
        // Con allowlist escalar, Ok.
        assert_evidence_preserved(&locked, refined, &fm_scalar).expect("depends_on escalar");
    }
}
