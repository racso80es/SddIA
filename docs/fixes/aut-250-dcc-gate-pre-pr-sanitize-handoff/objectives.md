---
feature_name: aut-250-dcc-gate-pre-pr-sanitize-handoff
created: "2026-12-15"
process: bug-fix
branch_name: fix/aut-250-dcc-gate-pre-pr-sanitize-handoff
persist_ref: docs/fixes/aut-250-dcc-gate-pre-pr-sanitize-handoff
pbi_ref: AUT-250
execution_id: "58bffcff-76b0-4dcd-9f9a-9285b259b71f"
---

# Objetivos — aut-250-dcc-gate-pre-pr-sanitize-handoff

## Misión

AUT-250: delivery-close-cycle bloquea Gate pre-PR QA con worktree_not_closed/DIRTY_WORKTREE_UNCLOSED si `<persist_ref>/_agent_handoff.md` queda untracked entre Snapshot final y Gate pre-PR QA. Sanear con `sanitize_persist_handoff` antes de `worktree_violations_except_validacion`. Alinear el fallback `state.inputs.persist_ref` en `sanitize_handoff_pre_snapshot` y en la resolución de `persist_ref` de `qa_attestation`.

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
