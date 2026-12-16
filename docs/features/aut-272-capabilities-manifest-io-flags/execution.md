---
feature_name: aut-272-capabilities-manifest-io-flags
created: "2026-12-16"
updated: "2026-12-16"
process: feature
purpose: Cierre de forja Tekton — cli_flags SSOT y processes[] RO en capabilities-manifest (AUT-272)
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
items_applied:
  - ola0_red_oracles_aut272
  - ssot_cli_flags_qa_commands
  - processes_ro_collect
  - tempdir_lib_vaccines_parity
  - release_gates_doc_close
phases_closed:
  - ola0_red_oracles_aut272
  - ssot_cli_flags_qa_commands
  - processes_ro_collect
  - tempdir_lib_vaccines_parity
  - release_gates_doc_close
norm_ref: features-documentation-pattern
---

# Ejecución — aut-272-capabilities-manifest-io-flags (`AUT-272`)

## Fases

| id | status |
|----|--------|
| ola0_red_oracles_aut272 | done |
| ssot_cli_flags_qa_commands | done |
| processes_ro_collect | done |
| tempdir_lib_vaccines_parity | done |
| release_gates_doc_close | done |

## Evidencia

- Ola 0: manifiesto frio `schema_version` 1.0.0 sin clave `processes` y sin `cli_flags` en `qa_commands`. Registro en `oracle-red.log`.
- T1/T2: `qa_cli_flags_ssot` cubre el conjunto de `qa_command_slugs()` (39 slugs, 0 huerfanos). Merge de `cli_flags` solo en el brazo `qa_commands`. `collect_processes_ro` emite 65 procesos en el repo, orden `(name, rel)`, con `refine-item`, `feature`, `bug-fix`, `delivery-close-cycle` y `accept-pr`.
- Compilacion selectiva: `cargo build --release --manifest-path SddIA/Cargo.toml -p sddia-qa` con `RUSTFLAGS=-D warnings`. `Finished release profile` en 15.28s. Exit 0.
- Sellado: `--seal-capsules` names `sddia-qa`, `write_genome` false, `write_witness` true. `count_ok` 1, `count_err` 0. `source_sha256` `sha256:a7f64d74998ef9ec7af77a48f9fc7314f6fa9868ee84e2068f6501f543be4e34`.
- KA-TOR-01: `binary_count` 41, `crate_count` 41, `stale_count` 0, `missing_count` 0, `success` true.
- `--lib`: `cargo test -p sddia-qa --lib` → `47 passed; 0 failed; 0 ignored`. `aut257_*` y `aut272_*` en verde.
- Smoke `capabilities-manifest --json`: exit 0, `cli_flags` en las 39 entradas, `processes` 65, DA-2 sin rutas absolutas de host.
