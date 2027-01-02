---
feature_name: aut-385
process: bug-fix
phase: execution
agent: tekton
branch_name: fix/aut-385
persist_ref: docs/fixes/aut-385
pbi_ref: AUT-385
execution_id: "9443fb5c-ce4e-4d88-9d1f-7f72e8e373da"
status: implemented
---

# Implementation — AUT-385

## L1 — Cápsula (`capsule_ops.rs`)

Tras `Write` y `PatchState` exitosos sobre `ArtifactSlot::Validacion`, `dispatch` invoca `close_objectives_criteria_from_validacion` con el mismo `fs`, `persist`, `producer.agent` y `producer.execution_id`. El error del helper se propaga (fail-closed). Otros slots no disparan cierre.

## L2 — Extractor (`agent_writers.rs`)

`extract_execution_payload_from_md` usa `operative_table_rows_from_body`:

- Excluye contenido bajo encabezados `## Git` / `## Git …` hasta el siguiente `## `.
- Ignora tablas no operativas (p. ej. `## Oráculos`).
- Proyecta la primera tabla operativa (cabecera Tarea/Fase/Task/Phase o filas con ids tipo `L0`/`T0`).
- Conserva `phases_closed` inline en frontmatter.
- `parse_table_rows` global sin cambios (plan intacto).

## L3 — Tests `aut385_*`

- **Cápsula** (`main.rs`, módulo `aut385_capsule`): Write/Patch APTO cierra AC-1; NO_APTO deja open; idempotencia; Write Objectives no cierra.
- **Lib** (`agent_writers.rs`): Git antes/después de tareas; Oráculos; frontmatter `phases_closed`.

## Superficies tocadas

| Ruta |
|------|
| `SddIA/tools/sw-cycle-persist/src/capsule_ops.rs` |
| `SddIA/tools/sw-cycle-persist/src/main.rs` |
| `SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/agent_writers.rs` |

## Fuera de alcance respetado

`epoch_intercept.rs`, `execute-process/src`, `sddia-core/`, `objectives_close.rs`, `docs/todos/**`.
