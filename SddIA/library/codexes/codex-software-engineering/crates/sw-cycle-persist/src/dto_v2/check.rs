//! CheckOutcome, EvidenceAnchor, CheckV2 (D-CHECK).

use crate::git_sha40::GitSha40;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sddia_core::primitives::RelRepoPath;

mod rel_repo_path_wire {
    use sddia_core::primitives::RelRepoPath;
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S>(value: &RelRepoPath, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(value.as_str())
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<RelRepoPath, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        RelRepoPath::parse(&s).map_err(serde::de::Error::custom)
    }
}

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
        matches!(self, CheckOutcome::Apto | CheckOutcome::NotApplicable)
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
        #[serde(with = "rel_repo_path_wire")]
        #[schemars(with = "String")]
        rel_path: RelRepoPath,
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
