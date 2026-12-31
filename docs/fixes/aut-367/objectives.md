---
feature_name: aut-367
created: "2026-12-31"
process: bug-fix
branch_name: fix/aut-367
persist_ref: docs/fixes/aut-367
pbi_ref: AUT-367
execution_id: "167054cd-255e-45f7-8616-1685f1b130e3"
---

# Objetivos — aut-367

## Misión

Doble defecto C3 en execute-process que mantiene useful_hit_rate=0.0 pese a gemini-embedding-001 @ 384: (1) resolve_source_uri en bounded_agent_memory.rs cae a store_key en lugar de priorizar payload[source_uri]->payload[identity] (ruta relativa valida docs/|SddIA/|.SddIA/) y memory_query_seed_from_inputs devuelve None sin refined_requirements/bug_summary/refactor_goal; (2) project_passive_coactiv

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
