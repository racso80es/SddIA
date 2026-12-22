---
feature_name: aut-325
created: "2026-12-22"
process: bug-fix
branch_name: fix/aut-325
persist_ref: docs/fixes/aut-325
tracker_ref: AUT-325
pbi_ref: AUT-325
execution_id: "f893bfe5-33ca-4245-be23-f584763fc945"
agent: tekton
phase: Ejecución
verdict: ok-oracles
phases_closed:
  - ola0_red
  - digest_l1
  - wire_callers
  - reseal_preserve
  - rebuild_oracles
---

# Execution — AUT-325

## Fases

| Fase | Estado |
|------|--------|
| T0 oracle-red | done |
| T1 digest L1 + vacunas | done |
| T2 cableado `for_persist` | done (inventario vacío de callers productivos) |
| T3 reseal conservador + vacunas | done |
| T4 rebuild / oráculos | done |

## Oráculos

| Oráculo | Resultado |
|---------|-----------|
| `cargo test -p execute-process --lib aut325_` | verde (3 tests) |
| `cargo test -p sw-cycle-persist --lib` | verde (28 tests) |
| `RUSTFLAGS="-Dwarnings" cargo check --lib` (`execute-process`, `sddia-artifacts`, `sddia-qa`, `sw-cycle-persist`) | verde |
| `cargo build --release -p` (mismos paquetes, `CARGO_TARGET_DIR=SddIA/target`) | verde |
| `execute-process --seal-capsules` (4 cápsulas) | verde |
| `verify-compiled-capsules` (KA-TOR-01) | `41/41`, `stale_count=0`, `success=true` |

Evidencia: `oracle-red.log`, `oracle-green.log`.

## Veredicto

**ok-oracles** — parche L1 + reseal conservador materializado; oráculos locales y paridad de cápsulas en verde. Argos/DCC pendientes del proceso.