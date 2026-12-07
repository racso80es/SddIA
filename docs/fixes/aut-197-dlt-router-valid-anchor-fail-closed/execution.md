---
feature_name: aut-197-dlt-router-valid-anchor-fail-closed
created: "2026-12-07"
process: bug-fix
phase: execution
branch_name: fix/aut-197-dlt-router-valid-anchor-fail-closed
persist_ref: docs/fixes/aut-197-dlt-router-valid-anchor-fail-closed
document_id: PBI-CORE-DLT-ROUTER-VALID-ANCHOR-FAIL-CLOSED
tracker_ref: AUT-197
execution_id: "b47e9759-db8d-44b5-bd6b-b8c3256de243"
agent: tekton
verdict: ok
---

# Execution — AUT-197

## Baseline git

Working tree limpio respecto al fix (código y docs bajo `persist_ref` commitados en rama). DA-2: **0** rutas `.SddIA/` en `origin/main...HEAD`.

## Oráculos de test (`sddia-qa run-cargo-test`)

| Filtro | Resultado |
|--------|-----------|
| `-p execute-process --lib aut197_t` | **ok** — 7 passed (T1–T7) |
| `-p execute-process --lib dlt` | **ok** — 20 passed |
| `-p execute-process --lib iota` | **ok** — 3 passed |
| `-p execute-process --lib batch` | **ok** — 32 passed |

## KA-TOR-01 (`verify-compiled-capsules --json`)

**ok** — `binary_count == crate_count` (41), `stale_count: 0`, `missing_count: 0`, `success: true` tras `cargo build --release -p execute-process -p sddia-qa` y `--seal-capsules` (`write_genome: false`, `write_witness: true`).

## AC checklist

| AC | Estado |
|----|--------|
| AC-1 predicado estricto | **ok** |
| AC-2 fail-closed sin digest | **ok** |
| AC-3 sellos vía puerto | **ok** |
| AC-4 vacunas + KA-TOR + DA-2 | **ok** |

## Veredicto

**ok** — `route_domain_core.rs` endurecido; evolution `ae84ccc2-4d70-4f78-83db-fef4e2471980` registrada y commiteada.