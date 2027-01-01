---
feature_name: aut-381
created: "2027-01-01"
process: bug-fix
branch_name: fix/aut-381
persist_ref: docs/fixes/aut-381
pbi_ref: AUT-381
execution_id: "cd5623c5-0b37-465b-ba6f-76cb2309fd8e"
---

# Objetivos — aut-381

## Misión

Catch-22 CRITERIA_EXTRACTION_EMPTY: con tracker_ref y bug_summary breve, hydrate_refined_body cortocircuita antes de fetch_issue; extract_criteria falla en wire_objectives_relative sin rollback de rama efímera ni docs/audits/<PBI>.md.

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.

## Criterios (v2)

| id | nombre | estado |
|----|--------|--------|
| AC-1 | `bug-fix` bajo Persistencia v2 con `tracker_ref` + `bug_summary` breve sin `AC-*`/`Criterio de cierre` hidrata el cuerpo SSOT desde Linear (`fetch_issue`) y sup | open |
| AC-2 | Un fallo en `wire_objectives_relative` (`L939`) o en cualquier inicialización posterior al alta de rama/peaje ejecuta rollback seguro: vuelve a la rama previa,  | open |
| AC-3 | `aut237_bug_summary_required_on_fresh_start` y tests de regresión (`--lib` / integración en `execute-process/tests/`) en verde; Barrera P7 intacta (`0` cambios  | open |
