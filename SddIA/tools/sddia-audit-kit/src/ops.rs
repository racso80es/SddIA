//! DTOs de request (`CapsuleOp`).

use sddia_audit_contracts::git_sha40::GitSha40;
use serde::{Deserialize, Serialize};
use sddia_audit_contracts::derived::AuditReportDerived;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum CapsuleOp {
    Snapshot(SnapshotRequest),
    Persist(PersistRequest),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnapshotRequest {
    pub as_of: String,
    pub window_days: u32,
    #[serde(default)]
    pub scope_paths: Vec<String>,
    #[serde(default)]
    pub git_log_stat: Option<Vec<GitCommitStatDto>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GitCommitStatDto {
    pub sha: GitSha40,
    pub committed_at: String,
    pub subject: String,
    pub files: Vec<GitFileStatDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GitFileStatDto {
    pub path: String,
    pub insertions: u32,
    pub deletions: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProducerDto {
    pub agent: String,
    pub execution_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PersistRequest {
    pub execution_id: String,
    pub as_of: String,
    pub producer: ProducerDto,
    pub payload: serde_json::Value,
    pub narrative_md: String,
    #[serde(default)]
    pub derived: Option<AuditReportDerived>,
}