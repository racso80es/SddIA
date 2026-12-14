---
feature_name: aut-247-telemetry-cluster-filename-128
created: "2026-12-14"
process: bug-fix
branch_name: fix/aut-247-telemetry-cluster-filename-128
persist_ref: docs/fixes/aut-247-telemetry-cluster-filename-128
tracker_ref: AUT-247
execution_id: "03e86dba-5459-4e56-976d-d0e8b355536c"
---

# Implementation — AUT-247

## H1 — Acote y API

- `MAX_CLUSTER_FILENAME_BYTES = 128` (antes 200).
- `pub fn stem_for_dedupe_key`, `pub fn cluster_attestation_json_filename`, re-export en `lib.rs`.

## H2 — execute-process

- `write_cluster_attestation` y cleanup `aut208` usan `cluster_attestation_json_filename`.

## H3 — Tests

- `aut247_cluster_filenames_bounded_128_bytes` (rollup).
- `aut247_long_dedupe_key_attestation_filename_le_128_bytes` (execute-process).

## H4 — Runtime

- `cargo build --release -p sddia-telemetry-rollup -p execute-process` con `RUSTFLAGS=-D warnings`.
- `execute-process --seal-capsules` witness `execute-process`.
- `sddia-qa telemetry-session-close --date 2026-12-13 --json`.