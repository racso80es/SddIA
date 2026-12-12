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
status: implemented
---

# Implementation — AUT-233 process-guard watchdog vivo + sonda /proc

## Resumen

Integración productiva de `sddia-process-guard` en `execute-process` deja de ser ciega durante `execute_phase`:

1. Sonda Linux `/proc` (`LinuxProcTreeProbe`) + `ActiveChildRegistry` (PGID).
2. Watchdog periódico (`execute_phase_with_live_watchdog` / `run_with_live_watchdog`).
3. L-NOFIRE-SUCCESS post-fase (`renew_after_phase_success`).
4. `EdaGuardEventSink` publica `Process_Fractured` real; fractura siempre paga peaje + `execution_report`.
5. `request_cooperative_cancel()` + registro PGID en `agent_runtime` (AUT-230).

Crate `sddia-process-guard` sin `/proc` (AC-1).

## Superficies tocadas

| Archivo | Cambio |
|---------|--------|
| `execution_guard/child_registry.rs` | `ActiveChildRegistry` + singleton compartido |
| `execution_guard/adapters/proc_tree.rs` | `LinuxProcTreeProbe` (Unix) + `EmptyProcessTreeProbe` fallback |
| `execution_guard/adapters/event_sink.rs` | `EdaGuardEventSink` (stamp + `publish_ecst`) + `SessionEventSink` harness |
| `execution_guard/composition.rs` | Cableo productivo Linux + `SDDIA_HEARTBEAT_INTERVAL_SECS` |
| `execution_guard/hooks.rs` | Watchdog helper, renew success, heartbeat interval |
| `execution_guard/aut233_vaccines.rs` | Vacunas `aut233_*` (T-PROC/WD/NOFIRE/CANCEL/EVENT) |
| `execution_guard/mod.rs` | Export `child_registry` + vaccines |
| `process_signals.rs` | `request_cooperative_cancel()` productivo |
| `agent_runtime.rs` | `register_active_child_pgid` / `ActivePgidGuard` post-spawn |
| `executor.rs` | Wrap live watchdog; nofire; `finalize_process_fracture_envelope` (T-TEL-1) |

## Decisiones de forja

- Registry global `OnceLock` (agent_runtime no recibe sesión de guard).
- Watchdog productivo: `thread::scope` + `recv_timeout` (guard en hilo orquestador; D4).
- Primer sample `/proc` en `tree_is_inert` no declara stall (`seeded=false` → no inerte).
- `/proc/.../io` ilegible → 0 bytes (sin panic; L1).

## Vacunas

| ID | Ubicación |
|----|-----------|
| T-PROC-1/2 | `aut233_vaccines.rs` (`#[cfg(unix)]`) |
| T-WD-1, T-NOFIRE-1/2, T-CANCEL-1, T-EVENT-1 | `aut233_vaccines.rs` |
| T-TEL-1 | `executor.rs` tests `aut233_tel_1_*` |
