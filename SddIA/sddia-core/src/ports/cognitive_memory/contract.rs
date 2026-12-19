//! Contrato `sddia.cognitive.memory` 1.0.0 — DTOs DOMAIN_BLIND.

use std::str::FromStr;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use super::error::CognitiveMemoryError;

pub const CONTRACT_ID: &str = "sddia.cognitive.memory";
pub const CONTRACT_VERSION: &str = "1.0.0";
pub const REQUIRED_CONTRACT_RANGE: &str = "^1.0.0";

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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MemoryAtom {
    pub id: String,
    pub namespace: String,
    pub trust_tier: TrustTier,
    pub payload: serde_json::Value,
    pub updated_at_unix_s: i64,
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
        Ok(())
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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UpsertAtomRequest {
    pub atom: MemoryAtom,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UpsertAtomResult {
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GetAtomRequest {
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct QueryAtomsRequest {
    pub budget: QueryBudget,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct QueryAtomsResult {
    pub atoms: Vec<MemoryAtom>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DeleteAtomRequest {
    pub id: String,
}