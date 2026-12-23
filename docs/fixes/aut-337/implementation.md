---
feature_name: aut-337
created: "2026-12-23"
process: bug-fix
branch_name: fix/aut-337
persist_ref: docs/fixes/aut-337
tracker_ref: AUT-337
execution_id: "5e568fb7-e86c-4a50-bf94-bd00a70b5ce8"
agent: tekton
phase: Ejecución
---

# Implementation — AUT-337

## Cambios

### D1 / D6 — Cascada de slug e hidratación de alias
- `task_slug`: tras `branch_name`, lee slug de `pr_branch`; tras `tracker_ref`, lee `pbi_ref` opaco (`opaque_tracker_id`: trim, sin `/`, sin sufijo `.md`).
- `pbi_ref` con forma path no alimenta el slug.
- Al entrar en `apply_deterministic_process_defaults`, `hydrate_tracker_aliases` copia `pbi_ref` opaco → `tracker_ref` en blanco y viceversa (`set_if_blank`). Path `pbi_ref` se conserva y no se copia.

### D2–D5 / D8 — Rama y persist tipados
- `branch_name` en blanco copia `pr_branch` recortado y conserva el prefijo (`fix/`, `refactor/`, `feat/`, …).
- Si rama y `pr_branch` siguen en blanco y hay slug: síntesis `{default_branch_prefix(label)}/{slug}` (fallback `feat`).
- Canonicalización D8 de `branch_name` ya presente se mantiene; prefijos de trabajo intactos.
- `effective_docs_label`: si el label de proceso es `feature` y la rama de trabajo empieza por `fix/` → `bug-fix`; `refactor/` → `refactorization`.
- `persist_ref` en blanco: `infer_persist_ref_from_branch` si el directorio existe; si no, `resolve_from_branch`; fallback `default_docs_root` con el label efectivo (roots Cúmulo).

### D9 — Vacunas `--lib`
- `aut337_ppr_rama2_pbi_ref_fills_slug_and_fix_branch`
- `aut337_ppr_rama2_tracker_ref_does_not_synthesize_feat`
- `aut337_ppr_rama2_refactor_prefix_preserved`
- `aut337_ppr_rama2_feat_prefix_preserved`
- `aut337_ppr_blank_persist_follows_fix_branch`
- `aut337_ppr_rama1_prefilled_anchors_unchanged`
- `aut337_pbi_ref_path_not_used_as_slug`
- regresión: `ac2_*` y `blank_string_treated_as_missing_for_defaults`

## Touchpoints

| Archivo | Acción |
|---------|--------|
| `SddIA/engine/execute-process/src/core/defaults.rs` | D1–D8 + vacunas `aut337_` |
| `docs/fixes/aut-337/oracle-red.log` | Ola 0 |
| `docs/fixes/aut-337/implementation.md` | bitácora |
| `docs/fixes/aut-337/execution.md` | oráculos y veredicto |

## Conservado

- `resolve_pr_branch`; mapeo EDA Rama 1; `infer_persist_ref_from_branch` (reutilizado, sin duplicar tabla de prefijos)
- `ac2_defaults_*`; `set_if_blank`; DEFAULTABLE de `resolver.rs`; genoma PPR
- cero `docs/todos/`; cero rewrite de `{persist}/_agent_handoff.md`
