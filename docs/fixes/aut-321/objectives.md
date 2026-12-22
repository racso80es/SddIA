---
feature_name: aut-321
created: "2026-12-22"
process: bug-fix
branch_name: fix/aut-321
persist_ref: docs/fixes/aut-321
pbi_ref: AUT-321
execution_id: "4e62a061-29c9-4fe9-878e-9434b51108a1"
---

# Objetivos — aut-321

## Misión

--resume-execution desde estado blocked devuelve ILLEGAL_STATE_TRANSITION porque run_resume en SddIA/engine/execute-process/src/engine/cli_async.rs (L315-324) solo acepta awaiting_agents | interrupted, pese a que executor.rs (L466-498) ya persiste blocked tras AUT-268.

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
