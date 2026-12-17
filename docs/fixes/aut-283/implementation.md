---
feature_name: aut-283
created: "2026-12-17"
process: bug-fix
phase: execution
branch_name: fix/aut-283
persist_ref: docs/fixes/aut-283
tracker_ref: AUT-283
execution_id: "b4f6e0dd-3eac-4fee-a587-0502c2d6955a"
agent: tekton
status: implemented
norm_ref: features-documentation-pattern
related:
  - AUT-235
  - AUT-65
  - AUT-75
  - AUT-265
---

# Implementation — AUT-283: hidratar `pbi_ref` y cuerpo en `workspace_init`

## Resumen

`workspace_init::run` hidrata la ancla y el cuerpo antes de `objectives.md` cuando `feature` llega con `item_ref` o `tracker_ref` y sin cuerpo explícito. El cuerpo explícito sigue ganando. Si el markdown local no existe, la misión genérica se conserva y la fase no falla.

## Superficies

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/workspace_init.rs` | `hydrate_pbi_ref`, `hydrate_refined_body`, vista `peaje_inputs`; vacunas `aut283_*` |
| `SddIA/engine/execute-process/src/engine/llm_interaction_audit.rs` | `resolve_tracker_ref` incluye `item_ref` |
| `SddIA/engine/execute-process/src/engine/tracker_pbi_meta.rs` | `resolve_tracker_ref_for_lifecycle` incluye `item_ref` |
| `docs/fixes/aut-283/` | `oracle-red.log`, `oracle-green.log`, este doc, `execution.md` |

## Decisiones

- D2: `pbi_body` → `refined_requirements` → `refactor_goal` → `bug_summary` → `description` ganan sobre el fichero.
- D3: `pbi_ref` explícito gana; si no, `item_ref` → `tracker_ref` → `issue_ref`.
- D4: ruta `.md` vía `load_pbi_body`; issue opaco vía `resolve_markdown_by_tracker_ref`. Fail-soft.
- D5: clone local con `pbi_ref` y `tracker_ref` opaco para dirty-gate y `lifecycle_forge_started`.
- L770–L783 sin cambio de forma: consumen `refined` y `pbi_ref_meta` ya hidratados. Macro real `format!("{process_label} {task_name}")`.

## Fuera de este diff

`sddia-io` no se modifica. Sin fetch remoto de tracker.
