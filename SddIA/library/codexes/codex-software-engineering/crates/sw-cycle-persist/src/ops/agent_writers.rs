//! Escritores epoch-aware para slots pareados (AUT-373).

use crate::domain_computer::SeDomainComputer;
use crate::dto_v2::execution::{
    ExecutionItemV2, ExecutionPayloadV2, ItemStatusV2,
};
use crate::dto_v2::objectives::{CriterionStatusV2, ObjectivesPayloadV2};
use crate::dto_v2::plan::{validate_plan_payload, PhaseStatusV2, PlanPayloadV2, PlanPhaseV2};
use crate::dto_v2::validacion::ValidacionPayloadV2;
use crate::fs_dual_store::FsDualArtifactStore;
use crate::git_sha40::GitSha40;
use crate::persist_ref::PersistRef;
use crate::ports::ArtifactFsPort;
use crate::slots::{locator_for, PAIRED_SLOTS};
use sddia_core::ports::cycle_artifact_store::{
    ArtifactProducer, DualArtifactStore, DualPatchStateRequest,
};
use serde_json::Value;

use super::epoch_io::{
    census, read_payload, write_pair, ExpedienteCensus,
};

fn split_frontmatter(md: &str) -> Option<(String, String)> {
    let trimmed = md.trim_start();
    if !trimmed.starts_with("---") {
        return None;
    }
    let rest = trimmed.strip_prefix("---")?;
    let end = rest.find("\n---")?;
    let fm = rest[..end].trim_end().to_string();
    let after_fm = &rest[end + 4..];
    let body = after_fm.strip_prefix('\n').unwrap_or(after_fm).to_string();
    Some((fm, body))
}

fn fm_value(fm: &str, key: &str) -> Option<String> {
    let prefix = format!("{key}:");
    for line in fm.lines() {
        let t = line.trim();
        if t.starts_with(&prefix) {
            let v = t[prefix.len()..].trim();
            let v = v.trim_matches('"').trim_matches('\'');
            if !v.is_empty() {
                return Some(v.to_string());
            }
        }
    }
    None
}

fn parse_phase_status(raw: &str) -> PhaseStatusV2 {
    match raw.trim().to_ascii_lowercase().as_str() {
        "done" | "hecho" => PhaseStatusV2::Done,
        "in_progress" | "in-progress" | "progress" => PhaseStatusV2::InProgress,
        "blocked" => PhaseStatusV2::Blocked,
        _ => PhaseStatusV2::Pending,
    }
}

fn parse_table_rows(body: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut in_table = false;
    for line in body.lines() {
        let t = line.trim();
        if !t.starts_with('|') {
            if in_table {
                break;
            }
            continue;
        }
        if t.contains("---") && t.matches('|').count() >= 2 {
            in_table = true;
            continue;
        }
        if !in_table {
            in_table = true;
        }
        let cells: Vec<String> = t
            .trim_matches('|')
            .split('|')
            .map(|c| c.trim().trim_matches('*').trim().to_string())
            .collect();
        if cells.iter().all(|c| c.is_empty()) {
            continue;
        }
        rows.push(cells);
    }
    rows
}

fn phase_id_from_cell(cell: &str) -> Option<String> {
    let id = cell.trim().trim_matches('*').trim();
    if id.is_empty() {
        return None;
    }
    Some(id.to_string())
}

