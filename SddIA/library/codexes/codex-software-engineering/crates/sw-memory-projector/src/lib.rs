//! Proyector de dominio `software-engineering` — literales opacos fuera del Shared Kernel.

use sddia_core::ports::cognitive_memory::contract::{
    Clock, MemoryAtom, SystemClock, TrustTier, UpsertAtomRequest, STATUS_ACTIVE,
};
use sddia_core::ports::cognitive_memory::port::CognitiveMemoryPort;
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub const DOMAIN_SE: &str = "software-engineering";
pub const NS_SE: &str = "sddia.cognitive.domain.software-engineering";

#[derive(Debug, Error)]
pub enum SeProjectionError {
    #[error("{0}")]
    Port(String),
    #[error("{0}")]
    Validation(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SeProjectionItem {
    pub logical_key: String,
    pub payload: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SeProjectionInput {
    pub execution_id: String,
    /// Colección opaca (no tipada en kernel).
    pub collection: String,
    pub store_key: String,
    pub items: Vec<SeProjectionItem>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct SeProjectionReport {
    pub upserted: u32,
    pub skipped: u32,
}

/// Proyecta átomos de dominio SE vía puerto cognitivo (sin I/O LanceDB en este crate).
pub fn project_software_engineering_atoms(
    port: &dyn CognitiveMemoryPort,
    inputs: &SeProjectionInput,
) -> Result<SeProjectionReport, SeProjectionError> {
    if inputs.collection.trim().is_empty() {
        return Err(SeProjectionError::Validation(
            "collection must not be empty".into(),
        ));
    }
    if inputs.store_key.trim().is_empty() {
        return Err(SeProjectionError::Validation(
            "store_key must not be empty".into(),
        ));
    }
    if reject_absolute_store_key(&inputs.store_key) {
        return Err(SeProjectionError::Validation(
            "store_key must be relative (no absolute host paths)".into(),
        ));
    }

    let clock = SystemClock;
    let now = clock.now_unix_s();
    let mut report = SeProjectionReport::default();

    for item in &inputs.items {
        let key = item.logical_key.trim();
        if key.is_empty() {
            report.skipped = report.skipped.saturating_add(1);
            continue;
        }
        let mut payload = item.payload.clone();
        if let Some(obj) = payload.as_object_mut() {
            obj.entry("store_key")
                .or_insert_with(|| serde_json::Value::String(inputs.store_key.clone()));
            obj.entry("execution_id")
                .or_insert_with(|| serde_json::Value::String(inputs.execution_id.clone()));
        } else {
            payload = serde_json::json!({
                "store_key": inputs.store_key,
                "execution_id": inputs.execution_id,
                "body": item.payload,
            });
        }

        let atom = MemoryAtom {
            id: format!("se:{key}"),
            atom_id: Some(format!("se:{key}")),
            namespace: NS_SE.to_string(),
            trust_tier: TrustTier::CoreSovereign,
            payload,
            updated_at_unix_s: now,
            domain: Some(DOMAIN_SE.to_string()),
            collection: Some(inputs.collection.clone()),
            status: Some(STATUS_ACTIVE.to_string()),
            superseded_by: None,
        };

        port.upsert_atom(UpsertAtomRequest { atom })
            .map_err(|e| SeProjectionError::Port(e.to_string()))?;
        report.upserted = report.upserted.saturating_add(1);
    }

    Ok(report)
}

fn reject_absolute_store_key(raw: &str) -> bool {
    let t = raw.trim();
    if t.starts_with('/') || t.starts_with("~/") {
        return true;
    }
    let b = t.as_bytes();
    b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/')
}

#[cfg(test)]
mod tests {
    use super::*;
    use sddia_core::ports::cognitive_memory::memory_mock::InMemoryMemoryMock;

    #[test]
    fn se_upsert_sets_opaque_domain_and_namespace() {
        let mock = InMemoryMemoryMock::new();
        let input = SeProjectionInput {
            execution_id: "exec-1".into(),
            collection: "se_ops".into(),
            store_key: ".SddIA/vector_store/lancedb".into(),
            items: vec![SeProjectionItem {
                logical_key: "cycle-close".into(),
                payload: serde_json::json!({"phase": "done"}),
            }],
        };
        let report = project_software_engineering_atoms(&mock, &input).unwrap();
        assert_eq!(report.upserted, 1);

        use sddia_core::ports::cognitive_memory::contract::{QueryAtomsRequest, QueryBudget};
        let queried = mock
            .query_atoms(QueryAtomsRequest {
                budget: QueryBudget {
                    max_results: 4,
                    max_scan: None,
                    namespace: Some(NS_SE.into()),
                    trust_tier: None,
                    top_k: None,
                    max_tokens: None,
                    domain: Some(DOMAIN_SE.into()),
                    collection: Some("se_ops".into()),
                    status: None,
                },
                query_text: None,
                query_embedding: None,
            })
            .unwrap();
        assert_eq!(queried.atoms.len(), 1);
        assert_eq!(queried.atoms[0].domain.as_deref(), Some(DOMAIN_SE));
        assert_eq!(
            queried.atoms[0].payload.get("store_key").and_then(|v| v.as_str()),
            Some(".SddIA/vector_store/lancedb")
        );
    }

    #[test]
    fn se_rejects_absolute_store_key() {
        let mock = InMemoryMemoryMock::new();
        let input = SeProjectionInput {
            execution_id: "e".into(),
            collection: "c".into(),
            store_key: "/tmp/abs".into(),
            items: vec![SeProjectionItem {
                logical_key: "k".into(),
                payload: serde_json::json!({}),
            }],
        };
        assert!(project_software_engineering_atoms(&mock, &input).is_err());
    }
}