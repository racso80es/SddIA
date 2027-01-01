---
feature_name: bug-fix
created: "2027-01-01"
process: bug-fix
branch_name: fix/bug-fix
persist_ref: docs/fixes/bug-fix
pbi_ref: AUT-376
execution_id: "0c3aeaae-c1c8-46d2-a1db-94ce9c8ff819"
---

# Objetivos — bug-fix

## Misión

Aislar en tempfile::TempDir tres tests --lib destructivos de SddIA/engine/execute-process/src/engine/ que mutan el repositorio/worktree real o HEAD: (1) kalma2.rs fn kalma2_execute_plumbs_top_level_correlation_id L504-L526: run execute sobre find_repo_root() secuestra HEAD a feat/plumb-cid — operar sobre TempDir/repo temporal; (2) tracker_stamp.rs with_lab L1334-L1343 LabOutboundEnvGuard::enter(No

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
