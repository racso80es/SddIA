---
feature_name: aut-233-process-guard-live-watchdog-proc
created: "2026-12-12"
process: bug-fix
branch_name: fix/aut-233-process-guard-live-watchdog-proc
persist_ref: docs/fixes/aut-233-process-guard-live-watchdog-proc
execution_id: "4410d243-fb43-411b-9054-cc8dde57554b"
---

# Objetivos — aut-233-process-guard-live-watchdog-proc

## Misión

AUT-233 — [FIX] sddia-process-guard/executor: watchdog vivo con sonda /proc en adaptador y corrección de falsa fractura >= 300 s. La integración de sddia-process-guard en execute-process es síncrona y ciega durante execute_phase: sin hilo watchdog vivo (heartbeat.json congelado con active_children_pids: [] e io_bytes_delta: 0), build_productive_guard inyecta EmptyProcessTreeProbe y SessionEventSink solo-RAM, y si una fase legítima tarda >= 300 s (silence_threshold_secs) executor.rs fractura falsamente con ProcessStalled post-retorno y retorna temprano saltándose thermodynamic::run y try_persist_execution_report.

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
