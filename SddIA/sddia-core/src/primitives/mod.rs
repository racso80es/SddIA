//! Value objects del Piso 1 (léxicos, sin I/O de dominio).

mod artifact_kind;
mod https_url;
mod rel_repo_path;
mod sha256_digest;
mod slug;
mod timestamp;

pub use artifact_kind::ArtifactKind;
pub use https_url::HttpsUrl;
pub use rel_repo_path::RelRepoPath;
pub use sha256_digest::Sha256Digest;
pub use slug::Slug;
pub use timestamp::Rfc3339Timestamp;