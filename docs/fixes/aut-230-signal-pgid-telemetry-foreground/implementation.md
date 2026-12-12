---
feature_name: aut-230-signal-pgid-telemetry-foreground
created: "2026-12-12"
process: bug-fix
phase: execution
branch_name: fix/aut-230-signal-pgid-telemetry-foreground
persist_ref: docs/fixes/aut-230-signal-pgid-telemetry-foreground
tracker_ref: AUT-230
document_id: PBI-FIX-SIGNAL-PGID-TELEMETRY-FOREGROUND
execution_id: "376083b3-72e6-4548-b26a-6aa9e76fdf83"
agent: tekton
---

# Implementation — AUT-230

Sin genoma nuevo. Sin crates nuevos (`libc` ya en `Cargo.toml`). Prefijo vacunas: `aut230_*`.

## L1 — `process_signals`

Archivo nuevo: `SddIA/engine/execute-process/src/engine/process_signals.rs`

| API | Rol |
|-----|-----|
| `INTERRUPTED: AtomicBool` + `LAST_SIGNUM: AtomicI32` | Estado cooperativo |
| `install_process_signal_handlers()` | Unix: `sigaction` SIGINT+SIGTERM; non-Unix no-op |
| `process_interrupted()` / `take_interrupt_signum()` | Sondeo / diagnóstico |
| `test_set_interrupted` / `test_reset_interrupt` | Solo `#[cfg(test)]` |

Handler `extern "C"`: únicamente `store` SeqCst (L-SIGSAFE). Cableado en `main.rs::run_main` tras rama forge, antes de `run_process` (L-INSTALL). `pub mod process_signals` en `engine/mod.rs`.

## L2 — Wait cooperativo + kill PGID

En `agent_runtime.rs`:

- `WaitChildOutcome::{Completed, Timeout, Interrupted, WaitError}`
- `wait_child_with_timeout`: poll 50 ms (L-POLL); ante bandera → `kill_process_group` + reap acotado → `Interrupted`
- `ERR_PROCESS_INTERRUPTED = "PROCESS_INTERRUPTED"`
- `execute_cli_subcommand`: mapea Interrupted → `status: "interrupted"` + código; Timeout → `PROVIDER_TIMEOUT`

## L3 — Timeouts I/O

### L3a — `smoke_mcp_stdio_server`

- `spawn_with_pgid` (`setpgid(0,0)` Unix)
- Presupuesto **total** del ciclo initialize: default **5000 ms**, override `SDDIA_MCP_SMOKE_TIMEOUT_MS` (u64>0; 0/vacío → default) — L-MCP-BUDGET
- Escritura + wait comparten el mismo deadline residual; sin `wait_with_output()` bloqueante
- Timeout/interrupción/error stdin → kill `-pgid` + reap

### L3b — stdin CLI

- `write_all_with_timeout` en hilo + `recv_timeout` 50 ms
- Presupuesto `min(30_000 ms, timeout_secs * 1000)` — L-STDIN-BUDGET
- Timeout → `PROVIDER_TIMEOUT` + kill; señal → `PROCESS_INTERRUPTED` + kill

## L4 — Volcado terminal

`executor.rs`:

- Entre fases / tras fase agente: si `process_interrupted` o status `interrupted` → marcar causal, cola `skipped` + `reason: process_interrupted` (L-SKIP-TAIL)
- `flush_active(..., "interrupted"|"failed"|…)` — nunca dejar `running` tras corte
- Orden terminal intacto: `phase_reports` → `aggregate_execution_terminal` → `thermodynamic::run` → `try_persist_execution_report` → `exit_code != 0`

`phase_terminal.rs`:

- `first_causal_failure`: `status ∈ {failed, blocked, interrupted}` (sin `fail_soft`)
- Doc-comment actualizado; mensaje tipado si `PROCESS_INTERRUPTED`

## L5 — Vacunas `--lib`

| ID | Test | Módulo |
|----|------|--------|
| T-SIG-1 | `aut230_sig1_wait_interrupted_on_atomic_flag` | `agent_runtime` |
| T-SIG-2 | `aut230_sig2_timeout_without_interrupt_flag` | `agent_runtime` |
| T-SIG-3 | `aut230_sig3_interrupt_reaps_child_group` | `agent_runtime` |
| T-MCP-1 | `aut230_mcp1_smoke_blocks_then_times_out` | `agent_runtime` |
| T-STDIN-1 | `aut230_stdin1_write_timeout_kills_group` | `agent_runtime` |
| T-PT-1 | `aut230_pt1_interrupted_is_causal_hard_fail` | `phase_terminal` |
| T-EX-1 | `aut230_ex1_interrupt_marks_tail_skipped_and_fails_terminal` | `executor` |
| (extra) | `aut230_process_signals_flag_and_signum` | `process_signals` |

Harness: inyección de átomo / hijo dedicado; **no** `kill(getpid(), SIGINT)` (L-TEST-HARNESS).

## Superficies tocadas

- `SddIA/engine/execute-process/src/engine/process_signals.rs` (nuevo)
- `SddIA/engine/execute-process/src/engine/mod.rs`
- `SddIA/engine/execute-process/src/main.rs`
- `SddIA/engine/execute-process/src/engine/agent_runtime.rs`
- `SddIA/engine/execute-process/src/engine/executor.rs`
- `SddIA/engine/execute-process/src/engine/phase_terminal.rs`
