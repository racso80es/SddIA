//! Operación `persist`.

use crate::clock::parse;
use crate::error::{map_store_error, AuditKitError};
use crate::ops::PersistRequest;
use crate::store::{LocalAuditDualStore, AUDITS_ROOT};
use sddia_audit_contracts::{
    assert_derived_matches, validate_audit_report_payload, AuditReportComputer,
    AuditReportPayload, AUDIT_REPORT_KIND_ID, AUDIT_REPORT_KIND_PAIRED,
};
use sddia_core::ports::cycle_artifact_store::{
    ArtifactIdentity, ArtifactProducer, DualArtifactStore, DualReadRequest, DualWriteRequest,
    ReadMode,
};
use sddia_core::primitives::{ArtifactKind, RelRepoPath};
use serde_json::{json, Value};
use std::path::PathBuf;

pub fn run_persist(req: PersistRequest, store_base: PathBuf) -> Result<Value, AuditKitError> {
    validate_execution_id(&req.execution_id)?;
    if req.narrative_md.trim().is_empty() {
        return Err(AuditKitError::RequestInvalid("narrative_md vacío".into()));
    }
    if req.producer.execution_id != req.execution_id {
        return Err(AuditKitError::RequestInvalid(
            "producer.execution_id incoherente".into(),
        ));
    }
    if req.producer.agent.is_empty() || req.producer.agent.len() > 64 {
        return Err(AuditKitError::RequestInvalid("producer.agent".into()));
    }
    let as_of = parse(&req.as_of)?;
    let ym = as_of.year_month();
    let parsed: AuditReportPayload = serde_json::from_value(req.payload.clone())
        .map_err(|e| AuditKitError::PayloadInvalid(e.to_string()))?;
    validate_audit_report_payload(&parsed)
        .map_err(|e| AuditKitError::PayloadInvalid(e.to_string()))?;
    if let Some(ref d) = req.derived {
        assert_derived_matches(&parsed, d).map_err(|e| map_store_error(e))?;
    }
    let normalized = serde_json::to_value(&parsed)
        .map_err(|e| AuditKitError::PayloadInvalid(e.to_string()))?;
    let directory = RelRepoPath::parse(&format!("{AUDITS_ROOT}/{ym}/{}", req.execution_id))
        .map_err(|e| AuditKitError::PathRejected(e.to_string()))?;
    let kind = ArtifactKind::parse(AUDIT_REPORT_KIND_ID, AUDIT_REPORT_KIND_PAIRED)
        .map_err(|e| AuditKitError::PathRejected(e.to_string()))?;
    let locator = sddia_core::ports::cycle_artifact_store::DualLocator {
        directory,
        kind,
        base_name: "audit-report".into(),
    };
    let artifact_id = format!("{AUDITS_ROOT}/{ym}/{}/audit-report", req.execution_id);
    let identity = ArtifactIdentity {
        artifact_id,
        kind: ArtifactKind::parse(AUDIT_REPORT_KIND_ID, AUDIT_REPORT_KIND_PAIRED)
            .map_err(|e| AuditKitError::PathRejected(e.to_string()))?,
    };
    let producer = ArtifactProducer {
        agent: req.producer.agent.clone(),
        execution_id: req.execution_id.clone(),
    };
    let store = LocalAuditDualStore::new(store_base);
    let write_req = DualWriteRequest {
        locator: locator.clone(),
        payload: normalized,
        narrative_md: req.narrative_md.clone(),
        identity,
        producer: producer.clone(),
    };
    let computer = AuditReportComputer;
    let outcome = store
        .write_audit(write_req, &computer)
        .map_err(map_store_error)?;
    store
        .read(
            DualReadRequest {
                locator,
                mode: ReadMode::Full,
            },
            &computer,
        )
        .map_err(|e| AuditKitError::PostWriteVerifyFailed(e.to_string()))?;
    let env = outcome.result.envelope;
    let json_path = format!("{AUDITS_ROOT}/{ym}/{}/audit-report.json", req.execution_id);
    let md_path = format!("{AUDITS_ROOT}/{ym}/{}/audit-report.md", req.execution_id);
    Ok(json!({
        "json_path": json_path,
        "md_path": md_path,
        "idempotent": outcome.idempotent,
        "identity": env.identity,
        "producer": producer,
        "derived": env.derived,
        "integrity": env.integrity,
    }))
}

fn validate_execution_id(id: &str) -> Result<(), AuditKitError> {
    if id.is_empty() || id.len() > 64 {
        return Err(AuditKitError::RequestInvalid("execution_id longitud".into()));
    }
    if !id
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-')
    {
        return Err(AuditKitError::RequestInvalid("execution_id charset".into()));
    }
    Ok(())
}