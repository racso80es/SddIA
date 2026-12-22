---
feature_name: aut-325
created: "2026-12-22"
process: bug-fix
branch_name: fix/aut-325
persist_ref: docs/fixes/aut-325
pbi_ref: AUT-325
execution_id: "f893bfe5-33ca-4245-be23-f584763fc945"
---

# Objetivos — aut-325

## Misión

AUT-325 (PBI-PERS-0b): (1) En SddIA/engine/execute-process/src/engine/cycle_persist/git_rev_resolver.rs:59-72 (RepoGitRevResolver::diff_digest), alinear con diff_seal.rs:693-717 usando -c diff.renames=false, exclusiones :(exclude)<persist_ref>/validacion.md y :(exclude)docs/**/validacion.md, y prefijo sha256:. (2) En SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
