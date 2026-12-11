---
feature_name: aut-221-events-redb-sanitize-compact-audit
created: "2026-12-11"
process: feature
agent: dedalo
phase: design
branch_name: feat/aut-221-events-redb-sanitize-compact-audit
persist_ref: docs/features/aut-221-events-redb-sanitize-compact-audit
tracker_ref: AUT-221
document_id: PBI-CORE-EVENTS-REDB-SANITIZE-COMPACT-AUDIT
execution_id: "827df422-7821-482b-ac84-5b2a350501fd"
---

# Spec — AUT-221

```yaml
phases:
  - id: t1-redb-one-shot-sanitize
    name: "T1 — saneamiento único Redb (legacy + sweep + compact)"
    intent: "RedbEventAdapter::one_shot_sanitize + host sanitize_productive_redb; respaldo; drop tablas legacy; barrido sweep_expired en bucle; Database::compact."
    delegates_to: ["agent:tekton"]
  - id: t2-event-bus-audit-cli
    name: "T2 — event-bus-audit --help y paginación list_deliveries"
    intent: "argv --help|-h sin abrir store; collect_all_deliveries con cursor; operation=sanitize_events_redb con confirm."
    delegates_to: ["agent:tekton"]
  - id: t3-oracles-close
    name: "T3 — oráculos --lib, KA-TOR-01 y validación"
    intent: "cargo test -p crates tocados; verify-compiled-capsules 41/41; validacion.md APTO."
    delegates_to: ["agent:tekton", "agent:argos"]
```

## Touchpoints

- `SddIA/infrastructure/adapters/redb_event_adapter/src/lib.rs`
- `SddIA/sddia-event-manager-host/src/lib.rs`
- `SddIA/tools/event-bus-audit/src/main.rs`
