//! Aduana de cierre parental (MAN-46 / KZ-3).
//! Hito/hijo no cierra PBI padre ni tracker: Done/success parental exige AC verdes
//! del mismo `persist_ref` **o** refine sellado de reducción de alcance previo.

use crate::engine::cycle_persist::{self, PersistRef, RepoArtifactFs};
use sw_cycle_persist::ArtifactFsPort;
use serde_yaml::Value as YamlValue;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

pub const LAB_SKIP_ENV: &str = "SDDIA_LAB_SKIP_PARENTAL_CLOSE_GATE";
pub const FRICTION_ROLLUP: &str = "parental_close_rollup_denied";
pub const FRICTION_SUCCESS: &str = "parental_close_success_denied";
pub const FRICTION_NARRATIVE: &str = "parental_close_narrative_denied";
pub const FRICTION_SCOPE_CUT: &str = "parental_close_scope_cut_denied";

const OPERATOR_HINT: &str = "Cerrar AC del persist_ref padre o sellar refine de reducción de alcance antes del Done/success parental; no narrar ciclo cerrado en el padre";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParentalCloseIntent {
    Rollup,
    SuccessSeal,
    NarrativeCheck,
}

#[derive(Debug, Clone, Default)]
pub struct ParentalCloseEvidence {
    pub merge_or_stamp_at: Option<String>,
    pub intent: Option<ParentalCloseIntent>,
    pub child_ref: Option<String>,
    pub same_pass_validacion_rewrite: bool,
}

