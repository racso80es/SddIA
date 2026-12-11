---
feature_name: aut-221-events-redb-sanitize-compact-audit
created: "2026-12-11"
process: feature
branch_name: feat/aut-221-events-redb-sanitize-compact-audit
persist_ref: docs/features/aut-221-events-redb-sanitize-compact-audit
tracker_ref: AUT-221
document_id: PBI-CORE-EVENTS-REDB-SANITIZE-COMPACT-AUDIT
execution_id: "827df422-7821-482b-ac84-5b2a350501fd"
---

# Clarify — AUT-221

## Laudos

- **L-HELP**: `--help`/`-h` debe salir 0 sin tocar `events.redb`.
- **L-PAGE**: `list_deliveries` sin tope 10k; cursor hasta agotar.
- **L-SANITIZE**: operación única con backup, drop tablas legacy (`events`, `family_index`, `subscriber_delivery`, `dead_letter_index`), `sweep_expired` + `compact`.
- **L-DEPENDS**: APIs AUT-219/AUT-220; no reabrir trait.

**ok** — sin preguntas bloqueantes.
