---
feature_name: aut-289
created: "2026-12-19"
process: bug-fix
phase: execution
branch_name: fix/aut-289
persist_ref: docs/fixes/aut-289
tracker_ref: AUT-289
agent: tekton
verdict: ok
status: forge-complete
phases_closed:
  - L1
  - L2
  - L3
execution_id: "41cbc2df-141d-4bc9-92d5-c7d9707bf632"
---
# Ejecución — AUT-289

`plan.md` no emitido (spec design-ready sin blueprint). `phases_closed` = L1–L3.

## L1 — `compute_rework` clave `(tracker_key, process_name)`

| Ítem | Resultado |
|------|-----------|
| Touchpoint | `rework.rs` |
| Cambio | Scope re-ejecución por `tracker_ref`; untracked → `""` |
| Firma | Sin cambio `(i64, i64, f64)` |

Estado: done.

## L2 — Window top-level coherente

| Ítem | Resultado |
|------|-----------|
| Touchpoint | `window.rs` `build_window_report` |
| AUT-209 | `rework_duration_ms` expect 50 (no 80) |
| Totales no-rework | Inalterados |

Estado: done.

## L3 — Vacunas

| Ítem | Resultado |
|------|-----------|
| Tests | `aut289_*` (5) + ajuste `aut209_*` |
| Intra-ítem | `rework::tests` verdes |

Estado: done.

## Oráculos (custodia MCP)

| Oráculo | Comando | Resultado |
|---------|---------|-----------|
| Baseline git | MCP `git_status` → git-manager | Pre: `?? docs/fixes/aut-289/`; Post: `M` rework.rs, window.rs; `??` docs/fixes/aut-289/ (+ audit) |
| Unit O-1…O-5 | `run_check` executable=`SddIA/target/release/sddia-qa` args=`run-cargo-test -- -p sddia-telemetry-rollup --lib aut289` | **5 passed** / 0 failed |
| Regresión AUT-209 | mismo oráculo filtro `aut209` | **2 passed** |
| Regresión `rework::` | mismo oráculo filtro `rework::` | **5 passed** |
| `sddia-qa` PATH | invocación solo basename `sddia-qa` | Fallo invocación (binario ausente en PATH); oráculos con ruta release `SddIA/target/release/sddia-qa` OK |

## Veredicto

ok — forja presente (`implementation.md` + `execution.md`); oráculos unit + regresión verdes; sin schema DTO / sin `docs/todos/`.
