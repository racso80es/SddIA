---
feature_name: aut-221-events-redb-sanitize-compact-audit
created: "2026-12-11"
process: feature
branch_name: feat/aut-221-events-redb-sanitize-compact-audit
persist_ref: docs/features/aut-221-events-redb-sanitize-compact-audit
tracker_ref: AUT-221
document_id: PBI-CORE-EVENTS-REDB-SANITIZE-COMPACT-AUDIT
execution_id: "827df422-7821-482b-ac84-5b2a350501fd"
refinement: refined
---

# Objetivos — AUT-221

## Misión

Reducir `events.redb` eliminando tablas legacy y huérfanos; endurecer `event-bus-audit` (help + paginación).

## AC

| AC | Criterio |
|----|----------|
| AC-1 | Saneamiento único con backup; tablas legacy eliminadas |
| AC-2 | `--help` exit 0 sin alterar mtime del store |
| AC-3 | Paginación completa `list_deliveries` (test `aut221_collect_all_deliveries_pages`) |
| AC-4 | KA-TOR-01: 41/41, stale 0, missing 0 |

## Métrica

Tamaño productivo post-saneamiento documentado (objetivo Linear < 5 MiB; evidencia de corrida incluida).
