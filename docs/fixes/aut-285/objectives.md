---
feature_name: aut-285
created: "2026-12-18"
process: bug-fix
branch_name: fix/aut-285
persist_ref: docs/fixes/aut-285
pbi_ref: AUT-285
execution_id: "acb0e7cb-6ba9-41e5-b28a-36c07f6aba03"
---

# Objetivos — aut-285

## Misión

En refine-item, LockedEvidence::all_tokens (dor.rs:25-36) concatena familias sin deduplicación global y format_locked_evidence_section/materialize_refined_body (dor.rs:111-142, symbol_re en dor.rs:53-54) aplanan ## Evidencia técnica (locked) sin backticks, partiendo rangos de línea, duplicando tokens e inyectando palabras genéricas; además run.rs:612-613 persiste item.refined.md sin frontmatter YA

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
