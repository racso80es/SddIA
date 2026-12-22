use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sddia_core::ports::cycle_artifact_store::DerivableState;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CriterionStatusV2 {
    Open,
    Closed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CriterionV2 {
    pub id: String,
    pub name: String,
    pub status: CriterionStatusV2,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ObjectivesPayloadV2 {
    pub feature_name: String,
    pub process: String,
    pub criteria: Vec<CriterionV2>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ObjectivesDerivedV2 {
    pub criterion_count: u32,
    pub open_ids: Vec<String>,
}

impl DerivableState for ObjectivesPayloadV2 {
    type Derived = ObjectivesDerivedV2;

    fn compute_derived(payload: &Self) -> Self::Derived {
        let mut open_ids: Vec<String> = payload
            .criteria
            .iter()
            .filter(|c| c.status == CriterionStatusV2::Open)
            .map(|c| c.id.clone())
            .collect();
        open_ids.sort();
        ObjectivesDerivedV2 {
            criterion_count: payload.criteria.len() as u32,
            open_ids,
        }
    }
}

pub fn validate_objectives_payload(payload: &ObjectivesPayloadV2) -> Result<(), String> {
    if payload.feature_name.trim().is_empty() {
        return Err("feature_name vacío".into());
    }
    if payload.criteria.is_empty() {
        return Err("criteria no puede estar vacío".into());
    }
    Ok(())
}