impl ParentalCloseEvidence {
    pub fn rollup(child_ref: Option<&str>) -> Self {
        Self {
            intent: Some(ParentalCloseIntent::Rollup),
            child_ref: child_ref.map(str::to_string),
            ..Default::default()
        }
    }
    pub fn success_seal() -> Self {
        Self {
            intent: Some(ParentalCloseIntent::SuccessSeal),
            ..Default::default()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParentalCloseFault {
    pub friction_id: String,
    pub message: String,
    pub reasons: Vec<String>,
    pub parent_ref: Option<String>,
    pub child_ref: Option<String>,
}

impl ParentalCloseFault {
    pub fn operator_hint(&self) -> &'static str {
        OPERATOR_HINT
    }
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
    let base = persist_ref.trim().trim_start_matches("./").trim_end_matches('/');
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

fn fm_str(fm: &HashMap<String, YamlValue>, key: &str) -> Option<String> {
    fm.get(key).and_then(yaml_str).filter(|s| !s.is_empty())
}

fn ci_eq(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

fn looks_like_persist_path(s: &str) -> bool {
    let t = s.trim().trim_start_matches("./");
    PersistRef::parse_existing(t).is_ok()
}

pub fn resolve_persist_ref(repo: &Path, parent_ref_or_persist: &str) -> Option<String> {
    let raw = parent_ref_or_persist.trim().trim_start_matches("./").trim_end_matches('/');
    if raw.is_empty() {
        return None;
    }
    if looks_like_persist_path(raw)
        && (repo.join(raw).join("objectives.md").is_file()
            || repo.join(raw).join("validacion.md").is_file()
            || sw_cycle_persist::slots::PAIRED_SLOTS.iter()
                .any(|slot| repo.join(raw).join(format!("{slot}.json")).is_file()))
    {
        return Some(raw.to_string());
    }
    scan_persist_for_issue(repo, raw)
}

fn scan_persist_for_issue(repo: &Path, issue_ref: &str) -> Option<String> {
    let needle = issue_ref.trim();
    if needle.is_empty() {
        return None;
    }
    for root_name in cycle_persist::persist_kind_roots() {
        let root = repo.join(root_name);
        let Ok(entries) = fs::read_dir(&root) else {
            continue;
        };
        for ent in entries.flatten() {
            let path = ent.path();
            if !path.is_dir() {
                continue;
            }
            let name = ent.file_name().to_string_lossy().to_string();
            if name.starts_with('_') {
                continue;
            }
            for fname in ["objectives.md", "spec.md", "validacion.md", "clarify.md"] {
                let md = path.join(fname);
                if !md.is_file() {
                    continue;
                }
                let rel_md = path
                    .strip_prefix(repo)
                    .ok()?
                    .join(fname)
                    .to_string_lossy()
                    .replace('\\', "/");
                let Ok(fm) = cycle_persist::read_frontmatter_map(&RepoArtifactFs::new(repo), &rel_md)
                else {
                    continue;
                };
                for key in ["pbi_ref", "tracker_ref", "parent_ref", "historia_ref"] {
                    if let Some(v) = fm_str(&fm, key) {
                        if ci_eq(&v, needle) {
                            let rel = path.strip_prefix(repo).ok()?.to_string_lossy();
                            return Some(rel.replace('\\', "/"));
                        }
                    }
                }
            }
        }
    }
    None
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

fn open_acs_for_persist(repo: &Path, persist: &str) -> Result<Vec<String>, ParentalCloseFault> {
    let fs = RepoArtifactFs::new(repo);
    let pref = PersistRef::parse_existing(persist.trim()).map_err(|e| ParentalCloseFault {
        friction_id: FRICTION_SUCCESS.into(),
        message: format!("persist_ref inválido: {e}"),
        reasons: vec!["persist_ref_invalid".into()],
        parent_ref: Some(persist.to_string()),
        child_ref: None,
    })?;
  let obj_rel = format!("{}/objectives.md", pref.as_relative_path());
    if !fs.exists(&obj_rel) {
        return Ok(vec!["objectives_missing".into()]);
    }
    cycle_persist::open_acs(&fs, &pref).map_err(|e| ParentalCloseFault {
        friction_id: FRICTION_SUCCESS.into(),
        message: e,
        reasons: vec!["open_acs".into()],
        parent_ref: Some(persist.to_string()),
        child_ref: None,
    })
}

fn parse_instant_approx(raw: &str) -> Option<i64> {
    let t = raw.trim();
    if let Ok(n) = t.parse::<i64>() {
        return Some(n);
    }
    let digits: String = t.chars().filter(|c| c.is_ascii_digit()).take(14).collect();
    if digits.len() >= 8 {
        digits.parse().ok()
    } else {
        None
    }
}

fn prior_scope_refine_unpaired(
    repo: &Path,
    persist: &str,
    merge_or_stamp_at: Option<&str>,
) -> Result<bool, ParentalCloseFault> {
    prior_scope_refine(repo, persist, merge_or_stamp_at, &["clarify.md"])
}

fn prior_scope_refine(
    repo: &Path,
    persist: &str,
    merge_or_stamp_at: Option<&str>,
    sources: &[&str],
) -> Result<bool, ParentalCloseFault> {
    for fname in sources {
        let path = persist_join(repo, persist, fname);
        if !path.is_file() {
            continue;
        }
        let rel = path
            .strip_prefix(repo)
            .ok()
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .unwrap_or_default();
        let Ok(fm) = cycle_persist::read_frontmatter_map(&RepoArtifactFs::new(repo), &rel) else {
            continue;
        };
        let sealed = fm_str(&fm, "scope_refine_sealed_at")
            .or_else(|| fm_str(&fm, "scope_cut_sealed_at"))
            .or_else(|| fm_str(&fm, "refine_sealed_at"));
        let laudado = fm_str(&fm, "scope_cut_laudado")
            .or_else(|| fm_str(&fm, "scope_reduction_lauded"))
            .map(|v| matches!(v.to_lowercase().as_str(), "true" | "1" | "yes" | "on"))
            .unwrap_or(false);
        if let Some(ref sealed_at) = sealed {
            if let (Some(sealed_n), Some(merge_n)) = (
                parse_instant_approx(sealed_at),
                merge_or_stamp_at.and_then(parse_instant_approx),
            ) {
                if sealed_n < merge_n {
                    return Ok(true);
                }
                continue;
            }
            return Ok(true);
        }
        if laudado {
            return Ok(true);
        }
    }
    let proof = persist_join(repo, persist, "scope_refine_proof.md");
    if proof.is_file() {
        let proof_rel = proof
            .strip_prefix(repo)
            .ok()
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .unwrap_or_default();
        if let Ok(fm) = cycle_persist::read_frontmatter_map(&RepoArtifactFs::new(repo), &proof_rel) {
            let sealed = fm_str(&fm, "sealed_at").or_else(|| fm_str(&fm, "occurred_at"));
            let reduction = fm_str(&fm, "scope_reduction")
                .map(|v| matches!(v.to_lowercase().as_str(), "true" | "1" | "yes" | "lauded"))
                .unwrap_or(false)
                || fm_str(&fm, "verdict").map(|v| ci_eq(&v, "refined")).unwrap_or(false);
            if reduction {
                if let (Some(merge_n), Some(sealed_n)) = (
                    merge_or_stamp_at.and_then(parse_instant_approx),
                    sealed.as_deref().and_then(parse_instant_approx),
                ) {
                    return Ok(sealed_n < merge_n);
                }
                return Ok(true);
            }
        }
    }
    Ok(false)
}

fn milestone_elevator_signals(fm: &HashMap<String, YamlValue>) -> Vec<String> {
    let mut reasons = Vec::new();
    if let Some(res) = fm_str(fm, "resolution") {
        let upper = res.to_ascii_uppercase();
        if ci_eq(&res, "PASS_H1_MILESTONE")
            || (upper.starts_with("PASS_") && upper.ends_with("_MILESTONE"))
        {
            reasons.push(format!("resolution={res}"));
        }
    }
    if let Some(ms) = fm_str(fm, "milestone") {
        let lower = ms.to_ascii_lowercase();
        if let Some(rest) = lower.strip_suffix("-only") {
            if let Some(stripped) = rest.trim().strip_prefix('h') {
                let digits: String = stripped.chars().take_while(|c| c.is_ascii_digit()).collect();
                if !digits.is_empty() && stripped.len() == digits.len() {
                    reasons.push(format!("milestone={ms}"));
                }
            }
        }
    }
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
                reasons.push(format!("{k}=true"));
            }
        }
    }
    reasons
}

fn narrative_ciclo_cerrado(body: &str) -> bool {
    let lower = body.to_ascii_lowercase();
    lower.contains("ciclo cerrado") || (lower.contains("ciclo") && lower.contains("cerrado"))
}

fn delivery_state_success(fm: &HashMap<String, YamlValue>) -> bool {
    fm_str(fm, "delivery_state")
        .map(|s| ci_eq(&s, "success"))
        .unwrap_or(false)
}

fn fault(
    friction_id: &str,
    message: &str,
    reasons: Vec<String>,
    parent_ref: Option<String>,
    child_ref: Option<String>,
) -> ParentalCloseFault {
    ParentalCloseFault {
        friction_id: friction_id.into(),
        message: message.into(),
        reasons,
        parent_ref,
        child_ref,
    }
}

pub fn assert_parental_close_allowed(
    repo: &Path,
    parent_ref_or_persist: &str,
    evidence: &ParentalCloseEvidence,
) -> Result<(), ParentalCloseFault> {
    if lab_skip() {
        return Ok(());
    }
    let intent = evidence.intent.unwrap_or(ParentalCloseIntent::SuccessSeal);
    let child_ref = evidence.child_ref.clone();
    let persist = resolve_persist_ref(repo, parent_ref_or_persist).ok_or_else(|| {
        fault(
            match intent {
                ParentalCloseIntent::Rollup => FRICTION_ROLLUP,
                ParentalCloseIntent::NarrativeCheck => FRICTION_NARRATIVE,
                ParentalCloseIntent::SuccessSeal => FRICTION_SUCCESS,
            },
            "no se pudo resolver persist_ref del padre para contrastar AC/refine (fail-closed)",
            vec!["parent_persist_unresolved".into()],
            Some(parent_ref_or_persist.trim().to_string()),
            child_ref.clone(),
        )
    })?;
    let integrity = |e: cycle_persist::V2SlotError| {
        fault(
            &e.friction_id("parental_close"),
            &e.to_string(),
            vec![e.reason_token(), format!("intent={intent:?}")],
            Some(persist.clone()),
            child_ref.clone(),
        )
    };
    let at = evidence.merge_or_stamp_at.as_deref();
    let (open_acs, prior_refine, v2_success) =
        match cycle_persist::inspect_repo_epoch(repo, &persist).map_err(integrity)? {
            cycle_persist::GateEpochSnapshot::V2Strict(snap) => (
                cycle_persist::open_acs_v2(&snap).map_err(integrity)?,
                prior_scope_refine_unpaired(repo, &persist, at)?,
                Some(snap.global_apto()),
            ),
            cycle_persist::GateEpochSnapshot::V1ReadOnly => (
                open_acs_for_persist(repo, &persist)?,
                prior_scope_refine(repo, &persist, at,
                    &["objectives.md", "clarify.md", "execution.md", "validacion.md"])?,
                None,
            ),
        };
    if evidence.same_pass_validacion_rewrite && !prior_refine {
        return Err(fault(
            FRICTION_SCOPE_CUT,
            "rewrite ad hoc de validacion.md en la misma pasada no sustituye refine sellado de reducción de alcance",
            vec!["same_pass_validacion_rewrite".into(), "no_prior_scope_refine".into()],
            Some(persist.clone()),
            child_ref.clone(),
        ));
    }
    let (elevators, narrates_close, claims_success) = match v2_success {
        Some(success) => (Vec::new(), false, success),
        None => legacy_validation_signals(repo, &persist),
    };
    let acs_open = !open_acs.is_empty();
    if !elevators.is_empty() && !prior_refine && (narrates_close || claims_success) {
        let mut reasons = elevators;
        reasons.push("no_prior_scope_refine".into());
        if narrates_close {
            reasons.push("narrative_ciclo_cerrado".into());
        }
        if claims_success {
            reasons.push("delivery_state_success".into());
        }
        return Err(fault(
            FRICTION_NARRATIVE,
            "narración/success parental con tokens de hito/diferimiento sin refine sellado previo",
            reasons,
            Some(persist.clone()),
            child_ref.clone(),
        ));
    }
    if narrates_close && acs_open && !prior_refine {
        let mut reasons: Vec<String> = open_acs.iter().map(|a| format!("parent_ac_open={a}")).collect();
        reasons.push("narrative_ciclo_cerrado".into());
        reasons.push("no_prior_scope_refine".into());
        return Err(fault(
            FRICTION_NARRATIVE,
            "prohibido narrar ciclo cerrado en el padre con AC abiertos sin refine de reducción",
            reasons,
            Some(persist.clone()),
            child_ref.clone(),
        ));
    }
    let closing = matches!(
        intent,
        ParentalCloseIntent::Rollup | ParentalCloseIntent::SuccessSeal
    ) || claims_success;
    if closing && acs_open && !prior_refine {
        let friction = match intent {
            ParentalCloseIntent::Rollup => FRICTION_ROLLUP,
            _ => FRICTION_SUCCESS,
        };
        let mut reasons: Vec<String> = open_acs.iter().map(|a| format!("parent_acs_open={a}")).collect();
        reasons.push("no_prior_scope_refine".into());
        return Err(fault(
            friction,
            "hito/hijo no cierra el PBI padre ni el tracker mientras haya AC abiertos sin refine de reducción",
            reasons,
            Some(persist),
            child_ref,
        ));
    }
    Ok(())
}

fn legacy_validation_signals(repo: &Path, persist: &str) -> (Vec<String>, bool, bool) {
    let fs = RepoArtifactFs::new(repo);
    let Ok(pref) = PersistRef::parse_existing(persist) else { return Default::default() };
    let rel = format!("{}/validacion.md", pref.as_relative_path());
    if !fs.exists(&rel) {
        return Default::default();
    }
    let raw = fs.read_text(&rel).unwrap_or_default();
    let fm = cycle_persist::read_frontmatter_map(&fs, &rel).unwrap_or_default();
    (
        milestone_elevator_signals(&fm),
        narrative_ciclo_cerrado(&strip_frontmatter(&raw)),
        delivery_state_success(&fm),
    )
}

pub fn assert_rollup_allowed(
    repo: &Path,
    parent_issue_ref: &str,
    child_ref: Option<&str>,
) -> Result<(), ParentalCloseFault> {
    assert_parental_close_allowed(repo, parent_issue_ref, &ParentalCloseEvidence::rollup(child_ref))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::cycle_persist::PersistKind;
    use std::io::Write;

    fn write_md(dir: &Path, name: &str, body: &str) {
        let p = dir.join(name);
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).expect("mkdir");
        }
        let mut f = fs::File::create(&p).expect("create");
        f.write_all(body.as_bytes()).expect("write");
    }

