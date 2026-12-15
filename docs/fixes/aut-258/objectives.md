---
feature_name: aut-258
created: "2026-12-15"
process: bug-fix
branch_name: fix/aut-258
persist_ref: docs/fixes/aut-258
execution_id: "f922bb23-bd02-4eb4-a765-c10c8bb31329"
---

# Objetivos — aut-258

## Misión

El test aut234_kalma2_prosthesis_mock_agent_phase_ok invoca invoke_agent_phase con el repo real y persist_ref docs/features/aut-234-kaizen-cursor-runtime-popen-stream, pudiendo reescribir validacion.md del worktree. Los tests aut235_* mutan SDDIA_LAB_SKIP_GIT sin guard RAII ni lock de proceso compartido, con carrera en cargo test --lib paralelo. Criterio: TempDir aislado (file_name <= 128 B) y res

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
