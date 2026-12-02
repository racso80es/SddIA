---
feature_name: man-59-capsule-json-io-v2-defaults
created: "2026-12-01"
process: refactorization
branch_name: refactor/man-59-capsule-json-io-v2-defaults
persist_ref: docs/refactor/man-59-capsule-json-io-v2-defaults
tracker_ref: MAN-59
execution_id: "90309f92-8b45-42f4-bcbf-f5bc046d0275"
norm_ref: features-documentation-pattern
---

# Objetivos — man-59-capsule-json-io-v2-defaults

## Misión

Erradicar la recurrencia operativa de `INPUT_VALIDATION` (defaults incompletos en `execute-process`) y de `LINEAR_TRANSPORT` inducido por listados/I/O no acotados: unificar envelopes `capsule-json-io` v2 sobre `sddia-io`, aplicar defaults deterministas en el orquestador, fijar `list_issues.first ≤ 20` en `linear-tracker-adapter`, y acotar `--seal-capsules` al diff activo de la rama.

## Alcance

- Homologar I/O JSON de las superficies del refactor a helpers `sddia-io` (`capsule-json-io` v2.0 / fail-fast TTY).
- Defaults deterministas previos a `validate_process_inputs` para claves derivables del contexto de ejecución/workspace-init.
- Techo duro `first ≤ 20` en `list_issues` (default 20).
- `--seal-capsules` sin `names`: solo cápsulas tocadas por el diff activo; escape hatch `names` explícito.

### Fuera de alcance

- Reabrir MAN-57 / MAN-58.
- Migración masiva de cápsulas ajenas al AC.
- Reescritura amplia de taxonomía de errores Linear.
- Semillas bajo `docs/todos/` por Tekton/Argos/Mayeuta.

## Criterios de aceptación

- **AC-1 (`K-IO`):** Las superficies del alcance leen/emiten JSON vía `sddia-io` conforme a `capsule-json-io` v2 (TTY fail-fast; sin parser ad hoc divergente).
  - **Oráculo:** tests de `sddia-io` + invocación cápsula/tool del alcance con TTY sin alternativa → `success: false` &lt; 50 ms; pipe/`--request-file` OK.
- **AC-2 (`K-DEF`):** Un proceso del alcance con inputs mínimos (claves derivables omitidas) **no** falla con `code=INPUT_VALIDATION`; el runtime completa defaults deterministas.
  - **Oráculo:** test unitario/integración de `validate_process_inputs` / arranque orquestador: omitir `persist_ref`/`branch_name` (u otras del mapa D-DEF) → éxito de validación o error distinto no-`INPUT_VALIDATION` por causa real.
- **AC-3 (`K-PAGE`):** `list_issues` envía a GraphQL `first ≤ 20` aunque el request pida más.
  - **Oráculo:** test en `linear-tracker-adapter`: request `first: 100` → variable GraphQL `first == 20`; default sin `first` → 20.
- **AC-4 (`K-SEAL`):** `--seal-capsules` sin `names` no sella el inventario completo; solo nombres derivados del diff activo (o conjunto vacío).
  - **Oráculo:** fixture con diff que toca 1 crate de cápsula → `sealed` contiene solo ese nombre; fixture sin touch de cápsulas → `count_ok=0` y cero parches de genome ajenos.
- **AC-5 (`K-DOC`):** `clarify.md` + `objectives.md` bajo `persist_ref` con frontmatter `features-documentation-pattern`; sin artefactos `.json` paralelos de fase.
  - **Oráculo:** presencia de ambos `.md` con frontmatter mínimo; ausencia de `clarify.json`/`objectives.json`.

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Documentación de fase: un `.md` por acción con frontmatter (`features-documentation-pattern`).
- Materialización de artefactos del piloto solo vía MCP `sddia-workspace-server`.
- KM / `docs/todos/`: solo `agent:cumulo` o evento `Kaizen_Alert_Required`.
- Jerarquía: Acción → Agente → Skill → Tools.
