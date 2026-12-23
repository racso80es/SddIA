---
feature_name: aut-335
created: "2026-12-23"
process: bug-fix
branch_name: fix/aut-335
persist_ref: docs/fixes/aut-335
pbi_ref: AUT-335
execution_id: "e8730eb9-668c-4abb-9f2b-755317e87b9f"
---

# Objetivos — aut-335

## Misión

cli_detach.rs y residual_runner.rs no invocan upsert_active_execution en active-executions.json (referencia: cli_async.rs L481-495), provocando que F1 sddia-qa execution-status devuelva NOT_FOUND sobre ejecuciones cli-detach y residual_runner (especialmente pull-request-review).

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
