---
feature_name: aut-330
created: "2026-12-22"
process: bug-fix
branch_name: fix/aut-330
persist_ref: docs/fixes/aut-330
pbi_ref: AUT-330
execution_id: "44115f41-caee-4dc3-b1f1-9602f41550ca"
---

# Objetivos — aut-330

## Misión

[FIX] sddia-qa execution-status: alinear lifecycle.resumable e is_terminal en estado blocked con cli_async.rs — sddia-qa execution-status --execution-id <id> --json devuelve lifecycle.is_terminal: true y lifecycle.resumable: false cuando la ejecución está en estado blocked. Eso contradice el motor --resume-execution, que sí reanuda desde blocked.

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
