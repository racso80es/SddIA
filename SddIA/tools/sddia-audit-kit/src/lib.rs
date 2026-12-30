//! Librería `sddia-audit-kit`.

pub mod canal1;
pub mod clock;
pub mod error;
pub mod git_window;
pub mod ops;
pub mod persist;
pub mod sanitize;
pub mod snapshot;
pub mod store;

use crate::canal1::Canal1Source;
use crate::error::AuditKitError;
use crate::ops::CapsuleOp;
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Arc;

pub const ENTITY_ID: &str = "sddia-audit-kit";

pub struct Deps {
    pub canal1: Arc<dyn Canal1Source>,
    pub store_base: PathBuf,
}

pub fn extract_request(root: &Value) -> &Value {
    root.get("request").unwrap_or(root)
}

pub fn validate_meta(root: &Value) -> Result<(), AuditKitError> {
    let meta = root
        .get("meta")
        .ok_or_else(|| AuditKitError::MetaInvalid("meta obligatorio".into()))?;
    let ver = meta
        .get("schemaVersion")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    if ver != "2.0" {
        return Err(AuditKitError::MetaInvalid(format!(
            "meta.schemaVersion debe ser 2.0 (got '{ver}')"
        )));
    }
    let kind = meta
        .get("entityKind")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    if kind != "tool" {
        return Err(AuditKitError::MetaInvalid(format!(
            "meta.entityKind debe ser tool (got '{kind}')"
        )));
    }
    let id = meta.get("entityId").and_then(|v| v.as_str()).unwrap_or("");
    if id != ENTITY_ID {
        return Err(AuditKitError::MetaInvalid(format!(
            "meta.entityId debe ser {ENTITY_ID} (got '{id}')"
        )));
    }
    Ok(())
}

pub fn run(root: &Value, deps: &Deps) -> Result<Value, AuditKitError> {
    validate_meta(root)?;
    let req_val = extract_request(root);
    let op: CapsuleOp = serde_json::from_value(req_val.clone()).map_err(|e| {
        AuditKitError::RequestInvalid(e.to_string())
    })?;
    match op {
        CapsuleOp::Snapshot(s) => snapshot::run_snapshot(
            s,
            &snapshot::SnapshotDeps {
                canal1: Arc::clone(&deps.canal1),
            },
        ),
        CapsuleOp::Persist(p) => persist::run_persist(p, deps.store_base.clone()),
    }
}

#[cfg(test)]
mod oracle_tests;