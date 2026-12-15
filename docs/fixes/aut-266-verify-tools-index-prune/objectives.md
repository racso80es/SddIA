---
feature_name: aut-266-verify-tools-index-prune
created: "2026-12-15"
process: bug-fix
branch_name: fix/aut-266-verify-tools-index-prune
persist_ref: docs/fixes/aut-266-verify-tools-index-prune
execution_id: "55553109-cb4a-47aa-b365-341d2d35ad12"
---

# Objetivos — aut-266-verify-tools-index-prune

## Misión

AUT-266: verify-tools-index recorre el arbol completo del repo en audit_legacy_tools_dirs (SddIA/tools/sddia-qa/src/verify_tools_index.rs) y entra en directorios pesados o irrelevantes (target, .git, node_modules, .SddIA/workspaces). Baseline medida: 70141 ms. Podar esos directorios durante el recorrido sin perder la deteccion legitima de directorios legacy .SddIA/Tools. Tests unitarios aislados e

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
