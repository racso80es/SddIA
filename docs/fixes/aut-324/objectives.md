---
feature_name: aut-324
created: "2026-12-22"
process: bug-fix
branch_name: fix/aut-324
persist_ref: docs/fixes/aut-324
pbi_ref: AUT-324
execution_id: "e0df991b-c303-413b-ade2-402c973350dc"
---

# Objetivos — aut-324

## Misión

Alinear contexto de SddIA/tools/sw-cycle-persist.md (software-engineering -> filesystem-ops), drift de nombre sw-cycle-persist-capsule vs sw-cycle-persist en Cargo.toml y capabilities_manifest.rs, y rutas de búsqueda ELF en sddia_shell_lib.sh, hook_common.sh y test-linear-todos-intake-gate.sh.

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
