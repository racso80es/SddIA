//! Escritores epoch-aware para slots pareados (AUT-373).

use crate::dto_v2::execution::{
    ExecutionItemV2, ExecutionPayloadV2, ItemStatusV2,
};
use crate::dto_v2::objectives::ObjectivesPayloadV2;
use crate::dto_v2::plan::{validate_plan_payload, PhaseStatusV2, PlanPayloadV2, PlanPhaseV2};
use crate::dto_v2::validacion::ValidacionPayloadV2;
use crate::git_sha40::GitSha40;
use crate::persist_ref::PersistRef;
use crate::ports::ArtifactFsPort;
use crate::slots::PAIRED_SLOTS;
use serde_json::Value;

use super::epoch_io::{
    census, read_payload, write_pair, ExpedienteCensus,
};
use super::objectives_close::close_objectives_criteria_from_validacion;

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

fn is_git_section_title(title: &str) -> bool {
    let t = title.trim().to_ascii_lowercase();
    t == "git" || t.starts_with("git ")
}

fn is_execution_table_header_cell(cell: &str) -> bool {
    matches!(
        cell.trim().to_ascii_lowercase().as_str(),
        "tarea" | "fase" | "task" | "phase"
    )
}

fn looks_like_task_id(id: &str) -> bool {
    let id = id.trim();
    if id.is_empty() || is_execution_table_header_cell(id) {
        return false;
    }
    match id.chars().next() {
        Some(c) if c.is_ascii_alphabetic() => {}
        _ => return false,
    }
    id.chars().skip(1).any(|c| c.is_ascii_digit())
}

fn tables_in_body_slice(slice: &str) -> Vec<Vec<Vec<String>>> {
    let lines: Vec<&str> = slice.lines().collect();
    let mut tables = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if !lines[i].trim().starts_with('|') {
            i += 1;
            continue;
        }
        let mut chunk = String::new();
        while i < lines.len() && lines[i].trim().starts_with('|') {
            chunk.push_str(lines[i]);
            chunk.push('\n');
            i += 1;
        }
        let rows = parse_table_rows(&chunk);
        if !rows.is_empty() {
            tables.push(rows);
        }
    }
    tables
}

fn table_is_operative(rows: &[Vec<String>]) -> bool {
    if rows.is_empty() {
        return false;
    }
    if let Some(first) = rows.first().and_then(|r| r.first()) {
        if is_execution_table_header_cell(first) {
            return true;
        }
    }
    rows.iter().any(|row| {
        row.first()
            .and_then(|c| phase_id_from_cell(c))
            .map(|id| looks_like_task_id(&id))
            .unwrap_or(false)
    })
}

