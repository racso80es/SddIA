---
feature_name: aut-334
created: "2026-12-22"
process: bug-fix
branch_name: fix/aut-334
persist_ref: docs/fixes/aut-334
pbi_ref: AUT-334
execution_id: "296e2919-446f-40db-87a3-de4274f4a991"
---

# Objetivos — aut-334

## Misión

memory-maintain aplica fallback a import_legacy por defecto y omite propagacion de table; falta compact_versions() selectivo por tabla (evolution | memory_atoms | thought_graph_collection | all) con despacho en lancedb-memory-adapter e idempotencia por id en import_legacy_evolution_json, inflando evolution.lance (904 vers. / 48.43 MB).

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
