---
feature_name: aut-382
created: "2027-01-01"
process: bug-fix
branch_name: fix/aut-382-close-objectives-on-validacion-apto
persist_ref: docs/fixes/aut-382
pbi_ref: AUT-382
execution_id: "698fbe99-6043-4ead-b7c6-b9c57688bce0"
---

# Objetivos — aut-382

## Misión

DEUDA V2 #3: al materializar validacion en V2, si global=apto, cerrar criteria en objectives via close_objectives_criteria_from_validacion (idempotente, fail-closed en no_apto).

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.

## Criterios (v2)

| id | nombre | estado |
|----|--------|--------|
| AC-1 | Al materializar el slot `validacion` en modo `ExpedienteCensus::V2` con veredicto `APTO` (`ValidationApto`), `sw-cycle-persist` invoca automáticamente `close_ob | open |
| AC-2 | Si el veredicto materializado es `NO_APTO`, `close_objectives_criteria_from_validacion` no cierra ningún criterio en `objectives.json` (los `AC-*` permanecen `O | open |
| AC-3 | La invocación es estrictamente idempotente: ante criterios `AC-*` ya cerrados, retorna `Ok(0)` sin mutar el expediente ni producir errores. | open |
| AC-4 | La ejecución en rutas `bug-fix` / `feature` bajo Persistencia V2 es fail-closed (propaga error explícito ante fallo de persistencia/esquema o ausencia de `objec | open |
| AC-5 | Los tests unitarios `--lib` en `sw-cycle-persist` (`cargo test -p sw-cycle-persist --lib`) cubren los tres escenarios (cierre `APTO`, idempotencia en `AC-*` ya  | open |
| AC-6 | Se respetan íntegramente la Barrera P7 (`0` cambios en `SddIA/sddia-core/`, `0 B` en `SddIA/sddia-io/`, `0` handlers ni dependencias nuevas en `SddIA/engine/exe | open |
