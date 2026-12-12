---
feature_name: aut-231-dcc-ledger-execution-id-collision
created: "2026-12-12"
process: bug-fix
phase: execution
branch_name: fix/aut-231-dcc-ledger-execution-id-collision
persist_ref: docs/fixes/aut-231-dcc-ledger-execution-id-collision
tracker_ref: AUT-231
execution_id: "27db5be4-30cb-4cc3-be96-0bb50216cc87"
agent: tekton
---

# Implementation — AUT-231

## H1 — DCC identidad de ejecución

- `delivery_close::normalize_dcc_execution_identity`: mueve `execution_id` entrante a `correlation_id` si falta, elimina `execution_id`/`workspace_path` antes de `bootstrap_workspace`.
- `build_parent_delivery_close_child_inputs`: `source_process` real (`bug-fix`/`feature`/…), `correlation_id` = `execution_id` del padre; sin pasar `execution_id` al hijo.
- `invoke_orchestrator`: `env_remove("SDDIA_DETACHED_EXECUTION_ID")` al spawn del subproceso.

## H2 — Ledger

- `resolve_ledger_path`: si `{execution_id}.json` existe con otro `process_name`, escribe `{execution_id}-{process_name}.json`.