pub fn extract_plan_payload_from_md(narrative_md: &str, feature_name: &str) -> Result<PlanPayloadV2, String> {
    let name = split_frontmatter(narrative_md)
        .and_then(|(fm, _)| fm_value(&fm, "feature_name"))
        .unwrap_or_else(|| feature_name.to_string());
    if name.trim().is_empty() {
        return Err("feature_name vacío".into());
    }

    let body = split_frontmatter(narrative_md)
        .map(|(_, b)| b)
        .unwrap_or_else(|| narrative_md.to_string());

    let mut phase_ids: Vec<String> = Vec::new();
    if let Some((fm, _)) = split_frontmatter(narrative_md) {
        if let Some(raw) = fm.lines().find(|l| l.trim_start().starts_with("phases:")) {
            let after = raw.split(':').nth(1).unwrap_or("").trim();
            if after.starts_with('[') {
                let inner = after.trim_start_matches('[').trim_end_matches(']');
                for part in inner.split(',') {
                    let id = part.trim().trim_matches('"').trim_matches('\'');
                    if !id.is_empty() {
                        phase_ids.push(id.to_string());
                    }
                }
            }
        }
    }

    let table = parse_table_rows(&body);
    let mut phases: Vec<PlanPhaseV2> = Vec::new();

    if phase_ids.is_empty() {
        for row in &table {
            if let Some(id) = row.first().and_then(|c| phase_id_from_cell(c)) {
                if id.eq_ignore_ascii_case("fase") || id.contains("---") {
                    continue;
                }
                let name_c = row.get(1).cloned().unwrap_or_else(|| id.clone());
                let intent = row.get(2).cloned().unwrap_or_default();
                let delegates = row
                    .get(3)
                    .map(|d| {
                        d.split(',')
                            .map(|x| x.trim().to_string())
                            .filter(|x| !x.is_empty())
                            .collect()
                    })
                    .unwrap_or_default();
                let status = row
                    .get(4)
                    .map(|s| parse_phase_status(s))
                    .unwrap_or(PhaseStatusV2::Pending);
                phases.push(PlanPhaseV2 {
                    id: id.clone(),
                    name: name_c,
                    intent,
                    delegates_to: delegates,
                    status,
                });
            }
        }
    } else {
        for id in phase_ids {
            let mut name_c = id.clone();
            let mut intent = String::new();
            let mut delegates: Vec<String> = vec![];
            let mut status = PhaseStatusV2::Pending;
            for row in &table {
                if row
                    .first()
                    .and_then(|c| phase_id_from_cell(c))
                    .as_deref()
                    == Some(id.as_str())
                {
                    name_c = row.get(1).cloned().unwrap_or(name_c);
                    intent = row.get(2).cloned().unwrap_or(intent);
                    delegates = row
                        .get(3)
                        .map(|d| {
                            d.split(',')
                                .map(|x| x.trim().to_string())
                                .filter(|x| !x.is_empty())
                                .collect()
                        })
                        .unwrap_or_default();
                    status = row
                        .get(4)
                        .map(|s| parse_phase_status(s))
                        .unwrap_or(status);
                }
            }
            phases.push(PlanPhaseV2 {
                id,
                name: name_c,
                intent,
                delegates_to: delegates,
                status,
            });
        }
    }

    if phases.is_empty() {
        return Err("PLAN_PHASES_EMPTY".into());
    }

    let payload = PlanPayloadV2 {
        feature_name: name,
        phases,
    };
    validate_plan_payload(&payload)?;
    Ok(payload)
}

fn parse_item_status(raw: &str) -> ItemStatusV2 {
    match raw.trim().to_ascii_lowercase().as_str() {
        "skipped" => ItemStatusV2::Skipped,
        "blocked" => ItemStatusV2::Blocked,
        _ => ItemStatusV2::Applied,
    }
}

pub fn extract_execution_payload_from_md(
    narrative_md: &str,
    feature_name: &str,
) -> Result<ExecutionPayloadV2, String> {
    let name = split_frontmatter(narrative_md)
        .and_then(|(fm, _)| fm_value(&fm, "feature_name"))
        .unwrap_or_else(|| feature_name.to_string());
    if name.trim().is_empty() {
        return Err("feature_name vacío".into());
    }

    let mut items_applied: Vec<ExecutionItemV2> = Vec::new();
    let mut phases_closed: Vec<String> = Vec::new();

    if let Some((fm, _)) = split_frontmatter(narrative_md) {
        if let Some(raw) = fm_value(&fm, "phases_closed") {
            if raw.starts_with('[') {
                let inner = raw.trim_start_matches('[').trim_end_matches(']');
                for part in inner.split(',') {
                    let id = part.trim().trim_matches('"').trim_matches('\'');
                    if !id.is_empty() {
                        phases_closed.push(id.to_string());
                    }
                }
            }
        }
    }

    let body = split_frontmatter(narrative_md)
        .map(|(_, b)| b)
        .unwrap_or_else(|| narrative_md.to_string());
    for row in parse_table_rows(&body) {
        if let Some(task_id) = row.first().and_then(|c| phase_id_from_cell(c)) {
            let status_cell = row.get(1).map(|s| s.as_str()).unwrap_or("applied");
            let commit = row.get(2).and_then(|s| {
                let t = s.trim();
                if t.len() == 40 && t.chars().all(|c| c.is_ascii_hexdigit()) {
                    GitSha40::parse(t).ok()
                } else {
                    None
                }
            });
            let st = parse_item_status(status_cell);
            if st == ItemStatusV2::Applied {
                phases_closed.push(task_id.clone());
            }
            items_applied.push(ExecutionItemV2 {
                id: format!("item-{}", task_id),
                task_id,
                status: st,
                commit_sha: commit,
            });
        }
    }

    phases_closed.sort();
    phases_closed.dedup();

    Ok(ExecutionPayloadV2 {
        feature_name: name,
        items_applied,
        phases_closed,
    })
}

fn paired_slot_from_name(slot: &str) -> Option<&'static str> {
    PAIRED_SLOTS.iter().copied().find(|s| *s == slot)
}

