---
feature_name: aut-286
created: "2026-12-19"
process: bug-fix
phase: execution
branch_name: fix/aut-286
persist_ref: docs/fixes/aut-286
pbi_ref: AUT-286
execution_id: "6333bdb3-81e9-4212-a6a1-81fa0a3be811"
agent: tekton
status: implemented
---

# Implementation — AUT-286

## Cambio

Touchpoint único: `SddIA/engine/execute-process/src/engine/workspace_init.rs`.

### `hydrate_refined_body`

- Firma ampliada con `process_name: &str` (D5) para la cápsula `tracker_lifecycle_port::invoke`.
- Precedencia (D2):
  1. cuerpo explícito (`explicit_refined_body`);
  2. ancla ruta → `load_pbi_body`;
  3. opaco → FS `resolve_markdown_by_tracker_ref` (gana si hay texto no vacío);
  4. **nuevo** si el cuerpo sigue vacío y `resolve_target` = `LifecycleTarget::Remote` → `fetch_issue` y `description` trim no vacío.
- Fail-soft (D4): `Err` de resolve/invoke, target no remoto, o description vacía → `String::new()` (misión genérica).
- Canal remoto exclusivo: `tracker_lifecycle_port` (AC-5). `project_slug` se pasa si viene en inputs; el puerto (AUT-294) inyecta `project_id`.

### Cableado en `run`

```text
hydrate_refined_body(repo, inputs, pbi_ref_owned.as_deref(), process_name)
```

`distill_mission` / peaje / `hydrate_pbi_ref` sin cambio semántico.

## Vacunas `aut286_*`

| Test | Cubre |
|------|-------|
| `aut286_hydrate_from_linear_fetch` | O-1 / AC-1 Solo-Linear |
| `aut286_explicit_refined_wins_over_remote` | O-2 / AC-2 |
| `aut286_local_markdown_wins_over_remote` | O-3 / AC-3 |
| `aut286_remote_miss_fail_soft` | O-4 + O-5 / AC-4 (`MISSING-1` → Err lab; Unconfigured) |

Lab: `ParallelLabGuard` → `LabOutboundEnvGuard` → `LabSkipGitEnvGuard`; `create_issue` de fixture con proceso `tracker-stamp`; sin `SDDIA_LAB_RESET_STORE=1` en el padre (evita wipe entre invocaciones de cápsula).

## Fuera de alcance (respetado)

- Sin `plan.md`, sin mutación de `tracker_lifecycle_port` / `refine_item`, sin réplica local del issue, sin KM/`docs/todos/`.
