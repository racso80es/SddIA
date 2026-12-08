---
feature_name: aut-198-dlt-ci-smoke-and-audit-observability
created: "2026-12-08"
process: feature
purpose: Materialización Tekton — fail-closed IOTA smoke/physical + audit sello DLT (AUT-198)
branch_name: feat/aut-198-dlt-ci-smoke-and-audit-observability
persist_ref: docs/features/aut-198-dlt-ci-smoke-and-audit-observability
tracker_ref: AUT-198
document_id: PBI-CORE-DLT-CI-SMOKE-AND-AUDIT-OBSERVABILITY
execution_id: "dab93da7-a60d-41cb-a89e-9c658cfb2c9a"
agent: tekton
phase: Ejecución
status: implemented
norm_ref: features-documentation-pattern
---

# Implementation — aut-198-dlt-ci-smoke-and-audit-observability (`AUT-198`)

## Resumen

Blindaje CI y observabilidad DLT: smoke IOTA fail-closed en lab (digest `lab-sim-*` + `get_dlt_seal`), job físico sin falso verde vía gate de secreto, y regla `pr_merged_missing_dlt_seal` en `event-bus-audit` con gracia y cutoff PR ≤522.

## Cambios

| Path | Cambio |
|------|--------|
| `SddIA/tools/sddia-qa/src/iota_ci_smoke.rs` | Sin bypass `simulate_lab` en `success:false`; asserts digest + `require_dlt_seal`; campo `dlt_seal` en JSON |
| `SddIA/tools/sddia-qa/src/iota_ci_smoke_asserts.rs` | Helpers y vacunas `--lib` AC-1 |
| `SddIA/tools/sddia-qa/src/lib.rs` / `Cargo.toml` | Crate `lib` para oráculos |
| `.github/workflows/sddia-index-qa.yml` | `iota-wallet-secret-gate` + `eda-iota-physical` condicionado a secreto presente |
| `SddIA/tools/event-bus-audit/src/main.rs` | `audit_pr_merged_dlt_seals`, inputs gracia/cutoff, Kaizen accionable |
| `docs/features/aut-198-dlt-ci-smoke-and-audit-observability/oracle-red.log` | Ola 0 rojo documentado |

## Fuera de alcance (respetado)

Backfill histórico `#503..#522`; `DltAnchorPort`; `route_domain_core` (AUT-197).