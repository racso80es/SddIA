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
---

# Implementation — AUT-197

## Resumen

Cerrado el no-op silencioso del anclaje IOTA en `route_domain_batch` / despacho `cumulo.iota-immutable-publisher`:

1. **H1 (AC-1)** — `is_valid_iota_anchor` solo acepta digest válido (`digest_is_valid`); `merkle_anchored` sin digest → `false`; eliminado fallback `contains_key("cumulo*")`.
2. **H2 (AC-2)** — `batched-preanchored` exige `Some(digest)` válido; `ok` sin digest → `failed` + `emit_dlt_batch_fracture` (no transient); extirpado `cumulo="success"` sin digest; preseal/reanchor con success de cápsula sin digest → `stamp_batch_anchor_error` + fracture (sin stamp merkle).
3. **H3 (AC-3/4)** — Vacunas `aut197_t1`…`aut197_t7` en `blocking_tests` (T5 sella/lee vía `EventManagerPort` + `memory_mock`).

## Superficies tocadas

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/route_domain_core.rs` | Predicado, despacho fail-closed, higiene preseal/reanchor, vacunas T1–T7. |
| `docs/fixes/aut-197-dlt-router-valid-anchor-fail-closed/implementation.md` | Este artefacto. |
| `docs/fixes/aut-197-dlt-router-valid-anchor-fail-closed/execution.md` | Oráculos y veredicto. |

Sin cambios de contrato en `eda_port`, `dlt_telemetry_anchor` (reutiliza `digest_is_valid` / `persist_external_dlt_seal`), ni `sddia-eda-catalog`.

## Decisiones aplicadas

- D1/D2/D3 del `spec.md`.
- Fractura también en `batch_mode_iota && !ok` para T4 (ancla inválida visible en bus).
- Git solo vía MCP `git_status` / runtime; sin bypass.
