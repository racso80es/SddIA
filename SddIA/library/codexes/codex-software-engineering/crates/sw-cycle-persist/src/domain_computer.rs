//! DerivableComputer por kind.id de slot SE.

use crate::dto_v2::{
    execution::ExecutionPayloadV2, objectives::{self, ObjectivesPayloadV2}, plan::{self, PlanPayloadV2},
    validacion::ValidacionPayloadV2,
};
use sddia_core::ports::cycle_artifact_store::{
    CycleArtifactStoreError, DerivableComputer, DerivableState,
};
use serde_json::Value;

pub struct SeDomainComputer {
    kind_id: String,
}

impl SeDomainComputer {
    pub fn for_kind(kind_id: &str) -> Result<Self, CycleArtifactStoreError> {
        match kind_id {
            "objectives" | "plan" | "execution" | "validacion" => Ok(Self {
                kind_id: kind_id.to_string(),
            }),
            other => Err(CycleArtifactStoreError::InvalidRequest(format!(
                "kind desconocido: {other}"
            ))),
        }
    }
}

impl DerivableComputer for SeDomainComputer {
    fn compute_derived(&self, payload: &Value) -> Result<Value, CycleArtifactStoreError> {
        match self.kind_id.as_str() {
            "objectives" => {
                let p: ObjectivesPayloadV2 = serde_json::from_value(payload.clone())
                    .map_err(|e| CycleArtifactStoreError::InvalidRequest(e.to_string()))?;
                objectives::validate_objectives_payload(&p)
                    .map_err(CycleArtifactStoreError::InvalidRequest)?;
                serde_json::to_value(ObjectivesPayloadV2::compute_derived(&p))
                    .map_err(|e| CycleArtifactStoreError::Storage(e.to_string()))
            }
            "plan" => {
                let p: PlanPayloadV2 = serde_json::from_value(payload.clone())
                    .map_err(|e| CycleArtifactStoreError::InvalidRequest(e.to_string()))?;
                plan::validate_plan_payload(&p)
                    .map_err(CycleArtifactStoreError::InvalidRequest)?;
                serde_json::to_value(PlanPayloadV2::compute_derived(&p))
                    .map_err(|e| CycleArtifactStoreError::Storage(e.to_string()))
            }
            "execution" => {
                let p: ExecutionPayloadV2 = serde_json::from_value(payload.clone())
                    .map_err(|e| CycleArtifactStoreError::InvalidRequest(e.to_string()))?;
                serde_json::to_value(ExecutionPayloadV2::compute_derived(&p))
                    .map_err(|e| CycleArtifactStoreError::Storage(e.to_string()))
            }
            "validacion" => {
                let p: ValidacionPayloadV2 = serde_json::from_value(payload.clone())
                    .map_err(|e| CycleArtifactStoreError::InvalidRequest(e.to_string()))?;
                serde_json::to_value(ValidacionPayloadV2::compute_derived(&p))
                    .map_err(|e| CycleArtifactStoreError::Storage(e.to_string()))
            }
            other => Err(CycleArtifactStoreError::InvalidRequest(format!(
                "kind desconocido: {other}"
            ))),
        }
    }
}