    fn parent_ref() -> String {
        PersistRef::canonical(PersistKind::Feature, "ka-mile-parent")
            .unwrap()
            .as_relative_path()
            .to_string()
    }

    fn parent_persist(repo: &Path) -> PathBuf {
        let p = repo.join(parent_ref());
        fs::create_dir_all(&p).expect("persist");
        p
    }

    static LAB_ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn ka_mile_1_rollup_denied_when_parent_acs_open() {
        let _guard = LAB_ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let persist = parent_persist(repo);
        write_md(&persist, "objectives.md", "---\npbi_ref: MAN-PARENT\n---\n\n| **AC-1** | x |\n| **AC-2** | y |\n");
        write_md(&persist, "validacion.md", "---\nglobal: NO_APTO\nchecks:\n  AC-1: pending\n  AC-2: pending\n---\n\n# abierto\n");
        let err = assert_rollup_allowed(repo, &parent_ref(), Some("MAN-CHILD"))
            .expect_err("deny");
        assert_eq!(err.friction_id, FRICTION_ROLLUP);
    }

    #[test]
    fn ka_mile_2_narrative_denied_with_milestone_tokens() {
        let _guard = LAB_ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let persist = parent_persist(repo);
        write_md(&persist, "objectives.md", "---\npbi_ref: MAN-PARENT\n---\n\n| **AC-1** | x |\n");
        write_md(&persist, "validacion.md", "---\nglobal: NO_APTO\ndelivery_state: success\nmilestone: H1-only\nh2_h6_deferred: true\nchecks:\n  AC-1: pending\n---\n\nEl ciclo queda cerrado tras el hito.\n");
        let err = assert_parental_close_allowed(
            repo,
            &parent_ref(),
            &ParentalCloseEvidence { intent: Some(ParentalCloseIntent::NarrativeCheck), ..Default::default() },
        ).expect_err("deny");
        assert_eq!(err.friction_id, FRICTION_NARRATIVE);
    }

