---
feature_name: aut-247-telemetry-cluster-filename-128
created: "2026-12-14"
process: bug-fix
branch_name: fix/aut-247-telemetry-cluster-filename-128
persist_ref: docs/fixes/aut-247-telemetry-cluster-filename-128
tracker_ref: AUT-247
execution_id: "03e86dba-5459-4e56-976d-d0e8b355536c"
priority: high
effort_est: S
value_class: BLINDAJE
---

# Spec — AUT-247: acote ≤128 B nombres clusters telemetría

## Misión

Garantizar que atestaciones bajo `.SddIA/telemetry/clusters/` respeten `<= 128` bytes de `file_name` (incl. `.json` y `.json.tmp`) con holgura en ecryptfs (`f_namemax` ≈ 143), reutilizando el mismo generador en dedupe FS y `write_cluster_attestation`.

## Touchpoints

| Superficie | Cambio |
|------------|--------|
| `friction_dedupe_fs.rs` | `MAX_CLUSTER_FILENAME_BYTES = 128`; `stem_for_dedupe_key` / `cluster_attestation_json_filename` públicos |
| `sddia-telemetry-rollup` `lib.rs` | re-export API acotada |
| `telemetry_reactive.rs` `write_cluster_attestation` | usar `cluster_attestation_json_filename` |
| Tests | `aut247_*` + aserciones `<= 128` en ambos crates |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| AC-1 | Basename determinista SHA-256 + prefijo truncado; `len <= 128` para `.json` y `.json.tmp` |
| AC-2 | `execute-process` atestación usa el mismo generador que rollup dedupe |
| AC-3 | Oráculos `--lib` verdes; KA-TOR-01 tras sellado; `telemetry-session-close --date 2026-12-13 --json` sin os error 36 |