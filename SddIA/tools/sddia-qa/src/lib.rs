//! Biblioteca de helpers QA reutilizables (vacunas `--lib`).

pub mod capabilities_manifest;
pub mod git_diff_paths;
pub mod execution_status;
pub mod linear_anomaly_tracker;
pub mod list_anomalies;
pub mod memory_maintain;
pub mod memory_query;
pub mod memory_store_status;
pub mod merge_window_status;
pub mod pr_ci_status;
pub mod resolve_anomaly;
pub mod gate_capsule_kind;
pub mod iota_ci_smoke_asserts;
pub mod record_friction;
pub mod repo_baseline_status;
pub mod rollup_path;
pub mod runtime_concurrency_status;
pub mod runtime_proofs_status;
pub mod sanitized_config;
pub mod verify_tools_index;
pub mod verify_capability_contracts;
pub mod verify_compiled_capsules;