    #[test]
    fn ka_mile_3_prior_refine_allows_success() {
        let _guard = LAB_ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let persist = parent_persist(repo);
        write_md(&persist, "objectives.md", "---\npbi_ref: MAN-PARENT\nscope_refine_sealed_at: \"2026-11-01T10:00:00Z\"\nscope_cut_laudado: true\n---\n\n| **AC-1** | laudeado |\n");
        write_md(&persist, "validacion.md", "---\nglobal: APTO\ndelivery_state: success\nchecks:\n  AC-1: PASS\n---\n\n# ok\n");
        write_md(&persist, "scope_refine_proof.md", "---\nverdict: refined\nscope_reduction: true\nsealed_at: \"2026-11-01T10:00:00Z\"\n---\n\n# refine\n");
        assert_parental_close_allowed(
            repo,
            &parent_ref(),
            &ParentalCloseEvidence {
                intent: Some(ParentalCloseIntent::SuccessSeal),
                merge_or_stamp_at: Some("2026-11-10T12:00:00Z".into()),
                ..Default::default()
            },
        ).expect("allow");
    }

    #[test]
    fn ka_mile_3_same_pass_rewrite_denied() {
        let _guard = LAB_ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let persist = parent_persist(repo);
        write_md(&persist, "objectives.md", "---\npbi_ref: MAN-PARENT\n---\n\n| **AC-1** | x |\n");
        write_md(&persist, "validacion.md", "---\nglobal: APTO\ndelivery_state: success\nchecks:\n  AC-1: PASS\n---\n\n# rewrite\n");
        let err = assert_parental_close_allowed(
            repo,
            &parent_ref(),
            &ParentalCloseEvidence {
                intent: Some(ParentalCloseIntent::SuccessSeal),
                same_pass_validacion_rewrite: true,
                ..Default::default()
            },
        ).expect_err("deny");
        assert_eq!(err.friction_id, FRICTION_SCOPE_CUT);
    }

