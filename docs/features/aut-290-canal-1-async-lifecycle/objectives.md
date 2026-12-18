---
feature_name: aut-290-canal-1-async-lifecycle
created: "2026-12-18"
updated: "2026-12-18"
process: feature
branch_name: feat/aut-290-canal-1-async-lifecycle
persist_ref: docs/features/aut-290-canal-1-async-lifecycle
pbi_ref: AUT-290
tracker_ref: AUT-290
execution_id: "180e9db9-e714-43ff-a02a-556c63f7f58a"
---

# Objetivos — aut-290-canal-1-async-lifecycle (`AUT-290`)

## Misión

Canal 1 Async: despacho no bloqueante (`execute-process --async`) con bootstrap atómico del índice (`pid`/`pgid` antes del ACK), lectura fail-closed (`sddia-qa execution-status`), reanudación (`--resume-execution`) y cancelación (`--cancel-execution`) por `execution_id`, sin mutar `sddia-io` ni abrir HTTP/SSE.

## Objetivos (desde `spec.md` / laudos L-ASYNC…L-NON-GOALS)

| ID | Objetivo |
|----|----------|
| O1 | Boot async no bloqueante con upsert fail-closed del ledger antes del return JSON |
| O2 | `execution-status` RO tipado, DA-2, con liveness y banderas `is_terminal` / `resumable` / `cancellable` |
| O3 | Resume solo desde `awaiting_agents` \| `interrupted` + hidratación AUT-279 |
| O4 | Cancel idempotente sobre `cancelled`; terminales fail-closed; señales a `-pgid` si vivo |
| O5 | Índice con `flock` + tmp único + lookup `.get(eid)` |
| O6 | F5: slug `execution-status` + flags + `io_contracts` (`45/45` cli_flags) |

## Criterios de aceptación (oráculos mecánicos)

- **AC-1:** tests `aut290_async_boot_*` — orden upsert→ack, `async_inputs.json`, exclusión `--async`/`--detach`
- **AC-2:** tests `aut290_execution_status_*` + CLI `execution-status --json --execution-id`
- **AC-3:** tests `aut290_resume_*` — estados reanudables y fail-closed en otros
- **AC-4:** tests `aut290_cancel_*` — cadena señales, ledger `cancelled`, idempotencia
- **AC-5:** tests `aut290_registry_concurrency_*` — lock/tmp único, JSON válido
- **AC-6:** tests `aut290_manifest_*` + `capabilities-manifest --json`
- **AC-7:** `run-cargo-test` `aut290_*`, suites `--lib`, `verify-compiled-capsules`, `gate-eda-unit-no-real-backend`

## Nota `clarify.md`

Preguntas de diseño cerradas en laudos bloqueados (`L-ASYNC`…`L-NON-GOALS`); no hay preguntas abiertas en stub local — la proyección MCP de `clarify.md` quedó absorbida en `spec.md` en fase `design`.

## Fuera de alcance

HTTP/SSE, `kalma2-bridge`, eliminar `--detach`, refactor `ProcessExecutionStatusDto`, semillas bajo `docs/todos/`.