fn operative_table_rows_from_body(body: &str) -> Vec<Vec<String>> {
    let mut in_git = false;
    let mut section = String::new();

    let flush = |section: &str| -> Option<Vec<Vec<String>>> {
        for table in tables_in_body_slice(section) {
            if table_is_operative(&table) {
                return Some(table);
            }
        }
        None
    };

    for line in body.lines() {
        if let Some(title) = line.trim().strip_prefix("## ").map(str::trim) {
            if let Some(found) = flush(&section) {
                return found;
            }
            section.clear();
            in_git = is_git_section_title(title);
        } else if !in_git {
            section.push_str(line);
            section.push('\n');
        }
    }
    flush(&section).unwrap_or_default()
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
    for row in operative_table_rows_from_body(&body) {
        if let Some(task_id) = row.first().and_then(|c| phase_id_from_cell(c)) {
            if is_execution_table_header_cell(&task_id) || !looks_like_task_id(&task_id) {
                continue;
            }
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
            close_objectives_criteria_from_validacion(fs, persist, agent, execution_id)?;
        }
        _ => return Err(format!("slot no soportado: {slot}")),
    }
    Ok(())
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
    use super::super::objectives_close::close_objectives_criteria_from_validacion;
    use crate::dto_v2::objectives::CriterionStatusV2;
    use crate::persist_ref::PersistKind;
    use crate::ports::ArtifactFsError;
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
    fn aut385_git_table_first_does_not_pollute_execution_payload() {
        let md = "---\nfeature_name: ex\n---\n\n## Git\n\n| Path | Estado |\n|------|--------|\n| docs/foo.rs | modified |\n\n## Tareas\n\n| Tarea | Estado |\n|-------|--------|\n| L0 | applied |\n";
        let p = extract_execution_payload_from_md(md, "ex").unwrap();
        assert_eq!(p.items_applied.len(), 1);
        assert_eq!(p.items_applied[0].task_id, "L0");
        assert!(!p.phases_closed.iter().any(|id| id.contains("foo")));
    }

    #[test]
    fn aut385_git_table_after_tasks_does_not_pollute() {
        let md = "---\nfeature_name: ex\n---\n\n| Tarea | Estado |\n|-------|--------|\n| T0 | applied |\n\n## Git\n\n| Path | Estado |\n|------|--------|\n| cap.rs | modified |\n";
        let p = extract_execution_payload_from_md(md, "ex").unwrap();
        assert_eq!(p.items_applied.len(), 1);
        assert_eq!(p.items_applied[0].task_id, "T0");
    }

    #[test]
    fn aut385_oracle_table_is_not_execution_items() {
        let md = "---\nfeature_name: ex\n---\n\n## Oráculos\n\n| Oráculo | Resultado |\n|---------|-----------|\n| sddia-qa | OK |\n\n| Tarea | Estado |\n|-------|--------|\n| L1 | applied |\n";
        let p = extract_execution_payload_from_md(md, "ex").unwrap();
        assert_eq!(p.items_applied.len(), 1);
        assert_eq!(p.items_applied[0].task_id, "L1");
        assert!(!p.phases_closed.contains(&"sddia-qa".to_string()));
    }

    #[test]
    fn aut385_frontmatter_phases_closed_inline_preserved() {
        let md = "---\nfeature_name: ex\nphases_closed: [L0, L1]\n---\n\n## Git\n\n| Path | Estado |\n|------|--------|\n| x.rs | ok |\n";
        let p = extract_execution_payload_from_md(md, "ex").unwrap();
        assert!(p.phases_closed.contains(&"L0".to_string()));
        assert!(p.phases_closed.contains(&"L1".to_string()));
        assert!(p.items_applied.is_empty());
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

    /// Sincroniza `plan.json` desde `plan.md` en el repo host (solo con `AUT385_SYNC_PLAN=1`).
    #[test]
    fn aut385_host_sync_plan_from_md_when_env() {
        if std::env::var("AUT385_SYNC_PLAN").ok().as_deref() != Some("1") {
            return;
        }
        struct HostFs;
        impl ArtifactFsPort for HostFs {
            fn read_text(&self, p: &str) -> Result<String, ArtifactFsError> {
                std::fs::read_to_string(p).map_err(|e| ArtifactFsError::Io(format!("{p}: {e}")))
            }
            fn write_text(&self, p: &str, c: &str) -> Result<(), ArtifactFsError> {
                use sddia_core::atomic_write::write_bytes_atomic;
                use std::path::Path;
                write_bytes_atomic(Path::new(p), c.as_bytes())
                    .map_err(|e| ArtifactFsError::Io(e.to_string()))
            }
            fn exists(&self, p: &str) -> bool {
                std::path::Path::new(p).is_file()
            }
        }
        let mut repo = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        for _ in 0..6 {
            repo = repo
                .parent()
                .expect("repo root")
                .to_path_buf();
        }
        std::env::set_current_dir(&repo).expect("chdir repo root");
        let fs = HostFs;
        let persist = PersistRef::parse_existing("docs/fixes/aut-385").expect("persist");
        let md = fs
            .read_text("docs/fixes/aut-385/plan.md")
            .expect("plan.md");
        materialize_agent_slot_epoch_aware(&fs, &persist, "plan", &md, "tekton", "9443fb5c-ce4e-4d88-9d1f-7f72e8e373da")
            .expect("materialize plan");
    }
}
