use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sddia_core::ports::cycle_artifact_store::DerivableState;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PhaseStatusV2 {
    Pending,
    InProgress,
    Done,
    Blocked,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PlanPhaseV2 {
    pub id: String,
    pub name: String,
    pub intent: String,
    pub delegates_to: Vec<String>,
    pub status: PhaseStatusV2,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PlanPayloadV2 {
    pub feature_name: String,
    pub phases: Vec<PlanPhaseV2>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PlanDerivedV2 {
    pub phase_count: u32,
    pub open_phase_ids: Vec<String>,
}

impl DerivableState for PlanPayloadV2 {
    type Derived = PlanDerivedV2;

    fn compute_derived(payload: &Self) -> Self::Derived {
        let mut open_phase_ids: Vec<String> = payload
            .phases
            .iter()
            .filter(|p| p.status != PhaseStatusV2::Done)
            .map(|p| p.id.clone())
            .collect();
        open_phase_ids.sort();
        PlanDerivedV2 {
            phase_count: payload.phases.len() as u32,
            open_phase_ids,
        }
    }
}

pub fn validate_plan_payload(payload: &PlanPayloadV2) -> Result<(), String> {
    if payload.feature_name.trim().is_empty() {
        return Err("feature_name vacío".into());
    }
    if payload.phases.is_empty() {
        return Err("phases no puede estar vacío".into());
    }
    Ok(())
}