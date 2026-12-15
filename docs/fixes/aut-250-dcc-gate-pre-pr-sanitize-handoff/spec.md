---
feature_name: aut-250-dcc-gate-pre-pr-sanitize-handoff
created: "2026-12-15"
process: bug-fix
branch_name: fix/aut-250-dcc-gate-pre-pr-sanitize-handoff
persist_ref: docs/fixes/aut-250-dcc-gate-pre-pr-sanitize-handoff
tracker_ref: AUT-250
execution_id: "58bffcff-76b0-4dcd-9f9a-9285b259b71f"
priority: high
effort_est: S
value_class: BLINDAJE
---

# Spec — AUT-250: sanear handoff antes del Gate pre-PR QA

## Misión

`capsule_gate_pre_pr_qa` debe eliminar `<persist_ref>/_agent_handoff.md` untracked antes de medir el worktree, y la resolución de `persist_ref` debe aceptar `state.inputs.persist_ref` cuando el input de fase no lo trae.

## Touchpoints

| Superficie | Cambio |
|------------|--------|
| `delivery_close.rs` | `sanitize_persist_handoff` antes de `worktree_violations_except_validacion` |
| `phase_capsules.rs` | fallback `state.inputs.persist_ref` en `sanitize_handoff_pre_snapshot` |
| `qa_attestation.rs` | `resolve_persist_ref` con el mismo fallback |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| AC-1 | Handoff untracked al entrar en Gate pre-PR QA queda saneado y el gate pasa `executed` |
| AC-2 | Cualquier otro untracked sigue bloqueando con `worktree_not_closed` |
| AC-3 | Fallback `state.inputs.persist_ref` en `sanitize_handoff_pre_snapshot` y en `qa_attestation` |
| AC-4 | KA-TOR-01: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` |
