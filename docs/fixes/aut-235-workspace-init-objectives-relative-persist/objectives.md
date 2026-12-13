---
feature_name: aut-235-workspace-init-objectives-relative-persist
created: "2026-12-13"
process: bug-fix
branch_name: fix/aut-235-workspace-init-objectives-relative-persist
persist_ref: docs/fixes/aut-235-workspace-init-objectives-relative-persist
execution_id: "19ee795b-a5d3-4add-a3ab-d396dd16d5be"
scope_refine_sealed_at: "2026-12-13T06:10:00Z"
scope_cut_laudado: true
scope_reduction_note: "fix S sin plan.md; DOC_PLAN cubierto por spec.md (AUT-235 D1–D4)"
---

# Objetivos — aut-235-workspace-init-objectives-relative-persist

## Misión

Fuga DA-2: workspace_init serializa persist_ref (y persist_scope implícito) como ruta absoluta de host en objectives.md tras anchor_persist (project_binding). Corregir para rutas relativas al repositorio en el frontmatter de objectives.md y en salidas documentales; oráculo --lib en workspace_init.

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
