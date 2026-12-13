---
feature_name: aut-235-workspace-init-objectives-relative-persist
created: "2026-12-13"
process: bug-fix
phase: execution
branch_name: fix/aut-235-workspace-init-objectives-relative-persist
persist_ref: docs/fixes/aut-235-workspace-init-objectives-relative-persist
tracker_ref: AUT-235
execution_id: "19ee795b-a5d3-4add-a3ab-d396dd16d5be"
agent: tekton
status: forge-complete
phases_closed:
  - id: l1-relativize-persist-ref
    status: done
  - id: l2-vaccines-aut235
    status: done
  - id: l3-docs
    status: done
  - id: oracle-aut235
    status: done
---

# Execution — AUT-235

## L1 — Separar ancla FS vs literal documental

| Ítem | Resultado |
|------|-----------|
| `persist_logical` + `(persist_ref, persist_abs_opt)` | Forjado en `workspace_init::run` |
| Frontmatter / `out.persist_ref` | Relativo a `project_root` (bind) o normalizado (sin bind) |
| FS write con bind | `persist_abs_opt`; residual absoluto sin reintroducir host en strings documentales |

## L2 — Vacunas

| Test | Código |
|------|--------|
| `aut235_persist_ref_relative_with_project_binding` | Añadido (T-BOUND-1) |
| `aut235_persist_ref_relative_without_binding` | Añadido (T-UNBOUND-1) |
| `aut235_persist_ref_absolute_input_relativized_with_binding` | Añadido (T-ABS-IN-1) |

## Oráculo

| Ítem | Resultado |
|------|-----------|
| Comando | `sddia-qa` / `cargo test -p execute-process --lib aut235` |
| Evidencia | `oracle-green.log` — `ok: true`, `exit_code: 0`, **3 passed; 0 failed** |
| Ola 0 rojo hermético | Fix + vacunas co-materializados en el mismo turno; `oracle-red.log` marca captura pre-parche no aislada |

## Archivos forjados

- `SddIA/engine/execute-process/src/engine/workspace_init.rs`
- `docs/fixes/aut-235-workspace-init-objectives-relative-persist/implementation.md`
- `docs/fixes/aut-235-workspace-init-objectives-relative-persist/execution.md`
- `docs/fixes/aut-235-workspace-init-objectives-relative-persist/oracle-green.log`
