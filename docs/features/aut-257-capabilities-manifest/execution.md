---
feature_name: aut-257-capabilities-manifest
created: "2026-12-15"
process: feature
branch_name: feat/aut-257-capabilities-manifest
persist_ref: docs/features/aut-257-capabilities-manifest
tracker_ref: AUT-257
document_id: PBI-CORE-CAPABILITIES-MANIFEST
execution_id: "d3ec62ee-fbf0-41cf-bcd3-ba2b5ccbdabc"
agent: tekton
phase: Ejecución
verdict: ok
status: complete
phases_closed:
  - ola0_red_oracles_manifest
  - module_capabilities_manifest_wire
  - verify_tools_index_json
  - tempdir_lib_vaccines_da2
  - release_gates_doc_close
norm_ref: features-documentation-pattern
---

# Ejecución — AUT-257

| Fase | Estado |
|------|--------|
| ola0_red_oracles_manifest | done |
| module_capabilities_manifest_wire | done |
| verify_tools_index_json | done |
| tempdir_lib_vaccines_da2 | done |
| release_gates_doc_close | done |

## Oráculos

| Oráculo | Resultado |
|---------|-----------|
| Ola 0 | `oracle-red.log`: subcomando ausente (exit 1), módulo ausente, `verify-tools-index --json` texto `OK` |
| `cargo test --manifest-path SddIA/Cargo.toml -p sddia-qa --lib aut257_` | 6 passed, 0 failed |
| `cargo test --manifest-path SddIA/Cargo.toml -p sddia-qa --lib` | 37 passed, 0 failed |
| `cargo build --release -p sddia-qa` (`RUSTFLAGS=-D warnings`, `CARGO_TARGET_DIR=SddIA/target`) | finished release |
| `--seal-capsules` `sddia-qa` (`write_genome: false`, `write_witness: true`) | sealed, count_ok 1, count_err 0 |
| `SDDIA_ALLOW_STALE_RUNTIME=0` release `capabilities-manifest --json` | stdout 1 línea JSON, stderr vacío, exit 0, `schema_version` 1.0.0, 0 rutas absolutas de host |
| `SDDIA_ALLOW_STALE_RUNTIME=0` release `verify-tools-index --json` | stdout JSON, stderr vacío, exit 0, `success` true |
| `verify-compiled-capsules --json` | `binary_count` 41 = `crate_count` 41, `stale_count` 0, `missing_count` 0, `success` true |
| `gate-eda-unit-no-real-backend --json` | ok, violation_count 0 |

## AC

| AC | Estado |
|----|--------|
| CA-1 | done — manifiesto v1 en release: `compiled_capsules`, `qa_commands`, `contracts`, `dynamic_asset` |
| CA-2 | done — `verify-tools-index --json` y texto `OK` retrocompatible |
| CA-3 | done — vacunas TempDir `aut257_*` verdes |
| CA-4 | done — `domain_blind` y flags agnósticos en `dynamic_asset` |
| CA-5 | done — identidad `origin`/`mode`, `elf_rel` sin prefijo `SddIA/` duplicado, DA-2 |

Captura verde: `oracle-green.log`.

Descubrimiento de `compiled_capsules.items`: unión de `execution_capsules` y las raíces de `verify_compiled_capsules` (un nivel, `Cargo.toml` + `src/main.rs`), dedupe por slug de paquete. En la corrida release: 41 ítems.
