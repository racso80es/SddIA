---
feature_name: aut-337
created: "2026-12-23"
process: bug-fix
branch_name: fix/aut-337
persist_ref: docs/fixes/aut-337
pbi_ref: AUT-337
execution_id: "5e568fb7-e86c-4a50-bf94-bd00a70b5ce8"
---

# Objetivos — aut-337

## Misión

En SddIA/engine/execute-process/src/core/defaults.rs (L59-77, L100-130, L170-190; ref. pull_request_review.rs:27-28), task_slug ignora pr_branch y pbi_ref y apply_deterministic_process_defaults sintetiza feat/<slug> cuando branch_name está vacío (fallback feature) sin preservar el prefijo de pr_branch (fix/, refactor/, feat/, etc.) ni pbi_ref/tracker_ref en Rama 2 PPR.

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
