---
feature_name: pr-ci-status-state-head-oid
created: "2026-12-21"
updated: "2026-12-21T08:22:12Z"
process: feature
phase: Verificación
agent: argos
agents: argos
branch: feat/pr-ci-status-state-head-oid
branch_name: feat/pr-ci-status-state-head-oid
persist_ref: docs/features/pr-ci-status-state-head-oid
tracker_provider: linear
tracker_ref: AUT-314
pbi_ref: AUT-314
document_id: AUT-314
execution_id: "6ff11c3a-928c-47cd-81f8-5a5440006065"
refinement_execution_id: "9aee1fcb-ecb0-4983-9af7-3f1192fdbc67"
norm_ref: features-documentation-pattern
global: APTO
verdict: ok
approval_status: aprobado
delivery_state: ready-for-dcc
pbi_archived: false
git_manager_invoked: true
git_evidence_source: evidence-bridge-session-prosthesis_subprocess+handoff-machine+mcp-git_status
formal_execute_process: true
formal_evidence_detail: "handoff machine prosthesis_subprocess @ 2026-12-21T08:22:12Z; formal:verify-process-integrity: OK; session TECH=APTO GIT=APTO; mcp git_status exit=0"
git_evidence_digest: "81dc6993a90e1f494724cbf97a83191c"
checks:
  global: APTO
  branch: APTO
  git_changes: APTO
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC-1: APTO
  AC-2: APTO
  AC-3: APTO
  AC-4: APTO
  AC-5: APTO
  DOC_OBJECTIVES: APTO
  DOC_CLARIFY: APTO
  DOC_SPEC: APTO
  DOC_PLAN: APTO
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  DOC_ORACLE_GREEN: APTO
  KA_TOR_01: APTO
  DCC_PRE_PR_SUITE: APTO
oracle_evidence:
  oracle_green_log: docs/features/pr-ci-status-state-head-oid/oracle-green.log
  custody_execution_md: docs/features/pr-ci-status-state-head-oid/execution.md
  custody_implementation_md: docs/features/pr-ci-status-state-head-oid/implementation.md
  verify_process_integrity: OK
  verify_compiled_capsules: "OK — stale_count=0 missing_count=0 success=true (oracle-green.log)"
  verify_tools_index: OK
  dcc_pre_pr_suite: "exit=0; delivery_close 56 passed; aut314_ 8 passed (custody Tekton oracle-green.log)"
  ka_tor_01_custody: "binary_count==crate_count; stale_count=0; missing_count=0; success=true"
git_changes:
  branch: feat/pr-ci-status-state-head-oid
  base: main
  source: mcp-sddia-workspace-server.git_status+evidence-bridge
  paths:
    - SddIA/engine/execute-process/src/engine/accept_pr.rs
    - SddIA/engine/execute-process/src/engine/accept_pr_remote_ci.rs
    - SddIA/tools/sddia-qa/src/pr_ci_status.rs
    - docs/audits/AUT-314.md
    - docs/features/pr-ci-status-state-head-oid/
  porcelain_observed:
    - " M SddIA/engine/execute-process/src/engine/accept_pr.rs"
    - " M SddIA/engine/execute-process/src/engine/accept_pr_remote_ci.rs"
    - " M SddIA/tools/sddia-qa/src/pr_ci_status.rs"
    - "?? docs/audits/AUT-314.md"
    - "?? docs/features/pr-ci-status-state-head-oid/"
