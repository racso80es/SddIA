//! Contrato `sddia.cognitive.memory` 1.1.0 — DTOs DOMAIN_BLIND.

use std::str::FromStr;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use super::error::CognitiveMemoryError;

pub const CONTRACT_ID: &str = "sddia.cognitive.memory";
pub const CONTRACT_VERSION: &str = "1.1.0";
pub const REQUIRED_CONTRACT_RANGE: &str = "^1.0.0";

pub const STATUS_ACTIVE: &str = "active";
pub const STATUS_SUPERSEDED: &str = "superseded";

/// Reloj inyectable (sin I/O).
pub trait Clock: Send + Sync {
    fn now_unix_s(&self) -> i64;
}

#[derive(Debug, Default, Clone, Copy)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now_unix_s(&self) -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0)
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum TrustTier {
    CoreSovereign,
    UserVerified,
    ExternalCapsule,
}

impl TrustTier {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::CoreSovereign => "core_sovereign",
            Self::UserVerified => "user_verified",
            Self::ExternalCapsule => "external_capsule",
        }
    }
}

impl FromStr for TrustTier {
    type Err = CognitiveMemoryError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "core_sovereign" => Ok(Self::CoreSovereign),
            "user_verified" => Ok(Self::UserVerified),
            "external_capsule" => Ok(Self::ExternalCapsule),
            other => Err(CognitiveMemoryError::InvalidRequest(format!(
                "invalid trust_tier literal: {other}"
            ))),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MemoryAtom {
    pub id: String,
    pub namespace: String,
    pub trust_tier: TrustTier,
    pub payload: serde_json::Value,
    pub updated_at_unix_s: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub atom_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collection: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub superseded_by: Option<String>,
}

pub fn logical_atom_id(atom: &MemoryAtom) -> &str {
    atom.atom_id
        .as_deref()
        .filter(|s| !s.is_empty())
        .unwrap_or(atom.id.as_str())
}

pub fn effective_status(atom: &MemoryAtom) -> &str {
    atom.status
        .as_deref()
        .filter(|s| !s.is_empty())
        .unwrap_or(STATUS_ACTIVE)
}

pub fn validate_status_literal(status: &str) -> Result<(), CognitiveMemoryError> {
    if status == STATUS_ACTIVE || status == STATUS_SUPERSEDED {
        Ok(())
    } else {
        Err(CognitiveMemoryError::InvalidRequest(format!(
            "invalid status literal: {status}"
        )))
    }
}

pub fn atoms_semantically_equal(a: &MemoryAtom, b: &MemoryAtom) -> bool {
    a.namespace == b.namespace
        && a.trust_tier == b.trust_tier
        && a.domain == b.domain
        && a.collection == b.collection
        && a.payload == b.payload
}

/// Presupuesto proxy de tokens (spec §4.5).
pub fn token_cost(atom: &MemoryAtom) -> u32 {
    let serialized = serde_json::to_string(&atom.payload).unwrap_or_else(|_| "null".into());
    let len = serialized.len();
    if len == 0 {
        1
    } else {
        ((len as f64) / 4.0).ceil() as u32
    }
}

pub fn apply_max_tokens(atoms: Vec<MemoryAtom>, max_tokens: Option<u32>) -> Vec<MemoryAtom> {
    let Some(limit) = max_tokens else {
        return atoms;
    };
    if limit == 0 {
        return vec![];
    }
    let mut spent = 0u32;
    let mut out = Vec::new();
    for atom in atoms {
        let cost = token_cost(&atom);
        if spent.saturating_add(cost) <= limit {
            spent = spent.saturating_add(cost);
            out.push(atom);
        } else {
            break;
        }
    }
    out
}

impl MemoryAtom {
    pub fn validate_shape(&self) -> Result<(), CognitiveMemoryError> {
        if self.id.trim().is_empty() {
            return Err(CognitiveMemoryError::InvalidRequest(
                "atom id must not be empty".into(),
            ));
        }
        if self.namespace.trim().is_empty() {
            return Err(CognitiveMemoryError::InvalidRequest(
                "atom namespace must not be empty".into(),
            ));
        }
        if let Some(st) = self.status.as_deref() {
            validate_status_literal(st)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct QueryBudget {
    pub max_results: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_scan: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub namespace: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trust_tier: Option<TrustTier>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top_k: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collection: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

impl QueryBudget {
    pub fn validate(&self) -> Result<(), CognitiveMemoryError> {
        if self.max_results == 0 {
            return Err(CognitiveMemoryError::InvalidRequest(
                "max_results must be > 0".into(),
            ));
        }
        if self.max_scan == Some(0) {
            return Err(CognitiveMemoryError::InvalidRequest(
                "max_scan must be > 0 when set".into(),
            ));
        }
        if self.top_k == Some(0) {
            return Err(CognitiveMemoryError::InvalidRequest(
                "top_k must be > 0 when set".into(),
            ));
        }
        if self.max_tokens == Some(0) {
            return Err(CognitiveMemoryError::InvalidRequest(
                "max_tokens must be > 0 when set".into(),
            ));
        }
        if let Some(st) = self.status.as_deref() {
            validate_status_literal(st)?;
        }
        Ok(())
    }

    pub fn effective_status_filter(&self) -> &str {
        self.status
            .as_deref()
            .filter(|s| !s.is_empty())
            .unwrap_or(STATUS_ACTIVE)
    }

    pub fn knn_limit(&self) -> u32 {
        self.top_k.unwrap_or(self.max_results)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HandshakeVersionRequest {
    pub requested_range: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HandshakeVersionResult {
    pub contract: String,
    pub contract_version: String,
    pub compatible: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UpsertAtomRequest {
    pub atom: MemoryAtom,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UpsertAtomResult {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub atom_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GetAtomRequest {
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryAtomsRequest {
    pub budget: QueryBudget,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub query_text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub query_embedding: Option<Vec<f32>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryAtomsResult {
    pub atoms: Vec<MemoryAtom>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DeleteAtomRequest {
    pub id: String,
}