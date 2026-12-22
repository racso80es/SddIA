use crate::git_sha40::GitSha40;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sddia_core::ports::cycle_artifact_store::DerivableState;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ItemStatusV2 {
    Applied,
    Skipped,
    Blocked,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExecutionItemV2 {
    pub id: String,
    pub task_id: String,
    pub status: ItemStatusV2,
    pub commit_sha: Option<GitSha40>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExecutionPayloadV2 {
    pub feature_name: String,
    pub items_applied: Vec<ExecutionItemV2>,
    pub phases_closed: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExecutionDerivedV2 {
    pub applied_count: u32,
    pub blocked_ids: Vec<String>,
}

impl DerivableState for ExecutionPayloadV2 {
    type Derived = ExecutionDerivedV2;

    fn compute_derived(payload: &Self) -> Self::Derived {
        let mut blocked_ids: Vec<String> = payload
            .items_applied
            .iter()
            .filter(|i| i.status == ItemStatusV2::Blocked)
            .map(|i| i.id.clone())
            .collect();
        blocked_ids.sort();
        let applied_count = payload
            .items_applied
            .iter()
            .filter(|i| i.status == ItemStatusV2::Applied)
            .count() as u32;
        ExecutionDerivedV2 {
            applied_count,
            blocked_ids,
        }
    }
}