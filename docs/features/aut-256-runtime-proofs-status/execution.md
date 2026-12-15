---
feature_name: aut-256-runtime-proofs-status
created: "2026-12-15"
process: feature
branch_name: feat/aut-256-runtime-proofs-status
persist_ref: docs/features/aut-256-runtime-proofs-status
tracker_ref: AUT-256
document_id: PBI-CORE-RUNTIME-PROOFS-STATUS
execution_id: "02441ebd-39a0-4d78-b3e0-e73d37b47347"
agent: tekton
phase: Ejecución
verdict: ok
status: complete
phases_closed:
  - ola0_red_oracles_proofs
  - module_lib_cli_wire_paths
  - tempdir_lib_vaccines_da2
  - release_gates_doc_close
norm_ref: features-documentation-pattern
---

# Ejecución — AUT-256

| Fase | Estado |
|------|--------|
| ola0_red_oracles_proofs | done |
| module_lib_cli_wire_paths | done |
| tempdir_lib_vaccines_da2 | done |
| release_gates_doc_close | done |

## Oráculos

| Oráculo | Resultado |
|---------|-----------|
| Ola 0 | `oracle-red.log`: subcomando ausente, módulo ausente, filtro `aut256_` con 0 vacunas |
| `cargo test --release -p sddia-qa --lib` | 29 passed, 0 failed |
| `cargo build --release -p sddia-qa` (`RUSTFLAGS=-D warnings`, `CARGO_TARGET_DIR=target`) | finished release |
| `--seal-capsules` `sddia-qa` (`write_genome: false`, `write_witness: true`) | sealed |
| `SDDIA_ALLOW_STALE_RUNTIME=0` release `runtime-proofs-status --json` | stdout JSON de una línea, exit 0, `success: true`, 0 rutas absolutas de host |
| `verify-compiled-capsules --json` | `binary_count` 41 = `crate_count` 41, `stale_count` 0, `missing_count` 0, `success: true` |

## AC

| AC | Estado |
|----|--------|
| CA-1 | done — JSON release con el contrato completo y DA-2 limpio |
| CA-2 | done — vacunas TempDir: pr-merged, Merkle por event_id y por merge_commit_hash |
| CA-3 | done — atestaciones con vigencia y filtro `--branch` |
| CA-4 | done — clusters `<= 128` B y offenders |
| CA-5 | done — `bak_count` y `reanchor_queue` |
| CA-6 | done — paths vía `cumulo.paths.json` en TempDir y DOMAIN_BLIND |

Captura verde: `oracle-green.log`.

Nota L35 de `spec.md`: la asignación `repo_baseline_status` = AUT-255 y `runtime_concurrency_status` = AUT-254 coincide con los `persist_ref` hermanos. No hay errata que corregir.
