---
feature_name: aut-309
created: "2026-12-20"
process: bug-fix
branch_name: fix/aut-309
persist_ref: docs/fixes/aut-309
pbi_ref: AUT-309
execution_id: "94b53626-3aaf-47a1-9066-e834df13740c"
---

# Objetivos — aut-309

## Misión

Falso positivo EVIDENCE_EROSION_DETECTED en refine-item: run.rs L387/L425 extrae locked_evidence solo de body tras separar frontmatter con parse_properties, omitiendo depends_on y tracker_ref propio, mientras dor.rs L92-L116 (assert_evidence_preserved) audita regex de tracker refs sobre todo refined_body (incluida ## Dependencias). Al citar AUT-303 y AUT-304 declarados en depends_on del frontmatte

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
