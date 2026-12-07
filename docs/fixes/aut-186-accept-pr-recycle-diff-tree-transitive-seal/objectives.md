---
feature_name: aut-186-accept-pr-recycle-diff-tree-transitive-seal
created: "2026-12-07"
process: bug-fix
branch_name: fix/aut-186-accept-pr-recycle-diff-tree-transitive-seal
persist_ref: /home/racso/Proyectos/SddIA/docs/fixes/aut-186-accept-pr-recycle-diff-tree-transitive-seal
execution_id: "3682a069-14cd-4da4-a0d1-60692fadea1c"
---

# Objetivos — aut-186-accept-pr-recycle-diff-tree-transitive-seal

## Misión

Tras accept-pr F2 (merge --no-ff), F4 runtime_recycle no detecta rutas modificadas y no recicla ni re-sella LIVE_ORGANS. El sellado sin names explícitos omite dependientes path (p.ej. sddia-qa cuando cambia execute-process).

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