    #[test]
    fn parental_close_lab_skip() {
        let _guard = LAB_ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let persist = parent_persist(repo);
        write_md(&persist, "objectives.md", "---\npbi_ref: MAN-PARENT\n---\n\n| **AC-1** | x |\n");
        std::env::set_var(LAB_SKIP_ENV, "1");
        let r = assert_rollup_allowed(repo, &parent_ref(), None);
        std::env::remove_var(LAB_SKIP_ENV);
        r.expect("lab skip");
    }

    #[test]
    fn resolve_persist_by_pbi_ref() {
        let _guard = LAB_ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let persist = parent_persist(repo);
        write_md(&persist, "objectives.md", "---\npbi_ref: MAN-43\n---\n\n# obj\n");
        assert_eq!(resolve_persist_ref(repo, "MAN-43").unwrap(), parent_ref());
    }

    fn refactor_persist(slug: &str) -> String {
        PersistRef::canonical(PersistKind::Refactor, slug)
            .unwrap()
            .as_relative_path()
            .to_string()
    }

    fn fix_persist(slug: &str) -> String {
        PersistRef::canonical(PersistKind::Fix, slug)
            .unwrap()
            .as_relative_path()
            .to_string()
    }

    #[test]
    fn aut241_fix_s_doc_plan_na_not_reported_open() {
        let _guard = LAB_ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let canon = fix_persist("aut241-lab");
        let persist = repo.join(&canon);
        fs::create_dir_all(&persist).expect("mkdir");
        write_md(
            &persist,
            "objectives.md",
            "---\npbi_ref: PBI-FIX-LAB\n---\n\n# obj\n",
        );
        write_md(
            &persist,
            "validacion.md",
            "---\nglobal: APTO\nchecks:\n  AC-1: APTO\n  DOC_PLAN: N/A\n---\n\n# ok\n",
        );
        let open = open_acs_for_persist(repo, &canon).expect("open_acs");
        assert!(
            !open.iter().any(|id| id == "DOC_PLAN"),
            "DOC_PLAN N/A no debe figurar abierto: {open:?}"
        );
        assert_parental_close_allowed(
            repo,
            &canon,
            &ParentalCloseEvidence::success_seal(),
        )
        .expect("allow fix S with DOC_PLAN N/A");
    }

