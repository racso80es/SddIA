---
feature_name: aut-318
created: "2026-12-21"
process: bug-fix
branch_name: fix/aut-318
persist_ref: docs/fixes/aut-318
pbi_ref: AUT-318
execution_id: "5bd705b4-643c-40fb-ae82-fa3abb4fae48"
---

# Objetivos — aut-318

## Misión

AUT-318: En SddIA/engine/execute-process/tests/dlt_telemetry.rs, write_min_repo (ref. L39-88 en b912b51b) omite capability_di.bindings y capability-bindings.md, provocando fallos por cumulo.memory-evolution-ingest en los tests de integración (ref. L129-196 / L162, L185). Acotar el fix a dlt_telemetry.rs sin tocar sddia-core, sddia-io ni lancedb-memory-adapter.

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
