---
feature_name: aut-272-capabilities-manifest-io-flags
created: "2026-12-16"
updated: "2026-12-16"
process: feature
purpose: Materializacion Tekton del manifiesto aditivo AUT-272
branch_name: feat/aut-272-capabilities-manifest-io-flags
persist_ref: docs/features/aut-272-capabilities-manifest-io-flags
tracker_ref: AUT-272
document_id: AUT-272
execution_id: "d8744ca9-2a8d-4af7-be1a-cf7f71f49c89"
anchor_sha: "a6270838"
agent: tekton
phase: execution
status: executed
verdict: ok
norm_ref: features-documentation-pattern
---

# Implementacion — aut-272-capabilities-manifest-io-flags (`AUT-272`)

Superficie unica: `SddIA/tools/sddia-qa/src/capabilities_manifest.rs`.

- `schema_version` permanece `1.0.0`.
- `qa_commands[]` conserva identidad v1 y anade `cli_flags` (`name`, `takes_value`, `required`, `value_hint`).
- `compiled_capsules`, `contracts` y `dynamic_asset` no cambian de forma.
- `processes[]` es seccion top-level de solo lectura. Cada fila: `name`, `contract`, `inputs`, `outputs`, `rel`.
- Ejemplos sellados en smoke: `runtime-proofs-status` (`--json` requerido, `--tracker-ref`, `--commit`, `--branch`); `telemetry-rollup` (`--json`, `--date`, `--tracker-ref`, `--since`, `--until`); `capabilities-manifest` (`--json` requerido).
- Despacho de `main.rs` sin cambios.
