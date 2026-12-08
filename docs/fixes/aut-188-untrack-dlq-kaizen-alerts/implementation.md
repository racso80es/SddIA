---
feature_name: aut-188-untrack-dlq-kaizen-alerts
created: "2026-12-08"
process: bug-fix
phase: execution
branch_name: fix/aut-188-untrack-dlq-kaizen-alerts
persist_ref: docs/fixes/aut-188-untrack-dlq-kaizen-alerts
document_id: PBI-CORE-UNTRACK-DLQ-KAIZEN-ALERTS
tracker_ref: AUT-188
execution_id: "016fe3ee-6e00-49c1-a18f-c75b21e18238"
agent: tekton
---

# Implementation — AUT-188

## Resumen

Higiene Git + coherencia PPR: `dlq-kaizen-alerts.json` pasa a estado de instancia (paridad `active-executions.json`). Allowlist PPR vacía; vacuna adaptada al contrato «no restaurar desde HEAD».

## Cambios por superficie

### L1 — `.gitignore` (AC-1)

Entrada junto a `active-executions.json` (AUT-117/AUT-188).

### L2 — Índice Git (AC-2)

`git rm --cached .SddIA/state/dlq-kaizen-alerts.json` — eliminado del índice; fichero conservado en disco e ignorado. `ProdDlqAlertSink` / `ALERTS_STATE_REL` sin cambio.

### L3 — PPR (AC-3)

`pull_request_review.rs`:

- `PPR_EPHEMERAL_STATE_PATHS: &[&str] = &[]`
- Vacuna: `restore_ppr_ephemeral_state_skips_unlisted_or_empty_allowlist` (dirty intact + `restored` vacío).
- `residual_runner` call-site sin cambio (no-op seguro).

### L4 — Oráculos (AC-4)

`sddia-qa run-cargo-test` filtro `restore_ppr_ephemeral`; rebuild release + sello testigos; `verify-compiled-capsules` OK.

## Paths

- `.gitignore`
- `.SddIA/state/dlq-kaizen-alerts.json` (desindexado, no versionado)
- `SddIA/engine/execute-process/src/engine/pull_request_review.rs`
- `docs/fixes/aut-188-untrack-dlq-kaizen-alerts/*`