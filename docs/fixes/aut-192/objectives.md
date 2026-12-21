---
feature_name: aut-192
created: "2026-12-21"
process: bug-fix
branch_name: fix/aut-192
persist_ref: docs/fixes/aut-192
pbi_ref: AUT-192
execution_id: "eb1874e6-531d-4044-8410-6f8edd9e1bd4"
---

# Objetivos — aut-192

## Misión

Alinear el tratamiento de renames Git (Rxxx) dentro de sddia-qa entre evolution_write.rs (derive_relacionado L179-182 y material_paths_in_range L213-216, que usan --name-only y solo emiten <new_path>) y gate_evolution.rs (diff_paths L263-298 y diff_path_pairs_from_spec L425-453, que usan --name-status y solo capturan <old_path>), aplicando una política determinista compartida (--no-renames y parse

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
