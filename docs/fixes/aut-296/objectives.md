---
feature_name: aut-296
created: "2026-12-19"
process: bug-fix
branch_name: fix/aut-296
persist_ref: docs/fixes/aut-296
pbi_ref: AUT-296
execution_id: "23f8188d-e7c5-4ee5-bf88-fcadfc9423c4"
---

# Objetivos — aut-296

## Misión

Sanear gate-no-env-bypass rojo en SddIA/tools/sddia-qa/src/pr_ci_status.rs:26 causado por env_truthy("SDDIA_LAB_SKIP_REMOTE_PR_CI_GATE") (acotado a pr_ci_status.rs:15-27 en sddia-qa, sin tocar sddia-io, sddia-core ni AUT-297).

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
