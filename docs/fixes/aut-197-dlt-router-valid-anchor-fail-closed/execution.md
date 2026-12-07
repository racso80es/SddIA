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
verdict: blocked
---

# Execution — AUT-197

## Baseline git (MCP `git_status`)

```
 M SddIA/engine/execute-process/src/engine/route_domain_core.rs
?? docs/audits/AUT-197.md
?? docs/fixes/aut-197-dlt-router-valid-anchor-fail-closed/
```

DA-2: **0** rutas `.SddIA/` en el diff de trabajo del fix (solo `route_domain_core.rs` + docs bajo `docs/`).

## Oráculos de test (`run_check` → `sddia-qa run-cargo-test`)

| Filtro | Resultado |
|--------|-----------|
| `-p execute-process --lib aut197_t` | **ok** — 7 passed (T1–T7) |
| `-p execute-process --lib dlt` | **ok** — 20 passed |
| `-p execute-process --lib iota` | **ok** — 3 passed |
| `-p execute-process --lib batch` | **ok** — 32 passed |

Comando canónico (vacunas):

```text
SddIA/target/release/sddia-qa run-cargo-test -- -p execute-process --lib aut197_t
→ test result: ok. 7 passed; 0 failed
```

## KA-TOR-01 (`verify-compiled-capsules --json`)

**Ejecutado — FAIL (no inventar éxito)**

```json
{
  "binary_count": 39,
  "crate_count": 41,
  "missing_count": 0,
  "stale_count": 2,
  "success": false,
  "stale": [
    {"name": "execute-process", "reason": "execute-process:source_drift"},
    {"name": "sddia-qa", "reason": "sddia-qa:source_drift"}
  ]
}
```

Causa: drift esperado tras mutar fuente de `execute-process`; no hay vía MCP `run_check` allowlisted para `cargo build --release` (Cerbero deniega `cargo` crudo). `missing_count: 0`.

## AC checklist

| AC | Estado |
|----|--------|
| AC-1 predicado estricto | **ok** (código + T1–T3) |
| AC-2 fail-closed sin digest | **ok** (código + T4) |
| AC-3 sellos vía puerto | **ok** (T5; T6 lab-sim) |
| AC-4 vacunas + KA-TOR + DA-2 | **parcial** — vacunas/DA-2 ok; KA-TOR-01 fail stale |

## Veredicto

**blocked** — implementación y vacunas `--lib` verdes; cierre AC-4 incompleto hasta rebuild release que limpie `source_drift` de `execute-process` (vía runtime/PPR / skill allowlisted, no inventado aquí).
