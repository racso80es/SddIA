---
feature_name: pr-ci-status-state-head-oid
created: "2026-12-21"
updated: "2026-12-21"
process: feature
branch_name: feat/pr-ci-status-state-head-oid
persist_ref: docs/features/pr-ci-status-state-head-oid
pbi_ref: AUT-314
document_id: AUT-314
uuid: c7e4a91b-3f28-4d6a-9b15-8a2e6f0d4c73
execution_id: "6ff11c3a-928c-47cd-81f8-5a5440006065"
norm_ref: features-documentation-pattern
agent: tekton
phase: Ejecución
status: implemented
---

# Implementation — AUT-314 pr-ci-status-state-head-oid

## Cambios

| Path | Cambio |
|------|--------|
| `SddIA/engine/execute-process/src/engine/accept_pr_remote_ci.rs` | Struct + `pr_state`/`head_ref_oid`/`merge_commit_oid`; `--json state,headRefOid,mergeCommit,statusCheckRollup`; `extract_pr_identity`; early-returns `None`; identidad también en caminos blocked; tests `aut314_*` |
| `SddIA/engine/execute-process/src/engine/accept_pr.rs` | Literal de test `aut146_remote_ci_pending_blocks_merge` actualizado (compile-break) |
| `SddIA/tools/sddia-qa/src/pr_ci_status.rs` | `assessment_json` aditivo; tests `aut314_*` + DA-2 |

## Contrato

- `mergeCommit`: objeto `.oid` canónico; string tolerado; `null`/ausente → `None` (fail-soft).
- Early-returns sin payload `gh`: tres campos `None`.
- Tras parseo exitoso: identidad poblada aunque rollup deje `blocked=true`.
- JSON F3: claves nuevas siempre presentes (`null` si `None`); claves previas intactas.

## Fuera de alcance (respetado)

Sin flags CLI nuevos; sin REST/SDK; sin cambio de semántica `ci_green`/`blocked`/fricciones; sin `docs/todos/`.
