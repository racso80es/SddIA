---
feature_name: aut-221-events-redb-sanitize-compact-audit
created: "2026-12-11"
process: feature
agent: tekton
phase: execution
branch_name: feat/aut-221-events-redb-sanitize-compact-audit
persist_ref: docs/features/aut-221-events-redb-sanitize-compact-audit
tracker_ref: AUT-221
document_id: PBI-CORE-EVENTS-REDB-SANITIZE-COMPACT-AUDIT
execution_id: "827df422-7821-482b-ac84-5b2a350501fd"
---

# Implementation — AUT-221

- `SanitizeStoreReport` + `drop_legacy_tables` + `one_shot_sanitize` en adaptador Redb.
- `sanitize_productive_redb` en host.
- `event-bus-audit`: help temprano, `collect_all_deliveries`, `operation=sanitize_events_redb`.
