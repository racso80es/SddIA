---
feature_name: event-cursor-subscription-filter-c
created: "2026-12-18"
updated: "2026-12-18"
process: feature
phase: Implementación
branch_name: feat/event-cursor-subscription-filter-c
persist_ref: docs/features/event-cursor-subscription-filter-c
tracker_ref: AUT-291
execution_id: "a1072529-0ace-486b-b526-67431c859753"
agent: tekton
status: pre-resume-ready
---

# Implementation — AUT-291

## Touchpoints aplicados

| Ámbito | Cambio |
|--------|--------|
| `sddia-core` | DTOs `SubscribeEvents*`; `EventManagerPort::subscribe_events` (default); helpers Filtro C + paginación en `event_query.rs`; mock + suite `aut291_*`; paridad excluye `subscribe_events` del enum 2.1 |
| `sddia-infrastructure-redb-event` | META `subscription_head`, tabla `em_sub_seq`, override `subscribe_events` en `publish_ecst` |
| `execute-process` | `--subscribe-events`, `--query-events` vía `list_events`; wiring `main.rs`; paridad `eda_contract_parity` |
| `SddIA/engine/execute-process.md` | `io_contracts` subscribe-events output |

**Sin cambios:** `sddia-io`, `kalma2-bridge`, schema enum Genoma 2.1.0.

## Criterios spec (local)

| AC | Estado |
|----|--------|
| AC-1 | **APTO** — tipos + default + tests mock |
| AC-2 | **APTO** — `aut291_subscribe_contract_suite` mock + Redb efímero |
| AC-3 | **APTO** — `cursor_out_of_range` |
| AC-4 | **APTO** — adapters compilan; default en FS/External/Recording |
| AC-5 | **APTO** — CLI + io_contract en genome cápsula |
| AC-6 | **APTO** — KA-TOR-01 `binary_count == crate_count`, `stale_count: 0` |