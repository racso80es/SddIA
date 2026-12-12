---
feature_name: aut-230-signal-pgid-telemetry-foreground
created: "2026-12-12"
process: bug-fix
branch_name: fix/aut-230-signal-pgid-telemetry-foreground
persist_ref: docs/fixes/aut-230-signal-pgid-telemetry-foreground
execution_id: "376083b3-72e6-4548-b26a-6aa9e76fdf83"
---

# Objetivos — aut-230-signal-pgid-telemetry-foreground

## Misión

AUT-230 — [FIX] execute-process: manejo async-signal-safe SIGINT/SIGTERM, kill -pgid, volcado telemetría --foreground y timeouts MCP/stdin

Cuando `execute-process` ejecuta `feature` o `bug-fix` en `--foreground` y se cancela externamente (`SIGINT`/`SIGTERM`), el proceso muere de inmediato sin: 1. Matar el grupo de procesos hijo aislado mediante `libc::setpgid(0, 0)` (`SddIA/engine/execute-process/src/engine/agent_runtime.rs:L1052`), dejando subárboles zombi (`cursor-agent` + `sddia-workspace-server`) mutando el worktree. 2. Persistir

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
