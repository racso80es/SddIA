//! CheckOutcome, EvidenceAnchor, CheckV2 (D-CHECK).

use crate::git_sha40::GitSha40;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum CheckOutcome {
    Apto,
    NoApto { reason: String },
    Open,
    PendingCi { run_id: Option<String> },
    NotApplicable,
}

impl CheckOutcome {
    pub fn is_closed(&self) -> bool {
        matches!(
            self,
            CheckOutcome::Apto | CheckOutcome::NotApplicable | CheckOutcome::NoApto { .. }
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum EvidenceAnchor {
    Command {
        argv: Vec<String>,
        exit_code: i32,
    },
    Artifact {
        rel_path: String,
    },
    Git {
        sha: GitSha40,
    },
    Ci {
        run_id: String,
        url: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CheckV2 {
    pub id: String,
    pub name: String,
    pub outcome: CheckOutcome,
    pub evidence: Vec<EvidenceAnchor>,
}