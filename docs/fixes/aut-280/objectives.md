---
feature_name: aut-280
created: "2026-12-17"
process: bug-fix
branch_name: fix/aut-280
persist_ref: docs/fixes/aut-280
pbi_ref: AUT-280
execution_id: "37b84620-1d25-463b-b937-10fc3526c3de"
---

# Objetivos — aut-280

## Misión

execute-process: restringir scan_ac_matrix_body en SddIA/engine/execute-process/src/engine/apto_coherence.rs (L918-L935, L927) a la columna de estado/veredicto (Resultado/Estado/Veredicto/Status) para evitar falsos positivos DOC_COHERENCE / FRICTION_AC_PARTIAL cuando celdas descriptivas comienzan con NO_APTO/FAIL/PARCIAL/ABIERTO/PENDIENTE teniendo Resultado APTO; mantener fallback fail-closed y te

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
