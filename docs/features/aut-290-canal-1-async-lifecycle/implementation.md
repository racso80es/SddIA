---
feature_name: aut-290-canal-1-async-lifecycle
created: "2026-12-18"
updated: "2026-12-18"
process: feature
purpose: Materialización Tekton — Canal 1 Async status/resume/cancel por execution_id (AUT-290)
branch_name: feat/aut-290-canal-1-async-lifecycle
persist_ref: docs/features/aut-290-canal-1-async-lifecycle
tracker_ref: AUT-290
document_id: AUT-290
execution_id: "180e9db9-e714-43ff-a02a-556c63f7f58a"
anchor_sha: "432a194e"
agent: tekton
phase: execution
status: executed
verdict: ok
norm_ref: features-documentation-pattern
---

# Implementación — aut-290-canal-1-async-lifecycle (`AUT-290`)

Superficie: `SddIA/engine/execute-process` + `SddIA/tools/sddia-qa` + `.gitignore` (lock/tmp índice). **0** cambios en `sddia-io` ni `Cargo.toml`.

## Genoma tocado

| Artefacto | Cambio |
|-----------|--------|
| `.gitignore` | Ignora `.SddIA/state/active-executions.lock` y `.SddIA/state/active-executions.*.tmp` |
| `execution_registry.rs` | `validate_execution_id`, `flock` + tmp único, lookup `.get(eid)`, `pid`/`pgid`/`async`/`cancelled_at`, `update_active_execution_fields`; lock `OpenOptions::truncate(false)` |
| `cli_async.rs` | `--async`, `--resume-execution`, `--cancel-execution` |
| `process_signals.rs` | `terminate_process_group` |
| `agent_runtime.rs` | Delega a `terminate_process_group` (`KILL_GRACE_MS` sin conversión redundante) |
| `executor.rs` | `flush_active` preserva metadatos y respeta `cancelled` |
| `execute-process/main.rs`, `mod.rs` | Dispatch lifecycle CLI |
| `execution_status.rs` | Subcomando `execution-status` fail-closed DA-2 |
| `runtime_concurrency_status.rs` | `sanitize_value` → `pub(crate)` |
| `capabilities_manifest.rs` | Slug `execution-status` (45), `F_EXECUTION_STATUS`, `qa_io_contracts_ssot` |
| `sddia-qa/main.rs`, `lib.rs` | Registro subcomando |

## Vacunas `aut290_*` (Paso 2)

- **execute-process:** 7 passed — bounds id, budget nombres, concurrencia upsert, lookup `.get`, exclusión `--async`/`--detach`, resume ilegal `running`, cancel idempotente `cancelled`.
- **sddia-qa:** 4 passed — lifecycle flags, lookup TempDir, NOT_FOUND TempDir, contrato `io` id.

## Oráculos

Ver `oracle-green.log`: KA-TOR-01 `41/41` `stale_count:0`; F5 `45` slugs; `execution-status` rc=0 sobre EXEC; `gate-eda-unit-no-real-backend` verdadero. Suite `--lib` completa `sddia-qa` verde; suite `--lib` `execute-process` con 6 fallos en tests `forge_pbi`/`forge_hu` por entorno Linear (fuera de alcance AUT-290).