    #[test]
    fn ac2_parental_refactor_branch_without_lab_skip() {
        let _guard = LAB_ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        std::env::remove_var(LAB_SKIP_ENV);
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let persist = repo.join(refactor_persist("man-61-lab-parent"));
        fs::create_dir_all(&persist).expect("mkdir");
        write_md(
            &persist,
            "objectives.md",
            "---\ncriteria:\n  - id: AC-1\n    status: OPEN\n---\n\n# obj\n",
        );
        write_md(
            &persist,
            "validacion.md",
            "---\nglobal: NO_APTO\nchecks:\n  - id: AC-1\n    name: AC-1\n    result: OPEN\n---\n\n# v\n",
        );
        let err = assert_rollup_allowed(repo, &refactor_persist("man-61-lab-parent"), Some("MAN-CHILD"))
            .expect_err("rollup denied");
        assert_eq!(err.friction_id, FRICTION_ROLLUP);
    }

    #[test]
    fn ac5_legacy_checks_map_and_sequence() {
        let _guard = LAB_ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let cases = [
            ("feat", parent_ref()),
            ("fix", fix_persist("fix-lab")),
            ("refactor", refactor_persist("ref-lab")),
        ];
        for (label, canon) in cases {
            let persist = repo.join(&canon);
            fs::create_dir_all(&persist).expect("mkdir");
            write_md(
                &persist,
                "objectives.md",
                "---\ncriteria:\n  - id: AC-1\n    status: OPEN\n---\n\n# o\n",
            );
            write_md(
                &persist,
                "validacion.md",
                &format!(
                    "---\nglobal: NO_APTO\nchecks:\n  AC-1: pending\n---\n\n# {label}\n"
                ),
            );
            let open = open_acs_for_persist(repo, &canon).expect("open_acs");
            assert!(open.contains(&"AC-1".to_string()), "{label}");
        }
        // legacy alias docs/refactor/
        let legacy = "docs/refactor/legacy-alias";
        let persist = repo.join(legacy);
        fs::create_dir_all(&persist).expect("mkdir");
        write_md(
            &persist,
            "objectives.md",
            "---\ncriteria:\n  - id: AC-9\n    status: OPEN\n---\n\n# o\n",
        );
        write_md(
            &persist,
            "validacion.md",
            "---\nglobal: NO_APTO\nchecks:\n  - id: AC-9\n    name: AC-9\n    result: NO_APTO\n---\n\n# legacy\n",
        );
        let open = open_acs_for_persist(repo, legacy).expect("legacy");
        assert!(open.contains(&"AC-9".to_string()));
    }
}
