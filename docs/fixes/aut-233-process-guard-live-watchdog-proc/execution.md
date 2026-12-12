---
feature_name: aut-233-process-guard-live-watchdog-proc
created: "2026-12-12"
process: bug-fix
phase: execution
branch_name: fix/aut-233-process-guard-live-watchdog-proc
persist_ref: docs/fixes/aut-233-process-guard-live-watchdog-proc
tracker_ref: AUT-233
document_id: PBI-FIX-PROCESS-GUARD-LIVE-WATCHDOG-PROC
execution_id: "4410d243-fb43-411b-9054-cc8dde57554b"
agent: tekton
status: verify-complete
phases_closed:
  - id: t0-baseline-red
    status: done
  - id: t1-proc-probe-registry
    status: done
  - id: t2-live-watchdog
    status: done
  - id: t3-nofire-telemetry
    status: done
  - id: t4-verify-close
    status: done
---

# Execution — AUT-233

## T0 — baseline hermético + oráculos

| Ítem | Resultado |
|------|-----------|
| Tip baseline | `b73042b9` / rama `fix/aut-233-process-guard-live-watchdog-proc` |
| `oracle-red.log` | Materializado (`aut233_*` ausentes pre-forja) |
| `oracle-green.log` | Materializado (suites T4) |

### Rojos preexistentes buffer §3.4 (no atribuibles a AUT-233)

| Test | Resultado (sddia-qa filtrado) |
|------|-------------------------------|
| `engine::done_gate::tests::ac17_git_still_requires_pbi_archived` | **FAILED** |
| `engine::linear_direct_cycle_e2e::tests::ac7_branch_pr_full_cycle_with_comments` | **OK** (esta corrida) |
| `engine::pull_request_review::tests::promote_verdict_after_veredicto_enables_pre_handoff_attestation` | **FAILED** |

## T4 — verify

| Oráculo | Resultado |
|---------|-----------|
| `sddia-process-guard --lib` | 9 passed / 0 failed |
| `execute-process --lib execution_guard::` | 16 passed / 0 failed |
| `execute-process --lib executor::` | 23 passed / 0 failed |
| `execute-process --lib aut233_` | 9 passed / 0 failed |
| build release `-p` (3 crates, `-D warnings`) | OK |
| `--seal-capsules` + KA-TOR-01 | `success=true`, `stale_count=0`, `missing_count=0`, `binary_count==crate_count` |

## Nota AUT-230 / heartbeat

Watchdog productivo (`execute_phase_with_live_watchdog`) emite `pulse_periodic` durante fases largas; primera corrida `bug-fix` resume sin binario parcheado fracturó por `process_stalled` en agente Tekton (~353 s). Reanudación con ELF sellado + evidencia T4 corrige el camino.