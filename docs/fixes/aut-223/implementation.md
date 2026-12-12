---
feature_name: aut-223
created: "2026-12-12"
process: bug-fix
phase: execution
branch_name: fix/aut-223
persist_ref: docs/fixes/aut-223
tracker_ref: AUT-223
document_id: PBI-FIX-EDA-CONTRACT-CATALOG-PARITY
execution_id: "d946e1ad-efcd-488b-90aa-aa9a429dd079"
agent: tekton
---

# Implementation — AUT-223

## H1 — `capability-taxonomy.md` (entity-manager)

- `./sddia-run.sh --process entity-manager` con semilla `entity-manager-seed-taxonomy-2.1.0.json` (forja previa diseño Dedalo).
- `eda:event-manager` → `2.1.0` en YAML `catalog`, tabla legible y bloque «Rigor eda 2.1».
- Bump norma `1.0.0` → `1.0.1`; sincronía `SddIA/library/norms/index.md` y `SddIA/core/eda-coverage.json`.

## H2 — `capability-contracts-contract.md` + resolver meta-contract

- `resolve_meta_contract_path` (`factory.rs`): resolución por `contracts.*` en `cumulo.paths.json` (basename); test `resolve_meta_contract_path_via_cumulo_contracts_basename`.
- `./sddia-run.sh --process entity-manager` con `entity-manager-seed-contracts-contract-2.1.0.json` → §3 «actualmente `2.1.0`».

## H3 — Oráculos

- `sddia-qa verify-capability-contracts --json` → `ok: true`.
- `cargo test -p execute-process --lib all_repo_capability_contracts_carry_valid_identity` — verde.
- Frío AUT-222: `emit_resealed_links_presented_event_id` — verde.
- KA-TOR-01: `cargo build --release -p execute-process -p sddia-qa`; `--seal-capsules` (`write_genome: false`, `write_witness: true`, `names`: execute-process, sddia-qa).