//! Aduana de coherencia documental APTO (MAN-44 / KZ-1).
//! Contrasta `validacion.md` ↔ `execution.md` ↔ `plan.md` del mismo `persist_ref`.

use crate::core::parser::load_frontmatter_yaml;
use crate::engine::cycle_persist::{
    self, inspect_gate_epoch, AptoV2Fault, AptoV2FaultKind, GateEpochSnapshot, PersistRef, RepoArtifactFs,
};
use sw_cycle_persist::ArtifactFsPort;
use serde_yaml::Value as YamlValue;
use std::fs;
use std::path::{Path, PathBuf};

/// Skip lab-only del contraste (no usar en CI productivo).
pub const LAB_SKIP_ENV: &str = "SDDIA_LAB_SKIP_APTO_COHERENCE";

pub const FRICTION_EXECUTION_BLOCKED: &str = "apto_coherence_execution_blocked";
pub const FRICTION_OPEN_PHASES: &str = "apto_coherence_open_phases";
pub const FRICTION_RESOLUTION: &str = "apto_coherence_resolution";
pub const FRICTION_AC_PARTIAL: &str = "apto_coherence_ac_partial";
pub const FRICTION_TRUNK_GATE: &str = "apto_coherence_trunk_gate";
pub const FRICTION_YAML_DUPLICATE: &str = "apto_coherence_yaml_duplicate";
pub const FRICTION_EXECUTION_LITERALS: &str = "apto_coherence_execution_literals";
pub const FRICTION_VALIDACION_SCHEMA: &str = "apto_coherence_validacion_schema";

const OPERATOR_HINT: &str =
    "Corregir execution/plan o bajar global a NO_APTO antes del sello/fusión";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoherenceFault {
    pub friction_id: String,
    pub message: String,
    pub reasons: Vec<String>,
}

impl From<AptoV2Fault> for CoherenceFault {
    fn from(fault: AptoV2Fault) -> Self {
        let friction_id = match fault.kind {
            AptoV2FaultKind::Integrity(e) => e.friction_id("apto_coherence"),
            AptoV2FaultKind::ExecutionBlocked => FRICTION_EXECUTION_BLOCKED.into(),
            AptoV2FaultKind::OpenPhases => FRICTION_OPEN_PHASES.into(),
            AptoV2FaultKind::AcPartial => FRICTION_AC_PARTIAL.into(),
            AptoV2FaultKind::TrunkGate => FRICTION_TRUNK_GATE.into(),
        };
        Self {
            friction_id,
            message: fault.message,
            reasons: fault.reasons,
        }
    }
}

impl CoherenceFault {
    pub fn operator_hint(&self) -> &'static str {
        OPERATOR_HINT
    }

    /// Mensaje corto para Err de accept-pr / validate_for_accept_pr_merge.
    pub fn to_error_string(&self) -> String {
        if self.reasons.is_empty() {
            format!("{}: {}", self.friction_id, self.message)
        } else {
            format!(
                "{}: {} ({})",
                self.friction_id,
                self.message,
                self.reasons.join(",")
            )
        }
    }
}

fn lab_skip() -> bool {
    std::env::var(LAB_SKIP_ENV)
        .map(|v| matches!(v.to_lowercase().as_str(), "1" | "true" | "yes" | "on"))
        .unwrap_or(false)
}

fn persist_join(repo: &Path, persist_ref: &str, file: &str) -> PathBuf {
    let base = persist_ref
        .trim()
        .trim_start_matches("./")
        .trim_end_matches('/');
    repo.join(base).join(file)
}