blocking_findings: []
non_blocking_findings:
  - Argos no re-ejecuta clippy/tests/seal en esta sesión (Cerbero deniega verify-* / sddia-qa no en PATH del run_check); AC-1…AC-5, KA-TOR-01 y DCC tomados de oracle-green.log + execution.md/implementation.md + auditoría estática MCP.
  - Porcelain sin docs/todos/**; pending/ vacío; kitchen sin semillas AUT-314.
  - Sin validated_*_sha / diff_digest rematerializados en esta sesión Argos — no inventados (baseline DoR plan: 8ef775ac).
baseline_dor_sha: "8ef775ac"
---

# Validación — pr-ci-status-state-head-oid (`AUT-314`)

Argos / Verificación. Evidence Bridge `prosthesis_subprocess` @ `2026-12-21T08:22:12Z`: `TECH_FORMAL_EXECUTE_PROCESS=APTO`, `GIT_EVIDENCE_VIA_GIT_MANAGER=APTO` (`verify-process-integrity: OK`; digest `81dc6993a90e1f494724cbf97a83191c`). Session inject: TECH/GIT APTO. **Global: APTO** · **verdict: ok**.

## Criterios de aceptación

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-1 | APTO | `GH_PR_VIEW_JSON_FIELDS = "state,headRefOid,mergeCommit,statusCheckRollup"` en `accept_pr_remote_ci.rs`; test `aut314_gh_json_fields_include_state_oids` |
| AC-2 | APTO | Struct `RemoteCiAssessment` con `pr_state` / `head_ref_oid` / `merge_commit_oid`; `extract_pr_identity` (objeto `.oid` canónico, string tolerado, null→None); early-returns `None` |
| AC-3 | APTO | `assessment_json` emite las tres claves aditivas conservando `ci_green`/`blocked`/`checks`/`pr_url`/`friction_id` |
| AC-4 | APTO | Tests `aut314_*` engine + QA; custody `oracle-green.log` — 8 passed; assert DA-2 `json_has_absolute_host_paths` |
| AC-5 | APTO | Custody `oracle-green.log`: `stale_count=0` `missing_count=0` `success=true`; seal 3 cápsulas; sin número mágico de binarios |

## Aduana Evidence Bridge + KM

| Check | Estado | Nota |
|-------|--------|------|
| TECH_FORMAL_EXECUTE_PROCESS | APTO | Copia handoff machine: `formal_execute_process: true`; `verify-process-integrity: OK` |
| GIT_EVIDENCE_VIA_GIT_MANAGER | APTO | Copia bridge (`git_manager_invoked: true`; digest `81dc6993a90e1f494724cbf97a83191c`) + `git_status` MCP (exit 0) — **sin inventar stdout** |
| RBAC_AUTHORING_KM_POLICY | APTO | Porcelain sin `docs/todos/**`; `pending/` vacío; kitchen sin semillas AUT-314; Argos 0 writes KM |
| branch | APTO | Inject / cascada / `execution.md`: `feat/pr-ci-status-state-head-oid` |
| git_changes | APTO | Superficie acotada: motor remote CI + literal test + QA JSON + persist_ref + audit AUT-314 |

## Oráculos (cadena de custodia)

| Oráculo | Tekton (`oracle-green.log`) | Argos |
|---------|------------------------------|-------|
| `verify-process-integrity` | APTO — OK | Copia machine Evidence Bridge |
| `verify-compiled-capsules` | APTO — stale/missing 0 | Custody |
| `verify-tools-index` | APTO — OK | Custody |
| DCC / delivery_close | APTO — 56 passed | Custody |
| KA-TOR-01 | APTO — parity + seal 3 | Custody |
| `aut314_` `--lib` | APTO — 8 passed | Estático MCP + custody |

## Coherencia documental

- Cascada: `objectives`, `clarify`, `spec`, `plan`, `implementation`, `execution`, `oracle-green.log`, `validacion.md`.
- `phases_closed` T0–T2 1:1 con plan/ejecución (`ready_for_doc_closure`).
- Fuera de alcance preservado: sin flags CLI nuevos; sin REST/SDK; sin cambio semántica rollup; 0 writes KM desde Tekton/Argos.
- Tracker Linear → `pbi_archived: false`.
- `_agent_handoff.md` no editado por Argos.

## Dictamen

```json
{
  "phase": "Verificación",
  "process": "feature",
  "global": "APTO",
  "verdict": "ok",
  "branch": "feat/pr-ci-status-state-head-oid",
  "persist_ref": "docs/features/pr-ci-status-state-head-oid",
  "pbi_ref": "AUT-314",
  "document_id": "AUT-314",
  "execution_id": "6ff11c3a-928c-47cd-81f8-5a5440006065",
  "TECH_FORMAL_EXECUTE_PROCESS": "APTO",
  "GIT_EVIDENCE_VIA_GIT_MANAGER": "APTO",
  "RBAC_AUTHORING_KM_POLICY": "APTO",
  "blocking": []
}
```

ok — ACs (estático + custody Tekton), KA-TOR-01, DCC y aduana Evidence Bridge (TECH/GIT/KM/branch/git_changes) en APTO. Apto para DCC.
