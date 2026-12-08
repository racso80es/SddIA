---
feature_name: aut-198-dlt-ci-smoke-and-audit-observability
created: 2026-12-08
updated: 2026-12-08T05:50:00Z
process: feature
phase: Verificación
agent: argos
agents: argos
branch: feat/aut-198-dlt-ci-smoke-and-audit-observability
branch_name: feat/aut-198-dlt-ci-smoke-and-audit-observability
persist_ref: docs/features/aut-198-dlt-ci-smoke-and-audit-observability
tracker_provider: linear
tracker_ref: AUT-198
document_id: PBI-CORE-DLT-CI-SMOKE-AND-AUDIT-OBSERVABILITY
execution_id: dab93da7-a60d-41cb-a89e-9c658cfb2c9a
norm_ref: features-documentation-pattern
global: APTO
verdict: ok
approval_status: aprobado
delivery_state: ready-for-dcc
pbi_archived: false
git_manager_invoked: true
git_evidence_source: evidence-bridge-session-prosthesis_subprocess+handoff-machine
formal_execute_process: true
formal_evidence_detail: 'handoff machine prosthesis_subprocess @ 2026-12-08T05:49:57Z; formal:verify-process-integrity: OK; session TECH=APTO GIT=APTO'
git_evidence_digest: a829ea748a43bb4b81f15ed231702b9b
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
  DOC_OBJECTIVES: APTO
  DOC_CLARIFY: APTO
  DOC_SPEC: APTO
  DOC_PLAN: APTO
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  DOC_ORACLE_RED_FILE: APTO
  KA_TOR_01: APTO
oracle_evidence:
  oracle_red_log: docs/features/aut-198-dlt-ci-smoke-and-audit-observability/oracle-red.log
  iota_ci_smoke_asserts_lib: 6 passed; 0 failed
  event_bus_audit_lib: 20 passed; 0 failed (incl. ac3a–ac3d)
  ka_tor_01_live_argos: binary_count==crate_count==41; missing_count=0; stale_count=0; success=true
  verify_process_integrity: OK
  verify_diff_digest: ok=true; head=1b5db35dab867a6e7e2f72dbc21e4ca6109cf7f7; merge_base=8ac2a31b94dd5e2dc3f3546d49cc31dde0d7adfb
git_changes:
  branch: feat/aut-198-dlt-ci-smoke-and-audit-observability
  base: main
  source: mcp-git_status+gate-evolution+evidence-bridge
  paths:
  - SddIA/tools/sddia-qa/src/iota_ci_smoke.rs
  - SddIA/tools/sddia-qa/src/iota_ci_smoke_asserts.rs
  - SddIA/tools/sddia-qa/src/lib.rs
  - SddIA/tools/sddia-qa/Cargo.toml
  - SddIA/tools/event-bus-audit/src/main.rs
  - .github/workflows/sddia-index-qa.yml
  - docs/features/aut-198-dlt-ci-smoke-and-audit-observability/
  - docs/audits/AUT-198.md
  untracked_worktree:
  - docs/audits/AUT-198.md
  - docs/features/aut-198-dlt-ci-smoke-and-audit-observability/_agent_handoff.md
blocking_findings: []
non_blocking_findings:
- 'gate-evolution --range: EVOL_MATERIAL_UNREGISTERED en event-bus-audit + sddia-qa (5 paths); correlato evolution pendiente de DCC/PPR — no es AC de AUT-198.'
validated_base_sha: 8ac2a31b94dd5e2dc3f3546d49cc31dde0d7adfb
validated_head_sha: cd4a4ba1308ff32e0841f6103db9266009ddfb9e
validated_tree_sha: 86127aa3455e78324dc4479aec26baae96b4b1f2
diff_digest: sha256:27b7e1f982e59aacd69384d9e5536cb41fd36d91d63f9a89b4a876262420c326
---

# Validación — aut-198-dlt-ci-smoke-and-audit-observability (`AUT-198`)

Argos / Verificación. Evidence Bridge `prosthesis_subprocess` @ `2026-12-08T05:49:57Z`: `TECH_FORMAL_EXECUTE_PROCESS=APTO`, `GIT_EVIDENCE_VIA_GIT_MANAGER=APTO` (`verify-process-integrity: OK`; digest `a829ea748a43bb4b81f15ed231702b9b`). **Global: APTO**.

## Criterios de aceptación

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-1 | APTO | `iota_ci_smoke.rs`: fail-closed (`router_success_to_result`; sin bypass simulate→Ok); digest `lab-sim-*` + `require_dlt_seal`/`get_dlt_seal`. Vacunas `--lib` `iota_ci_smoke_asserts` **6/6**. |
| AC-2 | APTO | Workflow: job `iota-wallet-secret-gate` + `eda-iota-physical` condicionado a `outputs.present == 'true'`; **0** `exit 0` de omisión; sin secreto → skipped nativo. |
| AC-3 | APTO | `event-bus-audit`: `pr_merged_missing_dlt_seal` + gracia/cutoff; tests `ac3a`…`ac3d` verdes; suite **20/20**. |

## Aduana Evidence Bridge + KM

| Check | Estado | Nota |
|-------|--------|------|
| TECH_FORMAL_EXECUTE_PROCESS | APTO | Copia handoff machine: `formal_execute_process: true`; re-oráculo Argos `verify-process-integrity: OK` |
| GIT_EVIDENCE_VIA_GIT_MANAGER | APTO | Copia bridge; `git_manager_invoked: true`; digest `a829ea74…` |
| RBAC_AUTHORING_KM_POLICY | APTO | 0 writes AUT-198 bajo `docs/todos/**` en `git_status`; `pending/` vacío; kitchen/DeudaTecnica/historias/done sin semillas de esta forja; Tekton/Argos no materializan KM |
| branch | APTO | `.git/HEAD` → `feat/aut-198-dlt-ci-smoke-and-audit-observability` |
| git_changes | APTO | Genoma vía `gate-evolution` material paths + workflow AC-2 + persist; worktree limpio salvo untracked `_agent_handoff.md` / `docs/audits/AUT-198.md`; 0 rutas `.SddIA/` en hallazgos material |

## Oráculos Argos (re-ejecutados)

- `sddia-qa run-cargo-test -p sddia-qa --lib iota_ci_smoke_asserts` → 6 passed.
- `sddia-qa run-cargo-test -p event-bus-audit` → 20 passed (`ac3a_pr_523_past_grace_missing_seal_detected`, `ac3b_cutoff_503_to_522_no_anomaly`, `ac3c_pr_523_within_grace_no_anomaly`, `ac3d_missing_seal_triggers_needs_kaizen_and_extract_pr_url`, …).
- `verify-compiled-capsules --json` (KA-TOR-01) → `success: true`, `missing_count: 0`, `stale_count: 0`.
- `verify-diff-digest` tip `1b5db35d…` vs `main` → `ok: true`.

## Coherencia documental

- Fase docs presentes: `objectives`, `clarify`, `spec`, `plan`, `implementation`, `execution`, `oracle-red.log`.
- Fuera de alcance preservado: backfill; `DltAnchorPort`; `route_domain_core` (AUT-197).
- `_agent_handoff.md` no reescrito entero por Argos.

## Veredicto

**ok** — ACs, oráculos `--lib`, KA-TOR-01 y aduana Evidence Bridge (TECH/GIT/KM/branch/git_changes) en APTO. Apto para DCC.