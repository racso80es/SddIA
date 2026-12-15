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
phases_closed:
  - t0-baseline-red
  - t1-aut234-tempdir
  - t2-aut235-env-raii
  - t3-verify-close
verdict: ok
status: forge-complete
items_applied:
  - t0-baseline-red
  - t1-aut234-tempdir
  - t2-aut235-env-raii
  - t3-verify-close
---

# Execution — AUT-258

## phases_closed

`t0-baseline-red`, `t1-aut234-tempdir`, `t2-aut235-env-raii`, `t3-verify-close`

## Oráculos

### T0 — baseline red

Evidencia en `oracle-red.log`: el filtro `aut234_kalma2_prosthesis_mock_agent_phase_ok` pasaba el assert y dejaba sucio `docs/features/aut-234-kaizen-cursor-runtime-popen-stream/validacion.md`. El filtro `aut235` pasaba 3 tests con restore manual.

### T1 / T2 — focos

`aut234_kalma2_prosthesis_mock_agent_phase_ok` corre contra un TempDir con symlink `SddIA/` y `persist_ref` sintético. `LabSkipGitEnvGuard` serializa `SDDIA_LAB_SKIP_GIT` en todo `workspace_init.rs`.

### T3 — suite `--lib` paralela

Dos corridas consecutivas, sin `--test-threads=1`, tras `cargo build --release -p execute-process -p sddia-qa` y `--seal-capsules`:

| Corrida | Resultado |
|---------|-----------|
| 1 | ok. 1248 passed; 0 failed; 1 ignored |
| 2 | ok. 1248 passed; 0 failed; 1 ignored |

`git status --porcelain` posterior no lista `docs/features/aut-234-kaizen-cursor-runtime-popen-stream/validacion.md`.

`KA-TOR-01`: `binary_count` 41, `crate_count` 41, `stale_count` 0, `missing_count` 0, `success` true.
