---
feature_name: aut-255-repo-baseline-status
created: "2026-12-15"
process: feature
branch_name: feat/aut-255-repo-baseline-status
persist_ref: docs/features/aut-255-repo-baseline-status
tracker_ref: AUT-255
document_id: PBI-CORE-REPO-BASELINE-STATUS
execution_id: "ab86076d-4b32-47af-8a8c-b6d6ea0f7339"
agent: tekton
phase: Ejecución
verdict: ok
status: complete
phases_closed:
  - ola0_red_oracles_baseline
  - module_lib_cli_wire
  - tempdir_lib_vaccines
  - release_gates_doc_close
norm_ref: features-documentation-pattern
---

# Ejecución — AUT-255

| Fase | Estado |
|------|--------|
| ola0_red_oracles_baseline | done |
| module_lib_cli_wire | done |
| tempdir_lib_vaccines | done |
| release_gates_doc_close | done |

## Oráculos

| Oráculo | Resultado |
|---------|-----------|
| Ola 0 | `oracle-red.log`: subcomando ausente, módulo ausente, filtro `aut255_` sin vacunas |
| `cargo test -p sddia-qa --lib` paralelo | 13 passed, 0 failed, 0 residuos porcelain nuevos |
| `cargo build --release -p sddia-qa` (`RUSTFLAGS=-D warnings`, `CARGO_TARGET_DIR` del crate root) | finished release |
| `--seal-capsules` `sddia-qa` (`write_genome: false`, `write_witness: true`) antes del `--lib` final | sealed |
| `SDDIA_ALLOW_STALE_RUNTIME=0` release `repo-baseline-status --json` | stdout JSON de una línea, stderr vacío, exit 0, `success: true`, 0 rutas absolutas de host |
| `verify-compiled-capsules --json` | `binary_count` 41 = `crate_count` 41, `stale_count` 0, `missing_count` 0, `success: true` |

## AC

| AC | Estado |
|----|--------|
| CA-1 | done — JSON release con el contrato completo y DA-2 limpio |
| CA-2 | done — vacunas TempDir: limpio, untracked, modificado, `.vscode/` ignorado, paridad y divergencia, stash presente y ausente |
| CA-3 | done — `--lib` en paralelo sobre TempDir |
| CA-4 | done — contrato DOMAIN_BLIND sin hardcodes de cliente |

Captura verde: `oracle-green.log`.
