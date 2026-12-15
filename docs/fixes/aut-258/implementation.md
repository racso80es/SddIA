---
feature_name: aut-258
created: "2026-12-15"
process: bug-fix
phase: Ejecución
agent: tekton
branch_name: fix/aut-258
persist_ref: docs/fixes/aut-258
tracker_ref: AUT-258
document_id: PBI-CORE-LIB-TEST-ISOLATION-AUT234-AUT235
execution_id: "f922bb23-bd02-4eb4-a765-c10c8bb31329"
status: implemented
---

# Implementation — AUT-258

## Laudo técnico

### Foco 1 — `aut234_kalma2_prosthesis_mock_agent_phase_ok`

- **Antes:** `repo = find_repo_root_for_tests()` + `persist_ref` real `docs/features/aut-234-…` → `reconcile_persist_execution_id_for_reentry` reescribía `validacion.md` (y handoff) del worktree.
- **Después:** `isolated_repo_with_sddia_symlink()` como `repo` (TempDir + symlink `SddIA/`); `persist_ref` sintético `docs/features/_fixture-aut234-mock` con `seed.md`; script `.py` resuelto por path absoluto del árbol real **solo** para el wrapper mock.
- **AC-3:** assert `file_name` del TempDir ≤ 128 B.
- **Anti-fuga:** snapshot byte-igual de `docs/features/aut-234-…/validacion.md` antes/después.
- **Laudo DI:** el mock exige árbol `SddIA/` vía symlink (no TempDir vacío); no se reabre el persist real.

### Foco 2 — `aut235_*` + higiene same-file

- `LabSkipGitEnvGuard` sostiene un `Mutex` de proceso y restaura el valor previo en `Drop`.
- Toda mutación de `SDDIA_LAB_SKIP_GIT` en `workspace_init.rs` pasa por `set` o `clear` de ese guard.
- Carrera colateral del oráculo `--lib`: `CapsuleAnchorEnvGuard` sobre `SDDIA_CAPSULE_ANCHOR` y `IOTA_ENV_LOCK` en los tests que mutaban `SDDIA_LAB_SIMULATE_IOTA` fuera del lock.

## Superficies tocadas

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/eda_port.rs` | `EnvVarGuard` / `LabSkipGitEnvGuard` |
| `SddIA/engine/execute-process/src/engine/agent_runtime.rs` | test `aut234_*` hermético |
| `SddIA/engine/execute-process/src/engine/workspace_init.rs` | mutaciones `SDDIA_LAB_SKIP_GIT` bajo el mismo lock |
| `SddIA/engine/execute-process/src/engine/capsule_paths.rs` | lock de `SDDIA_CAPSULE_ANCHOR` en tests |
| `SddIA/engine/execute-process/src/engine/crypto_broker.rs` | el test de UUID toma el mismo lock |
| `SddIA/engine/execute-process/src/engine/route_domain_core.rs` | tests iota bajo `IOTA_ENV_LOCK` |
| `SddIA/engine/execute-process/src/engine/handlers/tracker_stamp.rs` | `with_lab` toma `IOTA_ENV_LOCK` antes del guard EDA |
| `SddIA/engine/execute-process/src/engine/handlers/tracker_sync_replay.rs` | replay lab toma `IOTA_ENV_LOCK` |
| `docs/fixes/aut-258/` | `oracle-red.log`, este doc, `execution.md` |

## Fuera de alcance (respetado)

- Sin cambios productivos de `reconcile_persist_*` / relativización AUT-235.
- Sin `#[ignore]`, sin `docs/todos/`, sin editar `_agent_handoff.md`.
