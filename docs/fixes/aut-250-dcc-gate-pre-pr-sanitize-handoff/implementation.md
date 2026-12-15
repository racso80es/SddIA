---
feature_name: aut-250-dcc-gate-pre-pr-sanitize-handoff
created: "2026-12-15"
process: bug-fix
branch_name: fix/aut-250-dcc-gate-pre-pr-sanitize-handoff
persist_ref: docs/fixes/aut-250-dcc-gate-pre-pr-sanitize-handoff
tracker_ref: AUT-250
execution_id: "58bffcff-76b0-4dcd-9f9a-9285b259b71f"
---

# Implementation — AUT-250

## H1 — Gate y fallback

- `capsule_gate_pre_pr_qa` llama `sanitize_persist_handoff` antes de `worktree_violations_except_validacion`.
- `sanitize_handoff_pre_snapshot` resuelve `inputs.persist_ref`, luego `state.inputs.persist_ref`, luego `state.workspace.persist_ref`.
- `qa_attestation::resolve_persist_ref` usa el mismo fallback de `state.inputs` para el veredicto PPR y el gate de coherencia.

## H2 — Tests

- `aut250_gate_sanitizes_untracked_handoff_and_executes`
- `aut250_gate_blocks_other_untracked_files`
- `aut250_snapshot_handoff_fallback_state_inputs_persist_ref`
- `aut250_ppr_verdict_reads_persist_ref_from_state_inputs`

## H3 — Runtime

- Release `-p execute-process -p sddia-qa` con `RUSTFLAGS=-D warnings`.
- Seal `execute-process` y `sddia-qa` (`write_genome: false`, `write_witness: true`).