fn yaml_str(v: &YamlValue) -> Option<String> {
    match v {
        YamlValue::String(s) => Some(s.trim().to_string()),
        YamlValue::Bool(b) => Some(b.to_string()),
        YamlValue::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

fn fm_str(fm: &std::collections::HashMap<String, YamlValue>, key: &str) -> Option<String> {
    fm.get(key).and_then(yaml_str).filter(|s| !s.is_empty())
}

fn ci_eq(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

/// `validate_apto_coherence(repo, persist_ref)` — no-op si no hay `global: APTO` o lab skip.
pub fn validate_apto_coherence(repo: &Path, persist_ref: &str) -> Result<(), CoherenceFault> {
    if lab_skip() {
        return Ok(());
    }
    let persist = persist_ref
        .trim()
        .trim_start_matches("./")
        .trim_end_matches('/');
    if persist.is_empty() {
        return Ok(());
    }

    let fs = RepoArtifactFs::new(repo);
    let persist_ref = match PersistRef::parse_existing(persist) {
        Ok(p) => p,
        Err(_) => return Ok(()),
    };
    if let GateEpochSnapshot::V2Strict(snap) =
        inspect_gate_epoch(&fs, &persist_ref).map_err(AptoV2Fault::from)?
    {
        return cycle_persist::evaluate_apto_coherence_v2(&snap).map_err(Into::into);
    }
    let validacion_rel = format!("{}/validacion.md", persist_ref.as_relative_path());
    if !fs.exists(&validacion_rel) {
        return Ok(());
    }
    let manifest = cycle_persist::read_cycle_validacion(&fs, &persist_ref).map_err(|e| CoherenceFault {
        friction_id: FRICTION_EXECUTION_BLOCKED.into(),
        message: format!("no se pudo leer validacion.md: {e}"),
        reasons: vec!["validacion_unreadable".into()],
    })?;
    let global_apto = manifest
        .global
        .as_deref()
        .map(|g| g.trim().eq_ignore_ascii_case("APTO"))
        .unwrap_or(false);
    if !global_apto {
        return Ok(());
    }
    let validacion_fm = cycle_persist::read_frontmatter_map(&fs, &validacion_rel).map_err(|e| CoherenceFault {
        friction_id: FRICTION_EXECUTION_BLOCKED.into(),
        message: format!("no se pudo parsear validacion.md: {e}"),
        reasons: vec!["validacion_unreadable".into()],
    })?;

    let mut reasons: Vec<String> = Vec::new();
    let mut first: Option<CoherenceFault> = None;

        // C2 — ejecución no cerrada
    if let Some(fault) = check_c2_execution(repo, persist, &validacion_fm) {
        reasons.extend(fault.reasons.iter().cloned());
        first.get_or_insert(fault);
    }

    // C3 — fases abiertas
    if let Some(fault) = check_c3_open_phases(repo, persist) {
        reasons.extend(fault.reasons.iter().cloned());
        first.get_or_insert(fault);
    }

    // C4 — resolución no canónica (frontmatter de validacion + execution)
    if let Some(fault) = check_c4_resolution(repo, persist, &validacion_fm) {
        reasons.extend(fault.reasons.iter().cloned());
        first.get_or_insert(fault);
    }

    // C5 — matriz de ACs/CAs parcial, fallida o pendiente
    if let Some(fault) = check_c5_ac_matrix(repo, persist) {
        reasons.extend(fault.reasons.iter().cloned());
        first.get_or_insert(fault);
    }

    // Checks troncales no degradables en validacion.md checks:
    if let Some(fault) = check_trunk_gates(&validacion_fm) {
        reasons.extend(fault.reasons.iter().cloned());
        first.get_or_insert(fault);
    }

    if let Some(mut fault) = first {
        // Dedup reasons preserving order
        let mut seen = std::collections::HashSet::new();
        fault.reasons = reasons
            .into_iter()
            .filter(|r| seen.insert(r.clone()))
            .collect();
        return Err(fault);
    }
    Ok(())
}

/// Gate estructural de `doc_closure` (feature / bug-fix): YAML dup, fases, literales.
/// Con `global: APTO`, delega el contraste completo en [`validate_apto_coherence`].
pub fn validate_doc_closure_coherence(repo: &Path, persist_ref: &str) -> Result<(), CoherenceFault> {
    if lab_skip() {
        return Ok(());
    }
    let persist = persist_ref
        .trim()
        .trim_start_matches("./")
        .trim_end_matches('/');
    let Ok(pref) = PersistRef::parse_existing(persist) else {
        return Ok(());
    };
    if let GateEpochSnapshot::V2Strict(snap) =
        inspect_gate_epoch(&RepoArtifactFs::new(repo), &pref).map_err(AptoV2Fault::from)?
    {
        return cycle_persist::evaluate_doc_closure_v2(&snap).map_err(Into::into);
    }
    let plan_path = persist_join(repo, persist, "plan.md");
    let exec_path = persist_join(repo, persist, "execution.md");
    let has_plan = plan_path.is_file();
    let has_exec = exec_path.is_file();

    if let Some(fault) = collect_doc_closure_structural_faults(repo, persist) {
        return Err(fault);
    }

    if let Some(fault) = check_validacion_global_schema(repo, persist) {
        return Err(fault);
    }

    if !validacion_global_apto(repo, persist) || (!has_plan && !has_exec) {
        return Ok(());
    }
    validate_apto_coherence(repo, persist_ref)
}

/// AUT-176 H2: valida esquema canónico `global: APTO | NO_APTO` y coherencia con `verdict`
/// en `validacion.md` (Opción A: lectura vía `read_frontmatter_map`, sin modificar `sw-cycle-persist`).
fn check_validacion_global_schema(repo: &Path, persist: &str) -> Option<CoherenceFault> {
    let val_path = persist_join(repo, persist, "validacion.md");
    if !val_path.is_file() {
        return None;
    }
    if let Some(fault) = check_yaml_duplicate_frontmatter(&val_path) {
        return Some(fault);
    }
    let fs = RepoArtifactFs::new(repo);
    let Ok(persist_ref) = PersistRef::parse_existing(persist) else {
        return None;
    };
    let validacion_rel = format!("{}/validacion.md", persist_ref.as_relative_path());
    let fm = match cycle_persist::read_frontmatter_map(&fs, &validacion_rel) {
        Ok(m) => m,
        Err(e) => {
            return Some(CoherenceFault {
                friction_id: FRICTION_VALIDACION_SCHEMA.into(),
                message: format!("validacion.md frontmatter YAML ilegible: {e}"),
                reasons: vec!["validacion_unreadable".into()],
            });
        }
    };

    let global_raw = fm_str(&fm, "global");
    let verdict_raw = fm_str(&fm, "verdict");

    let Some(g) = global_raw else {
        let mut reasons = vec!["validacion_global_missing".to_string()];
        if verdict_raw.is_some() {
            reasons.push("verdict_without_global".to_string());
        }
        return Some(CoherenceFault {
            friction_id: FRICTION_VALIDACION_SCHEMA.into(),
            message: "validacion.md omite clave canónica global (APTO | NO_APTO)".into(),
            reasons,
        });
    };

    let g_upper = g.trim().to_ascii_uppercase();
    if g_upper != "APTO" && g_upper != "NO_APTO" {
        return Some(CoherenceFault {
            friction_id: FRICTION_VALIDACION_SCHEMA.into(),
            message: format!("validacion.md global no canónico: {g} (se exige APTO | NO_APTO)"),
            reasons: vec!["validacion_global_non_canonical".into()],
        });
    }

    if let Some(v) = verdict_raw {
        let v_lower = v.trim().to_ascii_lowercase();
        let positive = matches!(
            v_lower.as_str(),
            "ok" | "apto" | "pass" | "passed" | "approved" | "aprobado"
        );
        let negative = matches!(
            v_lower.as_str(),
            "no_apto" | "no-apto" | "fail" | "failed" | "error" | "blocked" | "rejected" | "rechazado"
        );
        if (g_upper == "APTO" && negative) || (g_upper == "NO_APTO" && positive) {
            return Some(CoherenceFault {
                friction_id: FRICTION_VALIDACION_SCHEMA.into(),
                message: format!(
                    "validacion.md contradice global={g_upper} con verdict={v}"
                ),
                reasons: vec!["validacion_global_verdict_contradiction".into()],
            });
        }
    }

    None
}

fn validacion_global_apto(repo: &Path, persist: &str) -> bool {
    let fs = RepoArtifactFs::new(repo);
    let Ok(persist_ref) = PersistRef::parse_existing(persist) else {
        return false;
    };
    let validacion_rel = format!("{}/validacion.md", persist_ref.as_relative_path());
    if !fs.exists(&validacion_rel) {
        return false;
    }
    cycle_persist::read_cycle_validacion(&fs, &persist_ref)
        .ok()
        .and_then(|m| m.global)
        .map(|g| g.trim().eq_ignore_ascii_case("APTO"))
        .unwrap_or(false)
}

/// Literales de cierre prohibidos en el cuerpo de `execution.md` (AUT-166 + `PARCIAL`).
pub fn execution_body_doc_closure_blocked(body: &str) -> bool {
    super::lifecycle_phase_action::execution_body_oracles_incomplete(body)
}

fn frontmatter_yaml_block(raw: &str) -> Option<String> {
    let parts: Vec<&str> = raw.split("---").collect();
    if parts.len() < 3 {
        return None;
    }
    Some(parts[1].to_string())
}

fn check_frontmatter_parseable(path: &Path) -> Option<CoherenceFault> {
    if load_frontmatter_yaml(path).is_err() {
        let name = path.file_name()?.to_str()?;
        return Some(CoherenceFault {
            friction_id: FRICTION_EXECUTION_BLOCKED.into(),
            message: format!("{name} frontmatter YAML ilegible"),
            reasons: vec![format!("{name}_unreadable")],
        });
    }
    None
}

fn check_yaml_duplicate_frontmatter(path: &Path) -> Option<CoherenceFault> {
    let name = path.file_name()?.to_str()?;
    let artifact = name.trim_end_matches(".md");
    let raw = fs::read_to_string(path).ok()?;
    let fm = frontmatter_yaml_block(&raw)?;
    if let Err(issue) =
        crate::engine::handlers::forge_pbi::preflight::reject_duplicate_frontmatter_keys(&fm)
    {
        let key = issue.path.unwrap_or_else(|| issue.message.clone());
        return Some(CoherenceFault {
            friction_id: FRICTION_YAML_DUPLICATE.into(),
            message: format!("clave YAML duplicada en {name}: {key}"),
            reasons: vec![
                format!("yaml_duplicate_key={key}"),
                format!("artifact={artifact}"),
            ],
        });
    }
    None
}

fn execution_body_literal_fault(body: &str) -> Option<CoherenceFault> {
    let lower = body.to_ascii_lowercase();
    let mut reasons: Vec<String> = Vec::new();
    if lower.contains("parcial") {
        reasons.push("literal=parcial".into());
    }
    if lower.contains("no ejecutado") {
        reasons.push("literal=no_ejecutado".into());
    }
    if lower.contains("shell rejected") {
        reasons.push("literal=shell_rejected".into());
    }
    if lower.contains("oráculos pendientes") || lower.contains("oraculos pendientes") {
        reasons.push("literal=oraculos_pendientes".into());
    }
    if reasons.is_empty() {
        return None;
    }
    Some(CoherenceFault {
        friction_id: FRICTION_EXECUTION_LITERALS.into(),
        message: "execution.md contiene literales bloqueantes de doc_closure".into(),
        reasons,
    })
}

fn collect_doc_closure_structural_faults(repo: &Path, persist: &str) -> Option<CoherenceFault> {
    let mut reasons: Vec<String> = Vec::new();
    let mut first: Option<CoherenceFault> = None;

    let plan_path = persist_join(repo, persist, "plan.md");
    let exec_path = persist_join(repo, persist, "execution.md");

    for path in [&plan_path, &exec_path] {
        if !path.is_file() {
            continue;
        }
        if let Some(fault) = check_frontmatter_parseable(path) {
            reasons.extend(fault.reasons.iter().cloned());
            first.get_or_insert(fault);
        }
        if let Some(fault) = check_yaml_duplicate_frontmatter(path) {
            reasons.extend(fault.reasons.iter().cloned());
            first.get_or_insert(fault);
        }
    }

    if plan_path.is_file() && !exec_path.is_file() {
        let fault = CoherenceFault {
            friction_id: FRICTION_EXECUTION_BLOCKED.into(),
            message: "plan.md presente sin execution.md".into(),
            reasons: vec!["execution_missing".into()],
        };
        reasons.extend(fault.reasons.iter().cloned());
        first.get_or_insert(fault);
    }

    if exec_path.is_file() {
        if let Ok(raw) = fs::read_to_string(&exec_path) {
            let body = strip_frontmatter(&raw);
            if let Some(fault) = execution_body_literal_fault(&body) {
                reasons.extend(fault.reasons.iter().cloned());
                first.get_or_insert(fault);
            }
        }
    }

    if let Some(fault) = check_c3_open_phases(repo, persist) {
        reasons.extend(fault.reasons.iter().cloned());
        first.get_or_insert(fault);
    }

    if let Some(mut fault) = first {
        let mut seen = std::collections::HashSet::new();
        fault.reasons = reasons
            .into_iter()
            .filter(|r| seen.insert(r.clone()))
            .collect();
        return Some(fault);
    }
    None
}

fn check_c2_execution(
    repo: &Path,
    persist: &str,
    _validacion_fm: &std::collections::HashMap<String, YamlValue>,
) -> Option<CoherenceFault> {
    let path = persist_join(repo, persist, "execution.md");
    if !path.is_file() {
        return Some(CoherenceFault {
            friction_id: FRICTION_EXECUTION_BLOCKED.into(),
            message: "global APTO sin execution.md (no hay evidencia de cierre)".into(),
            reasons: vec!["execution_missing".into()],
        });
    }
    let fm = match load_frontmatter_yaml(&path) {
        Ok(f) => f,
        Err(e) => {
            return Some(CoherenceFault {
                friction_id: FRICTION_EXECUTION_BLOCKED.into(),
                message: format!("execution.md ilegible: {e}"),
                reasons: vec!["execution_unreadable".into()],
            });
        }
    };

    let verdict = fm_str(&fm, "verdict").unwrap_or_default();
    let status = fm_str(&fm, "status").unwrap_or_default();

    let blocked_verdict = ["blocked", "NO_APTO", "no_apto", "fail", "failed"]
        .iter()
        .any(|v| ci_eq(&verdict, v));
    let blocked_status = ["partial", "blocked", "in_progress", "open"]
        .iter()
        .any(|s| ci_eq(&status, s));

    if blocked_verdict || blocked_status {
        let mut reasons = Vec::new();
        if blocked_verdict {
            reasons.push(format!("execution_verdict={verdict}"));
        }
        if blocked_status {
            reasons.push(format!("execution_status={status}"));
        }
        return Some(CoherenceFault {
            friction_id: FRICTION_EXECUTION_BLOCKED.into(),
            message: format!(
                "global APTO incoherente con execution.verdict={verdict} status={status}"
            ),
            reasons,
        });
    }
    None
}

fn phase_id_from_map(m: &serde_yaml::Mapping) -> Option<String> {
    for key in ["id", "name", "phase", "key"] {
        if let Some(YamlValue::String(s)) = m.get(YamlValue::String(key.into())) {
            let t = s.trim();
            if !t.is_empty() {
                return Some(t.to_string());
            }
        }
    }
    None
}

fn phase_status_from_map(m: &serde_yaml::Mapping) -> Option<String> {
    m.get(YamlValue::String("status".into()))
        .and_then(yaml_str)
}

fn collect_declared_phases(
    plan_fm: &std::collections::HashMap<String, YamlValue>,
    plan_body: &str,
) -> Vec<(String, Option<String>)> {
    let mut out: Vec<(String, Option<String>)> = Vec::new();
    let mut seen = std::collections::HashSet::new();

    let push = |id: String, st: Option<String>, out: &mut Vec<(String, Option<String>)>, seen: &mut std::collections::HashSet<String>| {
        let key = id.trim().to_string();
        if key.is_empty() || !seen.insert(key.clone()) {
            return;
        }
        out.push((key, st));
    };

    for key in ["phases", "children", "hijos"] {
        if let Some(v) = plan_fm.get(key) {
            match v {
                YamlValue::Sequence(seq) => {
                    for item in seq {
                        match item {
                            YamlValue::String(s) => push(s.clone(), None, &mut out, &mut seen),
                            YamlValue::Mapping(m) => {
                                if let Some(id) = phase_id_from_map(m) {
                                    push(id, phase_status_from_map(m), &mut out, &mut seen);
                                }
                            }
                            _ => {}
                        }
                    }
                }
                YamlValue::Mapping(m) => {
                    for (k, val) in m {
                        if let YamlValue::String(id) = k {
                            let st = match val {
                                YamlValue::Mapping(inner) => phase_status_from_map(inner),
                                YamlValue::String(s) => Some(s.clone()),
                                _ => None,
                            };
                            push(id.clone(), st, &mut out, &mut seen);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    // Cuerpo: encabezados #+ H\d+ / Ola N
    for line in plan_body.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix('#') {
            let rest = rest.trim_start_matches('#').trim();
            if let Some(id) = extract_heading_phase_id(rest) {
                push(id, None, &mut out, &mut seen);
            }
        }
    }

    out
}

fn extract_heading_phase_id(heading: &str) -> Option<String> {
    let heading = heading.trim();
    // H0, H1, H2A, …
    if heading.starts_with('H') {
        let mut end = 1;
        let bytes = heading.as_bytes();
        while end < bytes.len() && bytes[end].is_ascii_digit() {
            end += 1;
        }
        if end > 1 {
            let mut id_end = end;
            if id_end < bytes.len() && bytes[id_end].is_ascii_uppercase() {
                id_end += 1;
            }
            // boundary: end of string, whitespace, or punctuation
            if id_end == bytes.len()
                || bytes[id_end].is_ascii_whitespace()
                || matches!(heading[id_end..].chars().next(), Some('-' | ':' | '—' | '|'))
            {
                return Some(heading[..id_end].to_string());
            }
        }
    }
    // Ola N / OlaN
    let lower = heading.to_ascii_lowercase();
    if let Some(rest) = lower.strip_prefix("ola") {
        let rest = rest.trim_start();
        let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
        if !digits.is_empty() {
            return Some(format!("Ola {digits}"));
        }
    }
    None
}

fn closed_status(st: &str) -> bool {
    ["closed", "done", "forged", "complete", "apto"]
        .iter()
        .any(|s| ci_eq(st, s))
}

fn open_status(st: &str) -> bool {
    ["open", "pending", "blocked", "deferred"]
        .iter()
        .any(|s| ci_eq(st, s))
}

fn phase_closed_in_execution(
    exec_fm: &std::collections::HashMap<String, YamlValue>,
    exec_body: &str,
    phase_id: &str,
) -> bool {
    // items_applied / phases_closed / closed_phases
    for key in ["items_applied", "phases_closed", "closed_phases"] {
        if let Some(v) = exec_fm.get(key) {
            if sequence_or_str_contains(v, phase_id) {
                return true;
            }
        }
    }

    // phases.<id>.status
    if let Some(YamlValue::Mapping(phases)) = exec_fm.get("phases") {
        if let Some(val) = phases.get(YamlValue::String(phase_id.into())) {
            match val {
                YamlValue::Mapping(m) => {
                    if let Some(st) = phase_status_from_map(m) {
                        if closed_status(&st) {
                            return true;
                        }
                    }
                }
                YamlValue::String(s) if closed_status(s) => return true,
                _ => {}
            }
        }
    }

    // Cuerpo: línea con id + token closed|done|forged|APTO
    for line in exec_body.lines() {
        if !line.contains(phase_id) {
            continue;
        }
        let lower = line.to_ascii_lowercase();
        if lower.contains("closed")
            || lower.contains("done")
            || lower.contains("forged")
            || lower.contains("apto")
        {
            return true;
        }
    }
    false
}

fn sequence_or_str_contains(v: &YamlValue, needle: &str) -> bool {
    match v {
        YamlValue::String(s) => {
            s.split(|c: char| c.is_whitespace() || c == ',' || c == ';')
                .any(|p| p.trim() == needle || ci_eq(p.trim(), needle))
                || s.contains(needle)
        }
        YamlValue::Sequence(seq) => seq.iter().any(|item| match item {
            YamlValue::String(s) => s.trim() == needle || ci_eq(s.trim(), needle),
            YamlValue::Mapping(m) => phase_id_from_map(m).map(|id| id == needle).unwrap_or(false),
            _ => false,
        }),
        YamlValue::Mapping(m) => m
            .keys()
            .any(|k| matches!(k, YamlValue::String(s) if s == needle)),
        _ => false,
    }
}

fn check_c3_open_phases(repo: &Path, persist: &str) -> Option<CoherenceFault> {
    let plan_path = persist_join(repo, persist, "plan.md");
    if !plan_path.is_file() {
        // C3 no aplica sin plan
        return None;
    }
    let plan_raw = fs::read_to_string(&plan_path).ok()?;
    let plan_fm = load_frontmatter_yaml(&plan_path).ok()?;
    let plan_body = strip_frontmatter(&plan_raw);

    let declared = collect_declared_phases(&plan_fm, &plan_body);
    if declared.is_empty() {
        return None;
    }

    let exec_path = persist_join(repo, persist, "execution.md");
    let (exec_fm, exec_body) = if exec_path.is_file() {
        let raw = fs::read_to_string(&exec_path).unwrap_or_default();
        let fm = load_frontmatter_yaml(&exec_path).unwrap_or_default();
        (fm, strip_frontmatter(&raw))
    } else {
        (Default::default(), String::new())
    };

    let mut open: Vec<String> = Vec::new();
    for (id, plan_st) in declared {
        if let Some(ref st) = plan_st {
            if open_status(st) {
                open.push(id);
                continue;
            }
            if closed_status(st) {
                continue;
            }
        }
        if !phase_closed_in_execution(&exec_fm, &exec_body, &id) {
            open.push(id);
        }
    }

    if open.is_empty() {
        return None;
    }
    Some(CoherenceFault {
        friction_id: FRICTION_OPEN_PHASES.into(),
        message: format!(
            "fases abiertas en plan/execution: {}",
            open.join(", ")
        ),
        reasons: open.into_iter().map(|id| format!("open_phase={id}")).collect(),
    })
}

fn strip_frontmatter(raw: &str) -> String {
    let mut lines = raw.lines();
    if lines.next().map(|l| l.trim() == "---").unwrap_or(false) {
        for line in lines.by_ref() {
            if line.trim() == "---" {
                break;
            }
        }
        lines.collect::<Vec<_>>().join("\n")
    } else {
        raw.to_string()
    }
}

fn resolution_is_denylisted(resolution: &str) -> bool {
    let r = resolution.trim();
    if r.is_empty() {
        return false;
    }
    if ci_eq(r, "PASS_H1_MILESTONE") {
        return true;
    }
    // PASS_*_MILESTONE
    let upper = r.to_ascii_uppercase();
    if upper.starts_with("PASS_") && upper.ends_with("_MILESTONE") {
        return true;
    }
    false
}

fn milestone_is_elevator(milestone: &str) -> bool {
    let m = milestone.trim();
    if m.is_empty() {
        return false;
    }
    // H1-only / H*-only (case-insensitive)
    let lower = m.to_ascii_lowercase();
    if let Some(rest) = lower.strip_suffix("-only") {
        let rest = rest.trim();
        if let Some(stripped) = rest.strip_prefix('h') {
            let digits: String = stripped.chars().take_while(|c| c.is_ascii_digit()).collect();
            if !digits.is_empty() && stripped.len() == digits.len() {
                return true;
            }
        }
    }
    false
}

fn deferred_elevator_keys(fm: &std::collections::HashMap<String, YamlValue>) -> Vec<String> {
    let mut out = Vec::new();
    for (k, v) in fm {
        let key_l = k.to_ascii_lowercase();
        if key_l.ends_with("_deferred") || key_l == "h2_h6_deferred" {
            let truthy = match v {
                YamlValue::Bool(true) => true,
                YamlValue::String(s) => {
                    matches!(s.to_lowercase().as_str(), "true" | "1" | "yes" | "on")
                }
                _ => false,
            };
            if truthy {
                out.push(k.clone());
            }
        }
    }
    out
}

fn check_c4_on_fm(
    fm: &std::collections::HashMap<String, YamlValue>,
    source: &str,
) -> Option<CoherenceFault> {
    let mut reasons = Vec::new();

    if let Some(res) = fm_str(fm, "resolution") {
        if resolution_is_denylisted(&res) {
            reasons.push(format!("{source}_resolution={res}"));
        }
    }
    if let Some(ms) = fm_str(fm, "milestone") {
        if milestone_is_elevator(&ms) {
            reasons.push(format!("{source}_milestone={ms}"));
        }
    }
    for k in deferred_elevator_keys(fm) {
        reasons.push(format!("{source}_{k}=true"));
    }

    if reasons.is_empty() {
        return None;
    }
    Some(CoherenceFault {
        friction_id: FRICTION_RESOLUTION.into(),
        message: format!(
            "global APTO elevado por resolución/hito no canónico ({source})"
        ),
        reasons,
    })
}

fn check_c4_resolution(
    repo: &Path,
    persist: &str,
    validacion_fm: &std::collections::HashMap<String, YamlValue>,
) -> Option<CoherenceFault> {
    let mut first: Option<CoherenceFault> = None;
    let mut all_reasons = Vec::new();

    if let Some(f) = check_c4_on_fm(validacion_fm, "validacion") {
        all_reasons.extend(f.reasons.iter().cloned());
        first.get_or_insert(f);
    }

    let exec_path = persist_join(repo, persist, "execution.md");
    if exec_path.is_file() {
        if let Ok(fm) = load_frontmatter_yaml(&exec_path) {
            if let Some(f) = check_c4_on_fm(&fm, "execution") {
                all_reasons.extend(f.reasons.iter().cloned());
                first.get_or_insert(f);
            }
        }
    }

    if let Some(mut fault) = first {
        fault.reasons = all_reasons;
        return Some(fault);
    }
    None
}

fn strip_md_token(s: &str) -> String {
    s.trim()
        .trim_matches(|c: char| matches!(c, '*' | '_' | '`' | ' ' | '\t'))
        .to_string()
}

fn is_ac_or_ca_id(raw: &str) -> Option<String> {
    let clean = strip_md_token(raw);
    let upper = clean.to_ascii_uppercase();
    let rest = if let Some(r) = upper.strip_prefix("AC") {
        r
    } else {
        upper.strip_prefix("CA")?
    };
    let rest_trim = rest.trim_start_matches(['-', '_']);
    let digits: String = rest_trim.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        return None;
    }
    // Asegurar que el identificador no sea una palabra común como "ACTO" o "ACTUAL"
    let after_digits = &rest_trim[digits.len()..];
    if !after_digits.is_empty()
        && !after_digits.starts_with(|c: char| c.is_whitespace() || matches!(c, ':' | '-' | '—' | '–' | ')' | ']'))
    {
        return None;
    }
    let prefix = if upper.starts_with("AC") { "AC" } else { "CA" };
    Some(format!("{prefix}-{digits}"))
}

fn forbidden_ac_status_token(cell: &str) -> Option<&'static str> {
    let clean = strip_md_token(cell);
    if clean.is_empty() {
        return None;
    }
    // Primer token de la celda (antes de espacio, guion largo, paréntesis, etc.)
    let first_tok = clean
        .split(|c: char| c.is_whitespace() || matches!(c, '—' | '–' | ':' | ',' | ';' | '(' | '/'))
        .map(strip_md_token)
        .find(|t| !t.is_empty())?;
    let up = first_tok.to_ascii_uppercase();
    ["PARCIAL", "FAIL", "NO_APTO", "ABIERTO", "PENDIENTE"]
        .into_iter()
        .find(|&bad| up == bad || (bad == "PENDIENTE" && up.starts_with("PENDIENTE-")))
}

fn split_md_table_cells(line: &str) -> Vec<String> {
    let trimmed = line.trim();
    let inner = trimmed.strip_prefix('|').unwrap_or(trimmed);
    let inner = inner.strip_suffix('|').unwrap_or(inner);
    let mut cells = Vec::new();
    let mut cur = String::new();
    let mut chars = inner.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' && chars.peek() == Some(&'|') {
            cur.push('|');
            chars.next();
        } else if c == '|' {
            cells.push(cur);
            cur = String::new();
        } else {
            cur.push(c);
        }
    }
    cells.push(cur);
    cells
}

/// Cabecera de columna de estado/veredicto (AUT-280).
/// Primer token tras strip ∈ {RESULTADO, ESTADO, VEREDICTO, STATUS} (cubre «Estado Tekton»).
fn is_ac_status_header_cell(cell: &str) -> bool {
    let clean = strip_md_token(cell);
    if clean.is_empty() {
        return false;
    }
    let Some(first) = clean
        .split_whitespace()
        .map(strip_md_token)
        .find(|t| !t.is_empty())
    else {
        return false;
    };
    matches!(
        first.to_ascii_uppercase().as_str(),
        "RESULTADO" | "ESTADO" | "VEREDICTO" | "STATUS"
    )
}

fn is_md_table_separator_row(cells: &[String]) -> bool {
    !cells.is_empty()
        && cells.iter().all(|c| {
            let t = c.trim();
            !t.is_empty() && t.chars().all(|ch| matches!(ch, '-' | ':' | ' '))
        })
}

fn scan_ac_matrix_body(body: &str, source: &str, reasons: &mut Vec<String>) {
    let mut status_col: Option<usize> = None;
    let mut in_table = false;
    for line in body.lines() {
        let t = line.trim();
        if t.starts_with('|') {
            in_table = true;
            let cells = split_md_table_cells(t);
            if cells.len() < 2 {
                continue;
            }
            if is_md_table_separator_row(&cells) {
                continue;
            }
            // Cabecera / fila no-dato: resolver columna de estado (D2).
            if is_ac_or_ca_id(&cells[0]).is_none() {
                if let Some(idx) = cells.iter().position(|c| is_ac_status_header_cell(c)) {
                    status_col = Some(idx);
                }
                continue;
            }
            if let Some(ac_id) = is_ac_or_ca_id(&cells[0]) {
                match status_col {
                    Some(idx) if idx < cells.len() => {
                        if let Some(bad) = forbidden_ac_status_token(&cells[idx]) {
                            reasons.push(format!("{source}_{ac_id}={bad}"));
                        }
                    }
                    // Fail-closed: sin cabecera reconocible → escanear cells[1..] (D3).
                    _ => {
                        for cell in &cells[1..] {
                            if let Some(bad) = forbidden_ac_status_token(cell) {
                                reasons.push(format!("{source}_{ac_id}={bad}"));
                                break;
                            }
                        }
                    }
                }
            }
            continue;
        }
        // Salir de tabla: no contaminar tablas posteriores (D4).
        if in_table {
            status_col = None;
            in_table = false;
        }
        // Ítems de lista: `- **AC-5:** PARCIAL ...` o `* CA-1: NO_APTO`
        if let Some(rest) = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")) {
            if let Some((head, tail)) = rest.split_once(':') {
                if let Some(ac_id) = is_ac_or_ca_id(head) {
                    if let Some(bad) = forbidden_ac_status_token(tail) {
                        reasons.push(format!("{source}_{ac_id}={bad}"));
                    }
                }
            }
        }
    }
}

fn check_c5_ac_matrix(repo: &Path, persist: &str) -> Option<CoherenceFault> {
    let mut reasons = Vec::new();
    for file in ["execution.md", "validacion.md"] {
        let path = persist_join(repo, persist, file);
        if !path.is_file() {
            continue;
        }
        if let Ok(raw) = fs::read_to_string(&path) {
            let body = strip_frontmatter(&raw);
            let source = file.trim_end_matches(".md");
            scan_ac_matrix_body(&body, source, &mut reasons);
        }
    }
    if reasons.is_empty() {
        return None;
    }
    Some(CoherenceFault {
        friction_id: FRICTION_AC_PARTIAL.into(),
        message: format!(
            "global APTO incoherente con matriz AC/CA no cerrada: {}",
            reasons.join(", ")
        ),
        reasons,
    })
}

fn is_trunk_gate_key(key: &str) -> bool {
    let up = key.trim().to_ascii_uppercase();
    matches!(
        up.as_str(),
        "F2_DOC_GATE" | "F3_TECH_GATE" | "F4_RBAC_GATE" | "ROOT_TOPOLOGY_CLEAN"
    ) || up.starts_with("DOC_HONESTY_")
}

fn check_trunk_gates(
    validacion_fm: &std::collections::HashMap<String, YamlValue>,
) -> Option<CoherenceFault> {
    let Some(YamlValue::Mapping(checks)) = validacion_fm.get("checks") else {
        return None;
    };
    let mut reasons = Vec::new();
    for (k, v) in checks {
        let Some(key_str) = yaml_str(k) else {
            continue;
        };
        if !is_trunk_gate_key(&key_str) {
            continue;
        }
        if let Some(val_str) = yaml_str(v) {
            if ci_eq(&val_str, "NO_APTO") {
                reasons.push(format!("trunk_gate_{key_str}={val_str}"));
            }
        }
    }
    if reasons.is_empty() {
        return None;
    }
    Some(CoherenceFault {
        friction_id: FRICTION_TRUNK_GATE.into(),
        message: format!(
            "global APTO rechazado: check troncal en NO_APTO ({})",
            reasons.join(", ")
        ),
        reasons,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::cycle_persist::{PersistKind, PersistRef};
    use std::io::Write;

    fn write_md(dir: &Path, name: &str, body: &str) {
        let p = dir.join(name);
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).expect("mkdir");
        }
        let mut f = fs::File::create(&p).expect("create");
        f.write_all(body.as_bytes()).expect("write");
    }

    fn fixture_ref() -> String {
        PersistRef::canonical(PersistKind::Feature, "fixture-lab-ka-close")
            .unwrap()
            .as_relative_path()
            .to_string()
    }

    fn persist_dir(root: &Path) -> PathBuf {
        let p = root.join(fixture_ref());
        fs::create_dir_all(&p).expect("persist");
        p
    }

    #[test]
    fn ka_close_1_execution_blocked_rejects_apto() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let persist = persist_dir(repo);
        write_md(
            &persist,
            "validacion.md",
            "---\nglobal: APTO\n---\n\n# ok\n",
        );
        write_md(
            &persist,
            "execution.md",
            "---\nverdict: blocked\nstatus: partial\n---\n\n# exec\n",
        );
        write_md(
            &persist,
            "plan.md",
            "---\nphases: [H0]\n---\n\n# H0\n",
        );
        // Mark H0 closed so only C2 fires as primary
        write_md(
            &persist,
            "execution.md",
            "---\nverdict: blocked\nstatus: partial\nphases_closed: [H0]\n---\n\n# exec\nH0 closed\n",
        );

        let rel = &fixture_ref();
        let err = validate_apto_coherence(repo, rel).expect_err("must block");
        assert_eq!(err.friction_id, FRICTION_EXECUTION_BLOCKED);
        assert!(err.message.contains("blocked") || err.reasons.iter().any(|r| r.contains("blocked")));
    }

    #[test]
    fn ka_close_2_open_phases_rejects_apto() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let persist = persist_dir(repo);
        write_md(
            &persist,
            "validacion.md",
            "---\nglobal: APTO\n---\n\n# ok\n",
        );
        write_md(
            &persist,
            "execution.md",
            "---\nverdict: ok\nstatus: complete\nphases_closed: [H0]\n---\n\n# H0 closed\n",
        );
        write_md(
            &persist,
            "plan.md",
            "---\nphases:\n  - H0\n  - H1\n  - H2\n---\n\n# Plan\n\n## H0 — done\n## H1 — open\n## H2 — open\n",
        );

        let rel = &fixture_ref();
        let err = validate_apto_coherence(repo, rel).expect_err("must block open phases");
        assert_eq!(err.friction_id, FRICTION_OPEN_PHASES);
        assert!(err.reasons.iter().any(|r| r.contains("H1") || r.contains("H2")));
    }

    #[test]
    fn ka_close_3_resolution_denylist_rejects_apto() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let persist = persist_dir(repo);
        write_md(
            &persist,
            "validacion.md",
            "---\nglobal: APTO\nresolution: PASS_H1_MILESTONE\nmilestone: H1-only\nh2_h6_deferred: true\n---\n\n# ok\n",
        );
        write_md(
            &persist,
            "execution.md",
            "---\nverdict: ok\nstatus: complete\nphases_closed: [H0]\n---\n\n# H0 closed\n",
        );
        write_md(
            &persist,
            "plan.md",
            "---\nphases: [H0]\n---\n\n# H0\n",
        );

        let rel = &fixture_ref();
        let err = validate_apto_coherence(repo, rel).expect_err("must block resolution");
        assert_eq!(err.friction_id, FRICTION_RESOLUTION);
        assert!(err.reasons.iter().any(|r| r.contains("PASS_H1_MILESTONE") || r.contains("milestone") || r.contains("deferred")));
    }

    #[test]
    fn apto_coherence_noop_without_apto() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let persist = persist_dir(repo);
        write_md(
            &persist,
            "validacion.md",
            "---\nglobal: NO_APTO\n---\n\n# no\n",
        );
        write_md(
            &persist,
            "execution.md",
            "---\nverdict: blocked\nstatus: partial\n---\n\n# exec\n",
        );
        let rel = &fixture_ref();
        validate_apto_coherence(repo, rel).expect("noop");
    }

    #[test]
    fn apto_coherence_lab_skip() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let persist = persist_dir(repo);
        write_md(
            &persist,
            "validacion.md",
            "---\nglobal: APTO\n---\n\n# ok\n",
        );
        write_md(
            &persist,
            "execution.md",
            "---\nverdict: blocked\nstatus: partial\n---\n\n# exec\n",
        );
        std::env::set_var(LAB_SKIP_ENV, "1");
        let rel = &fixture_ref();
        let r = validate_apto_coherence(repo, rel);
        std::env::remove_var(LAB_SKIP_ENV);
        r.expect("lab skip");
    }

    #[test]
    fn coherent_apto_passes() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let persist = persist_dir(repo);
        write_md(
            &persist,
            "validacion.md",
            "---\nglobal: APTO\n---\n\n# ok\n",
        );
        write_md(
            &persist,
            "execution.md",
            "---\nverdict: ok\nstatus: complete\nphases_closed: [H0, H1]\n---\n\n# H0 closed\n# H1 forged\n",
        );
        write_md(
            &persist,
            "plan.md",
            "---\nphases: [H0, H1]\n---\n\n## H0\n## H1\n",
        );
        let rel = &fixture_ref();
        validate_apto_coherence(repo, rel).expect("coherent");
    }

    #[test]
    fn ka_ac_partial_1_matrix_rejects_apto() {
        for bad_state in ["PARCIAL", "FAIL", "NO_APTO", "ABIERTO", "PENDIENTE"] {
            let tmp = tempfile::tempdir().expect("tempdir");
            let repo = tmp.path();
            let persist = persist_dir(repo);
            write_md(
                &persist,
                "validacion.md",
                "---\nglobal: APTO\n---\n\n# ok\n",
            );
            write_md(
                &persist,
                "execution.md",
                &format!(
                    "---\nverdict: ok\nstatus: complete\nphases_closed: [H0]\n---\n\n# exec\n\n| AC | Estado |\n|---|---|\n| AC-1 | **PASS** — sin pendientes |\n| AC-5 | **{bad_state}** — pendiente |\n"
                ),
            );
            write_md(&persist, "plan.md", "---\nphases: [H0]\n---\n\n# H0\n");

            let rel = &fixture_ref();
            let err = validate_apto_coherence(repo, rel).expect_err("must block AC partial");
            assert_eq!(err.friction_id, FRICTION_AC_PARTIAL);
            assert!(err.reasons.iter().any(|r| r.contains("AC-5")));
        }
    }

    #[test]
    fn ka_ac_partial_1_passing_matrix_with_notes_passes() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let persist = persist_dir(repo);
        write_md(
            &persist,
            "validacion.md",
            "---\nglobal: APTO\nchecks:\n  F2_DOC_GATE: APTO\n  F3_TECH_GATE: APTO\n  F4_RBAC_GATE: APTO\n  ROOT_TOPOLOGY_CLEAN: APTO\n---\n\n| AC | Estado |\n|---|---|\n| AC-1 | **APTO** — sin pendientes |\n",
        );
        write_md(
            &persist,
            "execution.md",
            "---\nverdict: ok\nstatus: complete\nphases_closed: [H0]\n---\n\n| AC | Estado |\n|---|---|\n| AC-1 | **PASS** — sin fail ni abiertos |\n",
        );
        write_md(&persist, "plan.md", "---\nphases: [H0]\n---\n\n# H0\n");
        let rel = &fixture_ref();
        validate_apto_coherence(repo, rel).expect("passing matrix");
    }

    #[test]
    fn ka_gate_trunk_2_no_apto_rejects_apto() {
        for gate in [
            "F2_DOC_GATE",
            "F3_TECH_GATE",
            "F4_RBAC_GATE",
            "ROOT_TOPOLOGY_CLEAN",
            "DOC_HONESTY_AC5_MATRIX",
        ] {
            let tmp = tempfile::tempdir().expect("tempdir");
            let repo = tmp.path();
            let persist = persist_dir(repo);
            write_md(
                &persist,
                "validacion.md",
                &format!(
                    "---\nglobal: APTO\nchecks:\n  {gate}: NO_APTO\nnon_blocking_findings:\n  - {gate}\n---\n\n# v\n"
                ),
            );
            write_md(
                &persist,
                "execution.md",
                "---\nverdict: ok\nstatus: complete\nphases_closed: [H0]\n---\n\n# H0 closed\n",
            );
            write_md(&persist, "plan.md", "---\nphases: [H0]\n---\n\n# H0\n");

            let rel = &fixture_ref();
            let err = validate_apto_coherence(repo, rel).expect_err("must block trunk gate NO_APTO");
            assert_eq!(err.friction_id, FRICTION_TRUNK_GATE);
            assert!(err.reasons.iter().any(|r| r.contains(gate)));
        }
    }

    #[test]
    fn ka_close_4_man50_counterfactual() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let persist = persist_dir(repo);
        write_md(
            &persist,
            "validacion.md",
            "---\nglobal: APTO\nchecks:\n  F2_DOC_GATE: APTO\n  F3_TECH_GATE: NO_APTO\n  F4_RBAC_GATE: APTO\n  DOC_HONESTY_AC5_MATRIX: NO_APTO\n  ROOT_TOPOLOGY_CLEAN: APTO\n---\n\n# MAN-50\n",
        );
        write_md(
            &persist,
            "execution.md",
            "---\nverdict: ok\nstatus: executed\n---\n\n## AC matrix (Tekton)\n\n| AC | Estado Tekton |\n|---|---|\n| AC-1 | **PASS** |\n| AC-5 | **PARCIAL** — suite workspace pendiente |\n",
        );
        let rel = &fixture_ref();
        let err = validate_apto_coherence(repo, rel).expect_err("MAN-50 counterfactual must block");
        assert_eq!(err.friction_id, FRICTION_AC_PARTIAL);
        assert!(err.reasons.iter().any(|r| r.contains("AC-5=PARCIAL")));
        assert!(err.reasons.iter().any(|r| r.contains("F3_TECH_GATE=NO_APTO")));
        assert!(err.reasons.iter().any(|r| r.contains("DOC_HONESTY_AC5_MATRIX=NO_APTO")));
    }

    #[test]
    fn aut193_yaml_duplicate_blocks_doc_closure_without_apto() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let persist = persist_dir(repo);
        write_md(
            &persist,
            "validacion.md",
            "---\nglobal: NO_APTO\n---\n\n# pending\n",
        );
        write_md(
            &persist,
            "plan.md",
            "---\nfeature_name: dup-case\nfeature_name: dup-case-2\nphases: [H0]\n---\n\n# plan\n",
        );
        write_md(
            &persist,
            "execution.md",
            "---\nphases_closed: [H0]\n---\n\n# H0 closed\n",
        );
        let rel = &fixture_ref();
        let err = validate_doc_closure_coherence(repo, rel).expect_err("dup yaml");
        assert!(
            err.friction_id == FRICTION_YAML_DUPLICATE
                || err.reasons.iter().any(|r| r.contains("yaml_duplicate")),
            "friction={} reasons={:?}",
            err.friction_id,
            err.reasons
        );
    }

    #[test]
    fn aut193_open_phase_blocks_doc_closure_without_apto() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let persist = persist_dir(repo);
        write_md(&persist, "plan.md", "---\nphases:\n  - id: H0\n  - id: H1\n---\n\n# plan\n");
        write_md(
            &persist,
            "execution.md",
            "---\nphases_closed: [H0]\n---\n\n# H0 done\n",
        );
        let rel = &fixture_ref();
        let err = validate_doc_closure_coherence(repo, rel).expect_err("open phase");
        assert_eq!(err.friction_id, FRICTION_OPEN_PHASES);
    }

    #[test]
    fn aut193_body_literal_parcial_blocks_without_apto() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let persist = persist_dir(repo);
        write_md(&persist, "plan.md", "---\nphases: [H0]\n---\n\n# plan\n");
        write_md(
            &persist,
            "execution.md",
            "---\nphases_closed: [H0]\n---\n\nEstado PARCIAL en verificación manual\n",
        );
        let rel = &fixture_ref();
        let err = validate_doc_closure_coherence(repo, rel).expect_err("parcial");
        assert_eq!(err.friction_id, FRICTION_EXECUTION_LITERALS);
        assert!(
            err.reasons
                .iter()
                .any(|r| r.contains("literal=parcial"))
        );
    }

    #[test]
    fn aut193_coherent_structural_allows_without_apto() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let persist = persist_dir(repo);
        write_md(&persist, "plan.md", "---\nphases: [H0]\n---\n\n# plan\n");
        write_md(
            &persist,
            "execution.md",
            "---\nphases_closed: [H0]\n---\n\n# H0 closed done\n",
        );
        let rel = &fixture_ref();
        validate_doc_closure_coherence(repo, rel).expect("structural ok");
    }

    #[test]
    fn aut193_shell_rejected_blocks_doc_closure() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let persist = persist_dir(repo);
        write_md(&persist, "plan.md", "---\nphases: [H0]\n---\n\n# plan\n");
        write_md(
            &persist,
            "execution.md",
            "---\nphases_closed: [H0]\n---\n\nFase Shell Rejected por MCP\n",
        );
        let rel = &fixture_ref();
        let err = validate_doc_closure_coherence(repo, rel).expect_err("shell rejected");
        assert_eq!(err.friction_id, FRICTION_EXECUTION_LITERALS);
        assert!(
            err.reasons
                .iter()
                .any(|r| r.contains("literal=shell_rejected"))
        );
    }

    #[test]
    fn aut176_doc_closure_blocks_verdict_ok_without_global() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let persist = persist_dir(repo);
        write_md(&persist, "validacion.md", "---\nverdict: ok\n---\n\n# v\n");
        let rel = &fixture_ref();
        let err = validate_doc_closure_coherence(repo, rel).expect_err("must block missing global");
        assert_eq!(err.friction_id, FRICTION_VALIDACION_SCHEMA);
        assert!(err.reasons.iter().any(|r| r == "validacion_global_missing"));
        assert!(err.reasons.iter().any(|r| r == "verdict_without_global"));

        let mut state = serde_json::json!({});
        let out = crate::engine::phase_capsules::capsule_feature_pbi_archive(
            repo,
            &serde_json::json!({"persist_ref": rel}),
            &mut state,
        )
        .expect("archive gate response");
        assert_eq!(out["status"], "blocked");
        assert_eq!(out["friction_id"], FRICTION_VALIDACION_SCHEMA);
    }

    #[test]
    fn aut176_doc_closure_blocks_non_canonical_global() {
        for bad in ["OK", "PARCIAL"] {
            let tmp = tempfile::tempdir().expect("tempdir");
            let repo = tmp.path();
            let persist = persist_dir(repo);
            write_md(
                &persist,
                "validacion.md",
                &format!("---\nglobal: {bad}\n---\n\n# v\n"),
            );
            let rel = &fixture_ref();
            let err =
                validate_doc_closure_coherence(repo, rel).expect_err("must block non-canonical");
            assert_eq!(err.friction_id, FRICTION_VALIDACION_SCHEMA);
            assert!(
                err.reasons
                    .iter()
                    .any(|r| r == "validacion_global_non_canonical")
            );
        }
    }

    #[test]
    fn aut176_doc_closure_blocks_global_verdict_contradiction() {
        for (g, v) in [("APTO", "fail"), ("NO_APTO", "ok")] {
            let tmp = tempfile::tempdir().expect("tempdir");
            let repo = tmp.path();
            let persist = persist_dir(repo);
            write_md(
                &persist,
                "validacion.md",
                &format!("---\nglobal: {g}\nverdict: {v}\n---\n\n# v\n"),
            );
            let rel = &fixture_ref();
            let err =
                validate_doc_closure_coherence(repo, rel).expect_err("must block contradiction");
            assert_eq!(err.friction_id, FRICTION_VALIDACION_SCHEMA);
            assert!(
                err.reasons
                    .iter()
                    .any(|r| r == "validacion_global_verdict_contradiction")
            );
        }
    }

    #[test]
    fn aut176_doc_closure_allows_canonical_no_apto_and_apto() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let persist = persist_dir(repo);
        write_md(
            &persist,
            "validacion.md",
            "---\nglobal: NO_APTO\nverdict: fail\n---\n\n# no apto\n",
        );
        let rel = &fixture_ref();
        validate_doc_closure_coherence(repo, rel).expect("canonical NO_APTO passes schema gate");

        write_md(&persist, "plan.md", "---\nphases: [H1]\n---\n");
        write_md(
            &persist,
            "execution.md",
            "---\nverdict: ok\nstatus: forge-complete\nphases_closed: [H1]\n---\n\n# ok\n",
        );
        write_md(
            &persist,
            "validacion.md",
            "---\nglobal: APTO\nverdict: ok\n---\n\n# apto\n",
        );
        validate_doc_closure_coherence(repo, rel).expect("canonical APTO + verdict ok passes");
    }

    #[test]
    fn aut176_friction_validacion_schema_classified_no_unclassified() {
        let mapped = sddia_io::map_friction_code(FRICTION_VALIDACION_SCHEMA);
        assert_eq!(mapped.code, sddia_io::FrictionCodeDto::DocCoherence);
    }

    #[test]
    fn aut176_c5_ac_matrix_ignores_escaped_pipe_no_apto_in_description() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let persist = persist_dir(repo);
        write_md(&persist, "plan.md", "---\nphases: [H1]\n---\n");
        write_md(
            &persist,
            "execution.md",
            "---\nverdict: ok\nstatus: forge-complete\nphases_closed: [H1]\n---\n\n# ok\n",
        );
        write_md(
            &persist,
            "validacion.md",
            "---\nglobal: APTO\nverdict: ok\n---\n\n| ID | Criterio | Resultado | Evidencia |\n|---|---|---|---|\n| AC-2 | Fail-closed `global: APTO\\|NO_APTO` + fricción | **APTO** | ok |\n",
        );
        let rel = &fixture_ref();
        validate_apto_coherence(repo, rel).expect("escaped pipe in description must not trigger NO_APTO");
    }
    #[test]
    fn aut280_descriptive_cell_fail_token_with_resultado_apto_passes() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let persist = persist_dir(repo);
        write_md(&persist, "plan.md", "---\nphases: [H1]\n---\n");
        write_md(
            &persist,
            "execution.md",
            "---\nverdict: ok\nstatus: forge-complete\nphases_closed: [H1]\n---\n\n# ok\n",
        );
        write_md(
            &persist,
            "validacion.md",
            "---\nglobal: APTO\nverdict: ok\n---\n\n| ID | Criterio | Resultado | Evidencia |\n|---|---|---|---|\n| AC-7 | FAIL closed si falta evidencia | **APTO** | gate verde |\n| AC-8 | NO_APTO cuando trunk gate rojo | **APTO** | ok |\n| AC-9 | PARCIAL hasta smoke e2e | **APTO** | smoke ok |\n| AC-10 | ABIERTO hasta firma | **APTO** | firmado |\n| AC-11 | PENDIENTE de smoke | **PASS** | ok |\n",
        );
        let rel = &fixture_ref();
        validate_apto_coherence(repo, rel)
            .expect("descriptive FAIL/NO_APTO/PARCIAL/ABIERTO/PENDIENTE must not friction when Resultado APTO");
    }

    #[test]
    fn aut280_resultado_parcial_still_blocks() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let persist = persist_dir(repo);
        write_md(&persist, "plan.md", "---\nphases: [H1]\n---\n");
        write_md(
            &persist,
            "execution.md",
            "---\nverdict: ok\nstatus: forge-complete\nphases_closed: [H1]\n---\n\n# ok\n",
        );
        write_md(
            &persist,
            "validacion.md",
            "---\nglobal: APTO\nverdict: ok\n---\n\n| ID | Criterio | Resultado | Evidencia |\n|---|---|---|---|\n| AC-5 | suite workspace | **PARCIAL** | pendiente |\n",
        );
        let rel = &fixture_ref();
        let err = validate_apto_coherence(repo, rel).expect_err("Resultado PARCIAL must block");
        assert_eq!(err.friction_id, FRICTION_AC_PARTIAL);
        assert!(err.reasons.iter().any(|r| r.contains("AC-5")));
    }

    #[test]
    fn aut280_estado_header_two_col_still_blocks() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let persist = persist_dir(repo);
        write_md(&persist, "plan.md", "---\nphases: [H0]\n---\n\n# H0\n");
        write_md(
            &persist,
            "execution.md",
            "---\nverdict: ok\nstatus: complete\nphases_closed: [H0]\n---\n\n| AC | Estado |\n|---|---|\n| AC-1 | **PASS** — sin pendientes |\n| AC-5 | **FAIL** — pendiente |\n",
        );
        write_md(&persist, "validacion.md", "---\nglobal: APTO\n---\n\n# ok\n");
        let rel = &fixture_ref();
        let err = validate_apto_coherence(repo, rel).expect_err("Estado FAIL must block");
        assert_eq!(err.friction_id, FRICTION_AC_PARTIAL);
        assert!(err.reasons.iter().any(|r| r.contains("AC-5")));
    }

    #[test]
    fn aut280_no_status_header_fail_closed_scans_all() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let persist = persist_dir(repo);
        write_md(&persist, "plan.md", "---\nphases: [H1]\n---\n");
        write_md(
            &persist,
            "execution.md",
            "---\nverdict: ok\nstatus: forge-complete\nphases_closed: [H1]\n---\n\n# ok\n",
        );
        write_md(
            &persist,
            "validacion.md",
            "---\nglobal: APTO\nverdict: ok\n---\n\n| AC | Nota |\n|---|---|\n| AC-3 | NO_APTO en descripción de nota |\n",
        );
        let rel = &fixture_ref();
        let err = validate_apto_coherence(repo, rel)
            .expect_err("fail-closed must still scan cells[1..] without status header");
        assert_eq!(err.friction_id, FRICTION_AC_PARTIAL);
        assert!(err.reasons.iter().any(|r| r.contains("AC-3")));
    }

}
