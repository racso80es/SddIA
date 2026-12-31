---
feature_name: aut-368
process: bug-fix
phase: execution
agent: tekton
execution_id: "6efce64e-c991-4c2b-9f34-52bf6bcbb75f"
persist_ref: docs/fixes/aut-368
pbi_ref: AUT-368
as_of: "2026-12-31T14:48:31Z"
---

# Implementation — AUT-368

## Cambios materializados

| Área | Archivo | Cambio |
|------|---------|--------|
| Motor | `SddIA/engine/execute-process/src/engine/workspace.rs` | `state.as_of_utc` vía `or_insert_with` en `bootstrap_workspace` (RFC3339 UTC, idempotente en resume). Test `aut368_as_of_utc_idempotent_on_bootstrap`. |
| Motor | `SddIA/engine/execute-process/src/engine/phase_invocation_stdio.rs` | Marcador `or_workspace_file` + `read_workspace_artifact`; `build_from_stdin_spec(repo, …)`; tests inline migrados fuera del crate `src/`. |
| Tests | `SddIA/engine/execute-process/tests/phase_invocation_stdio.rs` | Migración de tests + AC-3…AC-6 (procesos reales, workspace, precedencia, errores). |
| Proceso | `SddIA/process/wave-zero-probe.md` | Snapshot/persist con `from_process_state: as_of_utc`; encadenado Fase 2→3; intent Argos; `hash_signature` recalculado. |
| Proceso | `SddIA/process/system-deep-audit.md` | Idem wave-zero-probe. |

## Comportamiento

1. **as_of:** deja de ser literal `1970-01-01T00:00:00Z`; el orquestador fija `as_of_utc` una vez por ejecución y las invocaciones lo resuelven con `stdin_spec`.
2. **Encadenado:** `payload` / `narrative_md` usan `{ from_process_input, or_workspace_file }`; input explícito gana; ausencia de fichero → `PHASE2_ARTIFACT_MISSING`.
3. **P7:** tests inline (~93 LOC) movidos a `tests/`; presupuesto verificado con `aut354_ac3_p7_line_budget` en verde.

## Hash de procesos

- `wave-zero-probe`: `sha256:37966579139661aa…` (vía `sddia-qa recalc-process-hash-signatures --write`).
- `system-deep-audit`: `sha256:5df150cfe330b481…`.

## Pendiente operativo

- Commit en rama `fix/aut-368` exclusivamente vía **skill:git-manager** (no ejecutado en esta fase).
