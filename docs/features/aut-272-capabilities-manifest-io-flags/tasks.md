---
feature_name: aut-272-capabilities-manifest-io-flags
created: "2026-12-16"
updated: "2026-12-16"
process: feature
purpose: Checklist de forja Tekton — cli_flags y processes[] (AUT-272)
branch_name: feat/aut-272-capabilities-manifest-io-flags
persist_ref: docs/features/aut-272-capabilities-manifest-io-flags
tracker_ref: AUT-272
document_id: AUT-272
execution_id: "d8744ca9-2a8d-4af7-be1a-cf7f71f49c89"
anchor_sha: "a6270838"
agent: tekton
phase: execution
status: executed
norm_ref: features-documentation-pattern
phases_closed:
  - ola0_red_oracles_aut272
  - ssot_cli_flags_qa_commands
  - processes_ro_collect
  - tempdir_lib_vaccines_parity
  - release_gates_doc_close
---

# Tareas — aut-272-capabilities-manifest-io-flags (`AUT-272`)

## T0 — ola0_red_oracles_aut272
- [x] Baseline F1/F2/F5 en frio.
- [x] Manifiesto sin `cli_flags` ni `processes` registrado en `oracle-red.log`.

## T1 — ssot_cli_flags_qa_commands
- [x] Tabla `qa_cli_flags_ssot` alineada a `usage()` y parsers `has_flag` / `flag_value`.
- [x] Merge aditivo de `cli_flags` tras `identity()` solo en `qa_commands`.

## T2 — processes_ro_collect
- [x] `collect_processes_ro` via `process_search_roots` y `load_frontmatter_yaml`.
- [x] Dedupe por `name` (domain antes que core), skip `index` y `process-contract`, `rel` relativo.

## T3 — tempdir_lib_vaccines_parity
- [x] Vacunas `aut272_cli_flags_parity_with_slugs` y `aut272_processes_sovereign_order_and_da2`.
- [x] `aut257_*` siguen en verde. `file_name` de fixtures dentro de 128 bytes.

## T4 — release_gates_doc_close
- [x] `cargo build --release -p sddia-qa` exit 0.
- [x] Sellado testigo `sddia-qa` y paridad KA-TOR-01.
- [x] `cargo test -p sddia-qa --lib`: 47 passed; 0 failed.
- [x] Smoke `capabilities-manifest --json` con `processes[]` y `cli_flags`.
- [x] `oracle-green.log`, `execution.md` e `implementation.md` alineados. Sin semillas en `docs/todos/`.