pub fn materialize_agent_slot_epoch_aware(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
    slot: &str,
    narrative_md: &str,
    agent: &str,
    execution_id: &str,
) -> Result<(), String> {
    let _ = paired_slot_from_name(slot).ok_or_else(|| format!("slot no pareado: {slot}"))?;
    let dir = persist.as_relative_path();
    let rel_md = format!("{dir}/{slot}.md");
    let feature_name = persist
        .as_relative_path()
        .rsplit('/')
        .next()
        .unwrap_or("feature");

    match census(fs, persist)? {
        ExpedienteCensus::New | ExpedienteCensus::V1 => {
            fs.write_text(&rel_md, narrative_md)
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        ExpedienteCensus::V2 => {}
    }

    match slot {
        "plan" => {
            let payload = extract_plan_payload_from_md(narrative_md, feature_name)?;
            let json = serde_json::to_value(&payload).map_err(|e| e.to_string())?;
            write_pair(fs, dir, slot, json, narrative_md, agent, execution_id)?;
        }
        "execution" => {
            let payload = extract_execution_payload_from_md(narrative_md, feature_name)?;
            let json = serde_json::to_value(&payload).map_err(|e| e.to_string())?;
            write_pair(fs, dir, slot, json, narrative_md, agent, execution_id)?;
        }
        "objectives" => {
            let (payload, _): (ObjectivesPayloadV2, Value) =
                read_payload(fs, persist, "objectives")?;
            let json = serde_json::to_value(&payload).map_err(|e| e.to_string())?;
            write_pair(fs, dir, slot, json, narrative_md, agent, execution_id)?;
        }
        "validacion" => {
            if !fs.exists(&format!("{dir}/validacion.json")) {
                return Err("validacion.json ausente en V2".into());
            }
            let (payload, _): (ValidacionPayloadV2, Value) =
                read_payload(fs, persist, "validacion")?;
            let json = serde_json::to_value(&payload).map_err(|e| e.to_string())?;
            write_pair(fs, dir, slot, json, narrative_md, agent, execution_id)?;
        }
        _ => return Err(format!("slot no soportado: {slot}")),
    }
    Ok(())
}

pub fn close_objectives_criteria_from_validacion(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
    agent: &str,
    execution_id: &str,
) -> Result<usize, String> {
    let (mut objectives, _): (ObjectivesPayloadV2, Value) =
        read_payload(fs, persist, "objectives")?;
    let (validacion, _): (ValidacionPayloadV2, Value) =
        read_payload(fs, persist, "validacion")?;

    let mut closed_ids: std::collections::HashSet<String> = std::collections::HashSet::new();
    for ch in &validacion.checks {
        if ch.outcome.is_closed() {
            closed_ids.insert(ch.id.clone());
        }
    }

    let mut closed_count = 0usize;
    for c in &mut objectives.criteria {
        if c.status == CriterionStatusV2::Open && closed_ids.contains(&c.id) {
            c.status = CriterionStatusV2::Closed;
            closed_count += 1;
        }
    }

    if closed_count == 0 {
        return Ok(0);
    }

    let dir = persist.as_relative_path();
    let loc = locator_for(dir, "objectives").map_err(|e| e.to_string())?;
    let computer = SeDomainComputer::for_kind("objectives").map_err(|e| e.to_string())?;
    let store = FsDualArtifactStore::new(fs);
    let payload_json = serde_json::to_value(&objectives).map_err(|e| e.to_string())?;
    store
        .patch_state(
            DualPatchStateRequest {
                locator: loc,
                payload: payload_json,
                producer: ArtifactProducer {
                    agent: agent.to_string(),
                    execution_id: execution_id.to_string(),
                },
            },
            &computer,
        )
        .map_err(|e| e.to_string())?;
    Ok(closed_count)
}

pub fn try_parse_paired_slot_md(target_path: &str) -> Option<(PersistRef, String)> {
    let norm = target_path.trim().trim_start_matches("./").replace('\\', "/");
    let parts: Vec<&str> = norm.split('/').collect();
    if parts.len() < 4 {
        return None;
    }
    let slot_with_ext = parts.last()?;
    let slot = slot_with_ext.strip_suffix(".md")?;
    if !PAIRED_SLOTS.contains(&slot) {
        return None;
    }
    let root = match parts[0] {
        "docs" if parts.len() >= 4 => match parts[1] {
            "features" | "fixes" | "refactor" | "refactors" => parts[1],
            _ => return None,
        },
        _ => return None,
    };
    let slug = parts[2];
    let persist_path = format!("docs/{root}/{slug}");
    let pref = PersistRef::parse_existing(&persist_path).ok()?;
    Some((pref, slot.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::persist_ref::PersistKind;
    use crate::testing::FakeArtifactFs;

    #[test]
    fn extract_plan_from_frontmatter_phase_ids_and_table() {
        let md = "---\nfeature_name: f\nphases: [T0, T1]\n---\n\n| Fase | Nombre | Intent | Delegates | Estado |\n|------|--------|--------|-----------|--------|\n| T0 | init | setup | tekton | done |\n| T1 | run | work | | pending |\n";
        let p = extract_plan_payload_from_md(md, "f").unwrap();
        assert_eq!(p.phases.len(), 2);
        assert_eq!(p.phases[0].status, PhaseStatusV2::Done);
    }

    #[test]
    fn extract_plan_empty_phases_is_err() {
        assert!(extract_plan_payload_from_md("# sin fases\n", "f").is_err());
    }

    #[test]
    fn extract_execution_phases_closed_from_done_rows() {
        let md = "---\nfeature_name: ex\n---\n\n| Tarea | Estado |\n|-------|--------|\n| T0 | applied |\n";
        let p = extract_execution_payload_from_md(md, "ex").unwrap();
        assert!(p.phases_closed.contains(&"T0".to_string()));
    }

    #[test]
    fn materialize_plan_v1_writes_md_only() {
        let fs = FakeArtifactFs::new();
        let persist = PersistRef::canonical(PersistKind::Feature, "v1-plan").unwrap();
        let md = "---\nfeature_name: v1-plan\nphases: [T0]\n---\n\n| T0 | n | i | | done |\n";
        materialize_agent_slot_epoch_aware(&fs, &persist, "plan", md, "t", "e1").unwrap();
        let dir = persist.as_relative_path();
        assert!(fs.exists(&format!("{dir}/plan.md")));
        assert!(!fs.exists(&format!("{dir}/plan.json")));
    }

    #[test]
    fn materialize_plan_v2_writes_pair() {
        let fs = FakeArtifactFs::new();
        let persist = PersistRef::canonical(PersistKind::Feature, "v2-plan").unwrap();
        let dir = persist.as_relative_path();
        let body = "---\n---\n\n# Objetivos\n";
        super::super::epoch_io::wire_objectives_relative(
            &fs,
            &persist,
            super::super::epoch_io::GenesisSchema::V2,
            body,
            "feature",
            "AC-1: uno\n",
            "v2-plan",
            "seed",
            Some("e-gen"),
        )
        .unwrap();
        let md = "---\nfeature_name: v2-plan\nphases: [T0]\n---\n\n| T0 | n | i | | done |\n";
        materialize_agent_slot_epoch_aware(&fs, &persist, "plan", md, "t", "e1").unwrap();
        assert!(fs.exists(&format!("{dir}/plan.json")));
    }

    #[test]
    fn materialize_mixed_is_err() {
        let fs = FakeArtifactFs::new();
        let persist = PersistRef::canonical(PersistKind::Feature, "mix-plan").unwrap();
        let dir = persist.as_relative_path();
        super::super::epoch_io::wire_objectives_relative(
            &fs,
            &persist,
            super::super::epoch_io::GenesisSchema::V2,
            "---\n---\n\n# Objetivos\n",
            "feature",
            "AC-1: uno\n",
            "mix-plan",
            "seed",
            Some("e-m"),
        )
        .unwrap();
        fs.write_text(&format!("{dir}/validacion.md"), "---\nglobal: APTO\n---\n")
            .unwrap();
        assert!(materialize_agent_slot_epoch_aware(
            &fs,
            &persist,
            "plan",
            "---\nfeature_name: mix\nphases: [T0]\n---\n\n| T0 | n | i | | done |\n",
            "t",
            "e1"
        )
        .is_err());
    }

    #[test]
    fn close_criteria_matches_closed_checks_preserves_narrative_hash() {
        let fs = FakeArtifactFs::new();
        let persist = PersistRef::canonical(PersistKind::Feature, "crit-close").unwrap();
        let dir = persist.as_relative_path();
        let narr = "# Narrativa\n";
        write_pair(
            &fs,
            dir,
            "objectives",
            serde_json::json!({
                "feature_name":"crit-close","process":"feature",
                "criteria":[{"id":"AC-1","name":"c","status":"open"}]
            }),
            narr,
            "test",
            "e1",
        )
        .unwrap();
        write_pair(
            &fs,
            dir,
            "validacion",
            serde_json::json!({
                "feature_name":"crit-close","branch":"b","global":"apto",
                "checks":[{"id":"AC-1","name":"c","outcome":{"kind":"apto"},"evidence":[]}],
                "git_changes":[],"pbi_archived":false,"non_blocking_findings":[]
            }),
            narr,
            "test",
            "e1",
        )
        .unwrap();
        let n = close_objectives_criteria_from_validacion(
            &fs,
            &persist,
            "execute-process:ppr-review-verdict",
            "e2",
        )
        .unwrap();
        assert_eq!(n, 1);
        let (obj, _): (ObjectivesPayloadV2, Value) = read_payload(&fs, &persist, "objectives").unwrap();
        assert_eq!(obj.criteria[0].status, CriterionStatusV2::Closed);
    }
}