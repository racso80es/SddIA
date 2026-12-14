---
feature_name: aut-243-execute-process-lib-test-isolation
created: "2026-12-14"
process: bug-fix
branch_name: fix/aut-243-execute-process-lib-test-isolation
persist_ref: docs/fixes/aut-243-execute-process-lib-test-isolation
execution_id: "cdd6b078-4e43-44a4-af0a-b55ef7c16b9d"
---

# Objetivos — aut-243-execute-process-lib-test-isolation

## Misión

AUT-243 (PBI-CORE-EXECUTE-PROCESS-LIB-TEST-ISOLATION, talla M / HIGIENE): La ejecución paralela de `cargo test -p execute-process --lib` sufre contención intermitente (p. ej. `ac7_branch_pr_full_cycle_with_comments` y `ac_session_writes_daily_rollup`) y ensucia el worktree real (`.SddIA/lab-linear-store.json`, `SddIA/core/eda-coverage.json`, `SddIA/engine/execute-process/docs/fixes/aut-233/ws/exec

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
