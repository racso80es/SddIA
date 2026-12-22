use crate::dto_v2::check::CheckV2;
use crate::git_sha40::GitSha40;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sddia_core::ports::cycle_artifact_store::DerivableState;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum GlobalVerdictV2 {
    Apto,
    NoApto,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ValidacionPayloadV2 {
    pub feature_name: String,
    pub branch: String,
    pub global: GlobalVerdictV2,
    pub checks: Vec<CheckV2>,
    pub git_changes: Vec<String>,
    pub pbi_archived: bool,
    pub validated_base_sha: Option<GitSha40>,
    pub validated_head_sha: Option<GitSha40>,
    pub validated_tree_sha: Option<GitSha40>,
    pub diff_digest: Option<String>,
    pub non_blocking_findings: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ValidacionDerivedV2 {
    pub open_check_ids: Vec<String>,
    pub all_closed: bool,
}

impl DerivableState for ValidacionPayloadV2 {
    type Derived = ValidacionDerivedV2;

    fn compute_derived(payload: &Self) -> Self::Derived {
        let mut open_check_ids: Vec<String> = payload
            .checks
            .iter()
            .filter(|c| !c.outcome.is_closed())
            .map(|c| c.id.clone())
            .collect();
        open_check_ids.sort();
        ValidacionDerivedV2 {
            all_closed: open_check_ids.is_empty(),
            open_check_ids,
        }
    }
}