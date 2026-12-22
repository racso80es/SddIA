---
feature_name: aut-322
created: "2026-12-22"
process: bug-fix
branch_name: fix/aut-322
persist_ref: docs/fixes/aut-322
pbi_ref: AUT-322
execution_id: "9cdac224-4c10-4e34-8119-344044c6ccdc"
---

# Objetivos — aut-322

## Misión

Añadir .SddIA/state/fracture-dedup.json y .SddIA/state/fracture-dedup.json.tmp a .gitignore para evitar dirty worktree por estado efímero de deduplicación de fracturas (AC-1..AC-3 de AUT-322 / PBI-CORE-GITIGNORE-FRACTURE-DEDUP).

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
