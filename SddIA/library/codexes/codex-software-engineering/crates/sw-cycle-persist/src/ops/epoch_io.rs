//! Censo, génesis v2 y escritores duelos (AUT-370).

use super::criteria::{extract_criteria, render_objectives_v2_narrative};
use crate::domain_computer::SeDomainComputer;
use crate::dto_v2::check::CheckOutcome;
use crate::dto_v2::execution::ExecutionPayloadV2;
use crate::dto_v2::objectives::ObjectivesPayloadV2;
use crate::dto_v2::validacion::{GlobalVerdictV2, ValidacionPayloadV2};
use crate::epoch::{detect_epoch, ExpedienteEpoch};
use crate::fs_dual_store::FsDualArtifactStore;
use crate::persist_ref::PersistRef;
use crate::ports::ArtifactFsPort;
use crate::slots::{artifact_kind_for_slot, locator_for, PAIRED_SLOTS};
use crate::validacion_manifest::CheckResult;
use sddia_core::ports::cycle_artifact_store::{
    ArtifactIdentity, ArtifactProducer, DualArtifactStore, DualReadRequest, DualWriteRequest,
    ReadMode,
};
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpedienteCensus {
    New,
    V1,
    V2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GenesisSchema {
    V1,
    V2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CyclePersistEnv {
    Absent,
    Truthy,
    Falsy,
}

pub fn classify_cycle_persist_env(raw: Option<&str>) -> CyclePersistEnv {
    match raw.map(str::trim).filter(|s| !s.is_empty()) {
        None => CyclePersistEnv::Absent,
        Some(v) => {
            let k = v.to_ascii_lowercase();
            match k.as_str() {
                "1" | "true" | "yes" | "on" => CyclePersistEnv::Truthy,
                "0" | "false" | "no" | "off" => CyclePersistEnv::Falsy,
                _ => CyclePersistEnv::Absent,
            }
        }
    }
}

pub fn resolve_genesis_schema_from(
    input: Option<&str>,
    env: CyclePersistEnv,
) -> Result<GenesisSchema, String> {
    if let Some(raw) = input.map(str::trim).filter(|s| !s.is_empty()) {
        let k = raw.to_ascii_lowercase();
        return match k.as_str() {
            "v2" => Ok(GenesisSchema::V2),
            "v1" => Ok(GenesisSchema::V1),
            _ => Err("CYCLE_SCHEMA_INVALID".into()),
        };
    }
    if env == CyclePersistEnv::Falsy {
        return Ok(GenesisSchema::V1);
    }
    Ok(GenesisSchema::V2)
}

pub fn census(fs: &dyn ArtifactFsPort, persist: &PersistRef) -> Result<ExpedienteCensus, String> {
    let dir = persist.as_relative_path();
    if !any_paired_artifact(fs, dir) {
        return Ok(ExpedienteCensus::New);
    }
    match detect_epoch(fs, persist).map_err(|e| e.to_string())? {
        ExpedienteEpoch::V2Strict => Ok(ExpedienteCensus::V2),
        ExpedienteEpoch::V1ReadOnly => Ok(ExpedienteCensus::V1),
    }
}

fn any_paired_artifact(fs: &dyn ArtifactFsPort, dir: &str) -> bool {
    PAIRED_SLOTS
        .iter()
        .any(|slot| fs.exists(&format!("{dir}/{slot}.md")) || fs.exists(&format!("{dir}/{slot}.json")))
}

pub fn write_pair(
    fs: &dyn ArtifactFsPort,
    persist_dir: &str,
    slot: &str,
    payload: Value,
    narrative_md: &str,
    agent: &str,
    execution_id: &str,
) -> Result<(), String> {
    let loc = locator_for(persist_dir, slot).map_err(|e| e.to_string())?;
    let computer = SeDomainComputer::for_kind(slot).map_err(|e| e.to_string())?;
    let kind = artifact_kind_for_slot(slot).map_err(|e| e.to_string())?;
    let store = FsDualArtifactStore::new(fs);
    store
        .write(
            DualWriteRequest {
                locator: loc,
                payload,
                narrative_md: narrative_md.to_string(),
                identity: ArtifactIdentity {
                    artifact_id: format!("{persist_dir}/{slot}"),
                    kind,
                },
                producer: ArtifactProducer {
                    agent: agent.to_string(),
                    execution_id: execution_id.to_string(),
                },
            },
            &computer,
        )
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn read_payload<T: DeserializeOwned>(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
    slot: &str,
) -> Result<(T, Value), String> {
    let dir = persist.as_relative_path();
    let loc = locator_for(dir, slot).map_err(|e| e.to_string())?;
    let store = FsDualArtifactStore::new(fs);
    let computer = SeDomainComputer::for_kind(slot).map_err(|e| e.to_string())?;
    let read = store
        .read(
            DualReadRequest {
                locator: loc,
                mode: ReadMode::Full,
            },
            &computer,
        )
        .map_err(|e| e.to_string())?;
    let env = read.envelope.ok_or("envelope ausente")?;
    let t: T = serde_json::from_value(env.payload).map_err(|e| e.to_string())?;
    Ok((t, env.derived))
}

pub fn slot_json_exists(fs: &dyn ArtifactFsPort, persist: &PersistRef, slot: &str) -> bool {
    let dir = persist.as_relative_path();
    fs.exists(&format!("{dir}/{slot}.json"))
}

#[derive(Debug, Clone)]
pub struct ObjectivesMaterializeReport {
    pub objectives_rel: String,
    pub v2_created: bool,
    pub v2_reentry: bool,
    pub v1_created: bool,
    pub criteria_count: usize,
}

/// Génesis / reentrada v2 sobre `PersistRef` (rama relativa de workspace_init).
pub fn materialize_objectives_epoch_aware(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
    genesis: GenesisSchema,
    objectives_body: &str,
    process_label: &str,
    refined_body: &str,
    task_name: &str,
    seed_name: &str,
    execution_id: Option<&str>,
) -> Result<ObjectivesMaterializeReport, String> {
    let objectives_md_rel = format!("{}/objectives.md", persist.canonical_relative_path());
    match census(fs, persist)? {
        ExpedienteCensus::V2 => {
            let rel = format!("{}/objectives.md", persist.as_relative_path());
            let payload: ObjectivesPayloadV2 = read_payload(fs, persist, "objectives")?.0;
            return Ok(ObjectivesMaterializeReport {
                objectives_rel: rel,
                v2_created: false,
                v2_reentry: true,
                v1_created: false,
                criteria_count: payload.criteria.len(),
            });
        }
        ExpedienteCensus::New if genesis == GenesisSchema::V2 => {
            let eid = execution_id.ok_or("V2_PRODUCER_EXECUTION_ID_MISSING")?;
            let criteria = extract_criteria(process_label, refined_body, seed_name)?;
            let count = criteria.len();
            let payload = ObjectivesPayloadV2 {
                feature_name: task_name.to_string(),
                process: process_label.to_string(),
                criteria,
            };
            let narrative =
                render_objectives_v2_narrative(objectives_body, &payload.criteria);
            let payload_json = serde_json::to_value(&payload).map_err(|e| e.to_string())?;
            write_pair(
                fs,
                &persist.canonical_relative_path(),
                "objectives",
                payload_json,
                &narrative,
                "execute-process:workspace-init",
                eid,
            )?;
            return Ok(ObjectivesMaterializeReport {
                objectives_rel: objectives_md_rel,
                v2_created: true,
                v2_reentry: false,
                v1_created: false,
                criteria_count: count,
            });
        }
        ExpedienteCensus::New | ExpedienteCensus::V1 => {
            let rel_read = format!("{}/objectives.md", persist.as_relative_path());
            let (objectives_rel, v1_created) = if fs.exists(&rel_read) {
                (rel_read, false)
            } else if fs.exists(&objectives_md_rel) {
                (objectives_md_rel, false)
            } else {
                fs.write_text(&rel_read, objectives_body)
                    .map_err(|e| e.to_string())?;
                (rel_read, true)
            };
            return Ok(ObjectivesMaterializeReport {
                objectives_rel,
                v2_created: false,
                v2_reentry: false,
                v1_created,
                criteria_count: 0,
            });
        }
    }
}

pub struct VerdictProjectionInput<'a> {
    pub feature_name: &'a str,
    pub branch: &'a str,
    pub global: &'a str,
    pub checks: &'a BTreeMap<String, String>,
    pub git_changes: Option<&'a [String]>,
    pub non_blocking_findings: &'a [String],
}

pub fn validacion_payload_from_verdict(
    input: &VerdictProjectionInput<'_>,
    prev: Option<&ValidacionPayloadV2>,
) -> Result<ValidacionPayloadV2, String> {
    let global = map_global_verdict(input.global)?;
    let checks = map_checks(input.checks);
    let git_changes = sanitize_git_changes(input.git_changes.unwrap_or(&[]))?;
    let pbi_archived = prev.map(|p| p.pbi_archived).unwrap_or(false);
    Ok(ValidacionPayloadV2 {
        feature_name: input.feature_name.to_string(),
        branch: input.branch.to_string(),
        global,
        checks,
        git_changes,
        pbi_archived,
        validated_base_sha: None,
        validated_head_sha: None,
        validated_tree_sha: None,
        diff_digest: None,
        non_blocking_findings: input.non_blocking_findings.to_vec(),
    })
}

pub fn write_validacion_v2(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
    input: &VerdictProjectionInput<'_>,
    narrative_md: &str,
    execution_id: &str,
) -> Result<ValidacionPayloadV2, String> {
    let prev = if slot_json_exists(fs, persist, "validacion") {
        Some(read_payload::<ValidacionPayloadV2>(fs, persist, "validacion")?.0)
    } else {
        None
    };
    let payload = validacion_payload_from_verdict(input, prev.as_ref())?;
    let payload_json = serde_json::to_value(&payload).map_err(|e| e.to_string())?;
    write_pair(
        fs,
        persist.as_relative_path(),
        "validacion",
        payload_json,
        narrative_md,
        "execute-process:ppr-review-verdict",
        execution_id,
    )?;
    super::objectives_close::close_objectives_criteria_from_validacion(
        fs,
        persist,
        "execute-process:ppr-review-verdict",
        execution_id,
    )?;
    Ok(payload)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecutionEpochCheck {
    LegacyV1,
    V2Ready,
    V2IncompleteOrError,
}

pub fn execution_oracles_state(fs: &dyn ArtifactFsPort, persist: &PersistRef) -> ExecutionEpochCheck {
    match census(fs, persist) {
        Ok(ExpedienteCensus::V2) => match read_payload::<ExecutionPayloadV2>(fs, persist, "execution") {
            Ok((_, derived)) => {
                let blocked = derived
                    .get("blocked_ids")
                    .and_then(|v| v.as_array())
                    .map(|a| !a.is_empty())
                    .unwrap_or(true);
                if blocked {
                    ExecutionEpochCheck::V2IncompleteOrError
                } else {
                    ExecutionEpochCheck::V2Ready
                }
            }
            Err(_) => ExecutionEpochCheck::V2IncompleteOrError,
        },
        Ok(ExpedienteCensus::New | ExpedienteCensus::V1) => ExecutionEpochCheck::LegacyV1,
        Err(_) => ExecutionEpochCheck::V2IncompleteOrError,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveGateV2 {
    LegacyV1,
    Skip(&'static str),
    Proceed,
}

pub fn archive_validacion_gate_v2(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
) -> Result<ArchiveGateV2, String> {
    match census(fs, persist)? {
        ExpedienteCensus::V2 => {
            if !slot_json_exists(fs, persist, "validacion") {
                return Ok(ArchiveGateV2::Skip("validacion.json ausente"));
            }
            let (payload, _) = read_payload::<ValidacionPayloadV2>(fs, persist, "validacion")?;
            if payload.global != GlobalVerdictV2::Apto {
                return Ok(ArchiveGateV2::Skip("global=NO_APTO"));
            }
            if !payload.pbi_archived {
                return Ok(ArchiveGateV2::Skip("pbi_archived != true"));
            }
            Ok(ArchiveGateV2::Proceed)
        }
        ExpedienteCensus::New | ExpedienteCensus::V1 => Ok(ArchiveGateV2::LegacyV1),
    }
}

fn map_global_verdict(raw: &str) -> Result<GlobalVerdictV2, String> {
    match raw.trim().to_ascii_uppercase().as_str() {
        "APTO" => Ok(GlobalVerdictV2::Apto),
        "NO_APTO" | "NO-APTO" | "FAIL" | "FAILED" => Ok(GlobalVerdictV2::NoApto),
        other if other.is_empty() => Err("global vacío".into()),
        _ => Err(format!("global desconocido: {raw}")),
    }
}

fn map_checks(checks: &BTreeMap<String, String>) -> Vec<crate::dto_v2::check::CheckV2> {
    checks
        .iter()
        .map(|(k, v)| crate::dto_v2::check::CheckV2 {
            id: k.clone(),
            name: k.clone(),
            outcome: outcome_from_check_value(v),
            evidence: vec![],
        })
        .collect()
}

fn outcome_from_check_value(val: &str) -> CheckOutcome {
    match CheckResult::parse(val) {
        CheckResult::Apto | CheckResult::Pass => CheckOutcome::Apto,
        CheckResult::NoApto | CheckResult::Fail => CheckOutcome::NoApto {
            reason: val.to_string(),
        },
        CheckResult::NotApplicable => CheckOutcome::NotApplicable,
        CheckResult::Open => CheckOutcome::Open,
        CheckResult::Other(s) => {
            let u = s.to_ascii_uppercase();
            if u == "PENDING_CI" || u == "PENDING-CI" {
                CheckOutcome::PendingCi { run_id: None }
            } else {
                CheckOutcome::Open
            }
        }
    }
}

pub fn objectives_v2_phase_map(
    rep: &ObjectivesMaterializeReport,
) -> Option<serde_json::Map<String, Value>> {
    if !(rep.v2_created || rep.v2_reentry) {
        return None;
    }
    let mut m = serde_json::Map::new();
    m.insert("objectives_epoch".into(), Value::String("v2".into()));
    m.insert(
        "objectives_genesis".into(),
        Value::String(if rep.v2_created {
            "created".into()
        } else {
            "reentry_noop".into()
        }),
    );
    m.insert(
        "criteria_count".into(),
        Value::Number((rep.criteria_count as u64).into()),
    );
    if rep.v2_reentry {
        m.insert(
            "objectives_execution_id_channel".into(),
            Value::String("phase_report".into()),
        );
    }
    Some(m)
}

pub fn maybe_v1_upsert_objectives_execution(
    fs: &dyn ArtifactFsPort,
    report: &ObjectivesMaterializeReport,
    execution_id: Option<&str>,
) -> Result<(), String> {
    if report.v2_created || report.v2_reentry || report.v1_created {
        return Ok(());
    }
    let Some(eid) = execution_id else {
        return Ok(());
    };
    let text = fs
        .read_text(&report.objectives_rel)
        .map_err(|e| e.to_string())?;
    if let Some(updated) = upsert_execution_id_in_markdown(&text, eid) {
        fs.write_text(&report.objectives_rel, &updated)
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn upsert_execution_id_in_markdown(text: &str, eid: &str) -> Option<String> {
    let trimmed = text.trim_start();
    if !trimmed.starts_with("---") {
        return None;
    }
    let rest = trimmed.strip_prefix("---")?;
    let end = rest.find("\n---")?;
    let fm = rest[..end].trim_end();
    let after_fm = &rest[end + 4..];
    let body = after_fm.strip_prefix('\n').unwrap_or(after_fm);
    let mut lines: Vec<String> = fm
        .lines()
        .filter(|l| !l.trim_start().starts_with("execution_id:"))
        .map(|l| l.to_string())
        .collect();
    lines.push(format!("execution_id: \"{eid}\""));
    Some(format!("---\n{}\n---\n{}", lines.join("\n"), body))
}

pub fn lifecycle_forge_artifacts_ready_v2(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
    implementation_md_exists: bool,
) -> bool {
    if !implementation_md_exists {
        return false;
    }
    matches!(
        execution_oracles_state(fs, persist),
        ExecutionEpochCheck::V2Ready
    )
}

pub fn lifecycle_execution_oracles_incomplete_v2(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
) -> bool {
    matches!(
        execution_oracles_state(fs, persist),
        ExecutionEpochCheck::V2IncompleteOrError
    )
}

pub fn lifecycle_validacion_blocks_delivery_v2(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
    global_upper: Option<String>,
) -> bool {
    if !slot_json_exists(fs, persist, "validacion") {
        return false;
    }
    match global_upper {
        Some(g) => g.trim().to_uppercase() != "APTO",
        None => true,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeatureArchivePrecheck {
    Legacy,
    Skip(&'static str),
    Proceed,
}

/// Precheck archivo PBI: censo → global APTO → (después) `done_gate` → `pbi_archived`.
#[derive(Debug, Clone)]
pub enum ArchivePreDoneGate {
    Skip(&'static str),
    LegacyV1,
    V2Apto { pbi_archived: bool },
}

pub fn archive_pre_done_gate(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
) -> Result<ArchivePreDoneGate, String> {
    use super::read_validacion::read_validacion;
    match census(fs, persist)? {
        ExpedienteCensus::V2 => {
            if !slot_json_exists(fs, persist, "validacion") {
                return Ok(ArchivePreDoneGate::Skip("validacion.json ausente"));
            }
            let (payload, _) = read_payload::<ValidacionPayloadV2>(fs, persist, "validacion")?;
            if payload.global != GlobalVerdictV2::Apto {
                return Ok(ArchivePreDoneGate::Skip("global=NO_APTO"));
            }
            Ok(ArchivePreDoneGate::V2Apto {
                pbi_archived: payload.pbi_archived,
            })
        }
        ExpedienteCensus::New | ExpedienteCensus::V1 => {
            let val_md = format!("{}/validacion.md", persist.as_relative_path());
            if !fs.exists(&val_md) {
                return Ok(ArchivePreDoneGate::Skip("validacion.md ausente"));
            }
            let manifest = read_validacion(fs, persist)?;
            let global_v = manifest
                .global
                .as_deref()
                .unwrap_or("")
                .trim()
                .to_uppercase();
            if global_v != "APTO" {
                return Ok(ArchivePreDoneGate::Skip("global=NO_APTO"));
            }
            Ok(ArchivePreDoneGate::LegacyV1)
        }
    }
}

pub fn feature_pbi_archive_skip_phase(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
) -> Result<Option<Value>, String> {
    match feature_pbi_archive_precheck(fs, persist)? {
        FeatureArchivePrecheck::Skip(reason) => Ok(Some(Value::Object(serde_json::Map::from_iter([
            ("status".into(), Value::String("executed".into())),
            ("handler".into(), Value::String("feature-pbi-archive".into())),
            ("skipped".into(), Value::Bool(true)),
            ("reason".into(), Value::String(reason.to_string())),
        ])))),
        FeatureArchivePrecheck::Proceed => Ok(None),
        FeatureArchivePrecheck::Legacy => Ok(Some(Value::Null)),
    }
}

pub fn feature_pbi_archive_precheck(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
) -> Result<FeatureArchivePrecheck, String> {
    match census(fs, persist)? {
        ExpedienteCensus::V2 => match archive_validacion_gate_v2(fs, persist)? {
            ArchiveGateV2::Skip(r) => Ok(FeatureArchivePrecheck::Skip(r)),
            ArchiveGateV2::Proceed => Ok(FeatureArchivePrecheck::Proceed),
            ArchiveGateV2::LegacyV1 => Ok(FeatureArchivePrecheck::Legacy),
        },
        _ => Ok(FeatureArchivePrecheck::Legacy),
    }
}

pub fn validacion_dual_rel_paths(pref: &PersistRef) -> (String, String) {
    let dir = pref.as_relative_path();
    (
        format!("{dir}/validacion.md"),
        format!("{dir}/validacion.json"),
    )
}

pub fn ppr_v2_imprenta_state(
    val_md: &str,
    val_json: &str,
    schema: &str,
    version: &str,
    global: &str,
    verdict: &str,
) -> Value {
    Value::Object(serde_json::Map::from_iter([
        ("status".into(), Value::String("executed".into())),
        ("handler".into(), Value::String("ppr-validacion-imprenta".into())),
        ("target".into(), Value::String(val_md.to_string())),
        ("target_json".into(), Value::String(val_json.to_string())),
        ("epoch".into(), Value::String("v2".into())),
        ("writer".into(), Value::String("fs-dual-artifact-store".into())),
        ("schema".into(), Value::String(schema.to_string())),
        ("version".into(), Value::String(version.to_string())),
        ("global".into(), Value::String(global.to_string())),
        ("verdict".into(), Value::String(verdict.to_string())),
    ]))
}

pub fn ppr_v2_phase_result(
    persist_ref: &str,
    val_md: &str,
    val_json: &str,
    global: &str,
    verdict: &str,
) -> Value {
    Value::Object(serde_json::Map::from_iter([
        ("status".into(), Value::String("executed".into())),
        ("handler".into(), Value::String("ppr-validacion-imprenta".into())),
        ("persist_ref".into(), Value::String(persist_ref.to_string())),
        ("validacion_path".into(), Value::String(val_md.to_string())),
        ("validacion_json_path".into(), Value::String(val_json.to_string())),
        ("global".into(), Value::String(global.to_string())),
        ("verdict".into(), Value::String(verdict.to_string())),
    ]))
}

pub fn wire_objectives_relative(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
    genesis: GenesisSchema,
    objectives_body: &str,
    process_label: &str,
    refined_body: &str,
    task_name: &str,
    summary: &str,
    execution_id: Option<&str>,
) -> Result<(String, Option<serde_json::Map<String, Value>>), String> {
    let rep = materialize_objectives_epoch_aware(
        fs, persist, genesis, objectives_body, process_label, refined_body, task_name, summary,
        execution_id,
    )?;
    let keys = objectives_v2_phase_map(&rep);
    maybe_v1_upsert_objectives_execution(fs, &rep, execution_id)?;
    Ok((rep.objectives_rel, keys))
}

/// Puente `workspace_init`: `PersistRef` relativo sobre `fs_root` (binding o repo).
pub fn workspace_wire_objectives_relative(
    fs: &dyn ArtifactFsPort,
    persist_ref: &str,
    genesis: GenesisSchema,
    objectives_body: &str,
    process_label: &str,
    refined_body: &str,
    task_name: &str,
    summary: &str,
    execution_id: Option<&str>,
) -> Result<(String, Option<serde_json::Map<String, Value>>), String> {
    let pref = PersistRef::parse_existing(persist_ref).map_err(|e| e.to_string())?;
    wire_objectives_relative(
        fs,
        &pref,
        genesis,
        objectives_body,
        process_label,
        refined_body,
        task_name,
        summary,
        execution_id,
    )
}

pub fn workspace_apply_v2_keys(mut out: Value, keys: Option<serde_json::Map<String, Value>>) -> Value {
    if let (Some(obj), Some(m)) = (out.as_object_mut(), keys) {
        obj.extend(m);
    }
    out
}

fn runtime_str(v: &Value, key: &str) -> Option<String> {
    v.get(key)
        .and_then(|x| x.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

pub fn ppr_v2_apply_after_verdict(
    fs: &dyn ArtifactFsPort,
    pref: &PersistRef,
    persist_ref: &str,
    narrative: &str,
    global: &str,
    verdict: &str,
    schema: &str,
    version: &str,
    checks: &BTreeMap<String, String>,
    git_changes: Option<&[String]>,
    non_blocking_findings: &[String],
    branch_opt: Option<String>,
    inputs: &Value,
    state: &mut Value,
) -> Result<Option<Value>, String> {
    match census(fs, pref)? {
        ExpedienteCensus::V1 | ExpedienteCensus::New => return Ok(None),
        ExpedienteCensus::V2 => {}
    }
    let branch = branch_opt
        .or_else(|| runtime_str(inputs, "branch_name"))
        .or_else(|| runtime_str(state, "branch_name"))
        .ok_or_else(|| "branch ausente".to_string())?;
    let execution_id = runtime_str(inputs, "execution_id")
        .or_else(|| runtime_str(state, "execution_id"))
        .ok_or_else(|| "V2_PRODUCER_EXECUTION_ID_MISSING".to_string())?;
    let feature_name = pref.as_relative_path().rsplit('/').next().unwrap_or("feature");
    ppr_v2_apply_state(
        fs,
        pref,
        persist_ref,
        narrative,
        &branch,
        feature_name,
        global,
        checks,
        git_changes,
        non_blocking_findings,
        &execution_id,
        schema,
        version,
        verdict,
        state,
    )
}

pub fn ppr_v2_apply_state(
    fs: &dyn ArtifactFsPort,
    pref: &PersistRef,
    persist_ref: &str,
    narrative: &str,
    branch: &str,
    feature_name: &str,
    global: &str,
    checks: &BTreeMap<String, String>,
    git_changes: Option<&[String]>,
    non_blocking_findings: &[String],
    execution_id: &str,
    schema: &str,
    version: &str,
    verdict: &str,
    state: &mut Value,
) -> Result<Option<Value>, String> {
    let Some((imprenta, phase, block)) = materialize_validacion_if_v2(
        fs, pref, persist_ref, narrative, branch, feature_name, global, checks, git_changes,
        non_blocking_findings, execution_id, schema, version, verdict,
    )?
    else {
        return Ok(None);
    };
    if let Some(obj) = state.as_object_mut() {
        obj.insert("validacion_imprenta".into(), imprenta);
        if block {
            obj.insert("argos_verdict".into(), Value::String("block".into()));
        }
    }
    Ok(Some(phase))
}

pub fn materialize_validacion_if_v2(
    fs: &dyn ArtifactFsPort,
    pref: &PersistRef,
    persist_ref: &str,
    narrative: &str,
    branch: &str,
    feature_name: &str,
    global: &str,
    checks: &BTreeMap<String, String>,
    git_changes: Option<&[String]>,
    non_blocking_findings: &[String],
    execution_id: &str,
    schema: &str,
    version: &str,
    verdict: &str,
) -> Result<Option<(Value, Value, bool)>, String> {
    match census(fs, pref)? {
        ExpedienteCensus::V1 | ExpedienteCensus::New => return Ok(None),
        ExpedienteCensus::V2 => {}
    }
    Ok(Some(ppr_v2_run(
        fs, pref, persist_ref, narrative, branch, feature_name, global, checks, git_changes,
        non_blocking_findings, execution_id, schema, version, verdict,
    )?))
}

pub fn lifecycle_v2_bool_from_persist_ref(
    fs: &dyn ArtifactFsPort,
    persist_ref: &str,
    op: LifecycleV2Op,
) -> Option<bool> {
    let pref = PersistRef::parse_existing(persist_ref).ok()?;
    lifecycle_if_v2(fs, &pref, op)
}

pub fn lifecycle_if_v2(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
    op: LifecycleV2Op,
) -> Option<bool> {
    match census(fs, persist) {
        Ok(ExpedienteCensus::V2) => Some(lifecycle_v2(fs, persist, op)),
        Ok(ExpedienteCensus::New | ExpedienteCensus::V1) => None,
        Err(_) => Some(match op {
            LifecycleV2Op::ForgeReady(_) => false,
            LifecycleV2Op::OraclesIncomplete => true,
            LifecycleV2Op::ValidacionBlocks(_) => true,
        }),
    }
}

pub fn ppr_v2_run(
    fs: &dyn ArtifactFsPort,
    pref: &PersistRef,
    persist_ref: &str,
    narrative: &str,
    branch: &str,
    feature_name: &str,
    global: &str,
    checks: &BTreeMap<String, String>,
    git_changes: Option<&[String]>,
    non_blocking_findings: &[String],
    execution_id: &str,
    schema: &str,
    version: &str,
    verdict: &str,
) -> Result<(Value, Value, bool), String> {
    let proj = VerdictProjectionInput {
        feature_name,
        branch,
        global,
        checks,
        git_changes,
        non_blocking_findings,
    };
    write_validacion_v2(fs, pref, &proj, narrative, execution_id)?;
    let (val_md, val_json) = validacion_dual_rel_paths(pref);
    let block = !verdict.eq_ignore_ascii_case("aprobado") && !global.eq_ignore_ascii_case("APTO");
  let imprenta = ppr_v2_imprenta_state(&val_md, &val_json, schema, version, global, verdict);
    let phase = ppr_v2_phase_result(persist_ref, &val_md, &val_json, global, verdict);
    Ok((imprenta, phase, block))
}

pub fn lifecycle_v2(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
    op: LifecycleV2Op,
) -> bool {
    match op {
        LifecycleV2Op::ForgeReady(implementation_md_exists) => {
            lifecycle_forge_artifacts_ready_v2(fs, persist, implementation_md_exists)
        }
        LifecycleV2Op::OraclesIncomplete => lifecycle_execution_oracles_incomplete_v2(fs, persist),
        LifecycleV2Op::ValidacionBlocks(global_upper) => {
            lifecycle_validacion_blocks_delivery_v2(fs, persist, global_upper)
        }
    }
}

#[derive(Debug, Clone)]
pub enum LifecycleV2Op {
    ForgeReady(bool),
    OraclesIncomplete,
    ValidacionBlocks(Option<String>),
}

fn sanitize_git_changes(paths: &[String]) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for p in paths {
        let t = p.trim();
        if t.is_empty() {
            continue;
        }
        if t.starts_with('/') || t.starts_with('\\') || t.contains(":\\") {
            return Err("git_changes: ruta absoluta prohibida".into());
        }
        if t.len() >= 3 {
            let b: Vec<char> = t.chars().take(3).collect();
            if b[0].is_ascii_alphabetic() && b[1] == ':' && (b[2] == '/' || b[2] == '\\') {
                return Err("git_changes: ruta absoluta prohibida".into());
            }
        }
        if t.split('/').any(|seg| seg == "..") || t.split('\\').any(|seg| seg == "..") {
            return Err("git_changes: segmento .. prohibido".into());
        }
        out.push(t.to_string());
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dto_v2::check::CheckOutcome;
    use crate::persist_ref::PersistKind;
    use crate::testing::FakeArtifactFs;

    #[test]
    fn optin_precedence_input_over_env() {
        assert_eq!(
            resolve_genesis_schema_from(Some("v1"), CyclePersistEnv::Truthy).unwrap(),
            GenesisSchema::V1
        );
        assert_eq!(
            resolve_genesis_schema_from(Some("v2"), CyclePersistEnv::Falsy).unwrap(),
            GenesisSchema::V2
        );
        assert_eq!(
            resolve_genesis_schema_from(None, CyclePersistEnv::Truthy).unwrap(),
            GenesisSchema::V2
        );
        assert_eq!(
            resolve_genesis_schema_from(None, CyclePersistEnv::Falsy).unwrap(),
            GenesisSchema::V1
        );
        assert!(resolve_genesis_schema_from(Some("x"), CyclePersistEnv::Falsy).is_err());
    }

    #[test]
    fn default_absent_env_is_v2() {
        assert_eq!(
            resolve_genesis_schema_from(None, CyclePersistEnv::Absent).unwrap(),
            GenesisSchema::V2
        );
    }

    #[test]
    fn explicit_env_falsy_is_v1() {
        assert_eq!(
            resolve_genesis_schema_from(None, CyclePersistEnv::Falsy).unwrap(),
            GenesisSchema::V1
        );
    }

    #[test]
    fn input_v1_wins_over_default_v2() {
        assert_eq!(
            resolve_genesis_schema_from(Some("v1"), CyclePersistEnv::Absent).unwrap(),
            GenesisSchema::V1
        );
    }

    #[test]
    fn census_new_empty_dir() {
        let fs = FakeArtifactFs::new();
        let persist = PersistRef::canonical(PersistKind::Feature, "aut370-new").unwrap();
        assert_eq!(census(&fs, &persist).unwrap(), ExpedienteCensus::New);
    }

    #[test]
    fn mixed_census_err_not_v1_or_v2() {
        let fs = FakeArtifactFs::new();
        let persist = PersistRef::canonical(PersistKind::Feature, "aut370-mixed").unwrap();
        let dir = persist.as_relative_path();
        let body = "---\n---\n\n# Objetivos\n";
        wire_objectives_relative(
            &fs,
            &persist,
            GenesisSchema::V2,
            body,
            "feature",
            "AC-1: uno\n",
            "aut370-mixed",
            "seed",
            Some("e-mix-lib"),
        )
        .unwrap();
        fs.write_text(&format!("{dir}/validacion.md"), "---\nglobal: APTO\n---\n")
            .unwrap();
        assert!(census(&fs, &persist).is_err());
        assert!(matches!(
            lifecycle_if_v2(&fs, &persist, LifecycleV2Op::ForgeReady(true)),
            Some(false)
        ));
    }

    #[test]
    fn aut382_skipped_maps_to_not_applicable_closed() {
        let mut checks = BTreeMap::new();
        checks.insert("RUNTIME_BINARY_PARITY".into(), "SKIPPED".into());
        checks.insert("DIA_SENSOR".into(), "SKIPPED_ABSENT".into());
        let input = VerdictProjectionInput {
            feature_name: "aut-382",
            branch: "fix/aut-382",
            global: "APTO",
            checks: &checks,
            git_changes: None,
            non_blocking_findings: &[],
        };
        let p = validacion_payload_from_verdict(&input, None).unwrap();
        for c in &p.checks {
            assert!(
                matches!(c.outcome, CheckOutcome::NotApplicable),
                "check {} outcome {:?}",
                c.id,
                c.outcome
            );
            assert!(c.outcome.is_closed());
        }
    }

    #[test]
    fn aut382_fail_no_apto_and_pending_ci_remain_open_outcomes() {
        let mut checks = BTreeMap::new();
        checks.insert("A".into(), "FAIL".into());
        checks.insert("B".into(), "NO_APTO".into());
        checks.insert("C".into(), "PENDING_CI".into());
        checks.insert("D".into(), "WEIRD".into());
        let input = VerdictProjectionInput {
            feature_name: "f",
            branch: "b",
            global: "APTO",
            checks: &checks,
            git_changes: None,
            non_blocking_findings: &[],
        };
        let p = validacion_payload_from_verdict(&input, None).unwrap();
        let outcome = |id: &str| {
            p.checks
                .iter()
                .find(|c| c.id == id)
                .map(|c| c.outcome.clone())
                .unwrap()
        };
        assert!(matches!(outcome("A"), CheckOutcome::NoApto { .. }));
        assert!(!outcome("A").is_closed());
        assert!(matches!(outcome("B"), CheckOutcome::NoApto { .. }));
        assert!(matches!(outcome("C"), CheckOutcome::PendingCi { .. }));
        assert!(!outcome("C").is_closed());
        assert!(matches!(outcome("D"), CheckOutcome::Open));
        assert!(!outcome("D").is_closed());
    }

    #[test]
    fn verdict_mapping_table_and_git_reject() {
        let mut checks = BTreeMap::new();
        checks.insert("A".into(), "APTO".into());
        checks.insert("B".into(), "NO_APTO".into());
        let input = VerdictProjectionInput {
            feature_name: "f",
            branch: "b",
            global: "APTO",
            checks: &checks,
            git_changes: Some(&["rel/path".into()]),
            non_blocking_findings: &[],
        };
        let p = validacion_payload_from_verdict(&input, None).unwrap();
        assert_eq!(p.checks.len(), 2);
        let prev = ValidacionPayloadV2 {
            feature_name: "f".into(),
            branch: "b".into(),
            global: GlobalVerdictV2::Apto,
            checks: vec![],
            git_changes: vec![],
            pbi_archived: true,
            validated_base_sha: None,
            validated_head_sha: None,
            validated_tree_sha: None,
            diff_digest: None,
            non_blocking_findings: vec![],
        };
        let p2 = validacion_payload_from_verdict(&input, Some(&prev)).unwrap();
        assert!(p2.pbi_archived);
        let bad = VerdictProjectionInput {
            git_changes: Some(&["/abs".into()]),
            ..input
        };
        assert!(validacion_payload_from_verdict(&bad, None).is_err());
    }
}