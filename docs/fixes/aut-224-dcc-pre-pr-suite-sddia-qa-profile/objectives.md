---
feature_name: aut-224-dcc-pre-pr-suite-sddia-qa-profile
created: "2026-12-12"
process: bug-fix
branch_name: fix/aut-224-dcc-pre-pr-suite-sddia-qa-profile
persist_ref: docs/fixes/aut-224-dcc-pre-pr-suite-sddia-qa-profile
execution_id: "9a341cec-d878-43f2-af6e-e0ec740fd276"
---

# Objetivos — aut-224-dcc-pre-pr-suite-sddia-qa-profile

## Misión

AUT-224: Eliminar dependencia residual de target/debug/sddia-qa en run-dcc-pre-pr-validation-suite.sh y heurística mtime en resolve_sddia_qa (hook_common.sh). Precedencia estricta release→debug vía cumulo.paths.json compiled_capsules.

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
