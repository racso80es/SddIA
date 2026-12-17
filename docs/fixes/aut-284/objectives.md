---
feature_name: aut-284
created: "2026-12-17"
process: bug-fix
branch_name: fix/aut-284
persist_ref: docs/fixes/aut-284
pbi_ref: AUT-284
execution_id: "32a56a59-ae99-4f32-b914-9cbc40d438ae"
---

# Objetivos — aut-284

## Misión

Migrar SDDIA_LAB_SKIP_REMOTE_PR_CI_GATE en SddIA/engine/execute-process/src/engine/accept_pr_remote_ci.rs:18 a inyección de dependencias (DI) y alinear la regla de legado en SddIA/tools/sddia-qa/src/gate_no_env_bypass.rs si procede, para recuperar sddia-qa gate-no-env-bypass --json en verde (ok: true, violation_count: 0).

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
