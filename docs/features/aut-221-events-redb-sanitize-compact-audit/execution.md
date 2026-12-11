---
feature_name: aut-221-events-redb-sanitize-compact-audit
created: "2026-12-11"
updated: "2026-12-11"
process: feature
branch_name: feat/aut-221-events-redb-sanitize-compact-audit
persist_ref: docs/features/aut-221-events-redb-sanitize-compact-audit
tracker_ref: AUT-221
document_id: PBI-CORE-EVENTS-REDB-SANITIZE-COMPACT-AUDIT
execution_id: "827df422-7821-482b-ac84-5b2a350501fd"
agent: tekton
phase: Ejecución
verdict: ok-oracles
phases_closed:
  - id: t1-redb-one-shot-sanitize
    status: done
  - id: t2-event-bus-audit-cli
    status: done
  - id: t3-oracles-close
    status: done
norm_ref: features-documentation-pattern
---

# Execution — AUT-221

## Oráculos

- `cargo test -p sddia-infrastructure-redb-event --lib aut221`
- `cargo test -p event-bus-audit aut221`
- Productivo: `sanitize_events_redb` → bytes 121720832 → 8216576; legacy 4 tablas; orphan 14108
- `event-bus-audit --help` sin cambio mtime
- KA-TOR-01: verify-compiled-capsules success 41/41

## AUT-220 (frío)

Bus Redb / `sweep_expired` operó durante la corrida (saneamiento productivo) sin incidencias de lock ni fractura.
