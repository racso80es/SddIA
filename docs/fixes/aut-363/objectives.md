---
feature_name: aut-363
created: "2026-12-30"
process: bug-fix
branch_name: fix/aut-363
persist_ref: docs/fixes/aut-363
pbi_ref: AUT-363
execution_id: "cadad624-ecf8-4b28-a07f-25d22a16c3fd"
---

# Objetivos — aut-363

## Misión

En refine_item/run.rs (~L864-868 y ~L921-950), mantener la exigencia literal de verdict "refined" pero emitir diagnóstico explícito (verdict_kind, dor_ok, open_questions.len()) en lugar de caer en needs_clarification silencioso ante verdict "ok"; alinear sddia.agent.refine-output.schema.json (L26-30) y kalma2-agent-runtime-cursor.py (L678-697, L1459-1470) a "refined" | "needs_clarification" verifi

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
