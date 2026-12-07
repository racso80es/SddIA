---
feature_name: aut-185-dcc-fail-closed-early-abort
created: 2026-12-07
updated: 2026-12-07T09:15:00Z
process: feature
phase: Verificación
agent: argos
agents: argos
branch: feat/aut-185-dcc-fail-closed-early-abort
branch_name: feat/aut-185-dcc-fail-closed-early-abort
persist_ref: docs/features/aut-185-dcc-fail-closed-early-abort
tracker_provider: linear
tracker_ref: AUT-185
document_id: PBI-CORE-DCC-FAIL-CLOSED-EARLY-ABORT
execution_id: 2bcf6dda-24f1-495a-91a3-fb716b922da3
norm_ref: features-documentation-pattern
global: APTO
verdict: ok
approval_status: aprobado
delivery_state: ready-for-dcc
pbi_archived: false
git_manager_invoked: true
git_evidence_source: evidence-bridge-session-prosthesis_subprocess+handoff-machine
formal_execute_process: true
formal_evidence_detail: 'handoff machine prosthesis_subprocess @ 2026-12-07T09:10:11Z; formal:verify-process-integrity: OK; session TECH=APTO GIT=APTO notes=handoff-git-apto'
git_evidence_digest: 6aa75fafe1e4065fbf8a555e36132a8e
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
  DOC_ORACLE_RED_FILE: APTO
oracle_evidence:
  oracle_red_log: docs/features/aut-185-dcc-fail-closed-early-abort/oracle-red.log
  dcc_early_abort_lib: 3 passed; 0 failed
  dcc_lib: 50 passed; 0 failed
  ka_tor_01_symbolic_tekton: binary_count==crate_count; stale_count=0; missing_count=0; success=true
  ka_tor_01_live_argos: missing_count=0; stale_count=2 (execute-process:source_drift, sddia-qa:source_drift); success=false; rebuild fuera de whitelist MCP
git_changes:
  branch: feat/aut-185-dcc-fail-closed-early-abort
  base: main
  source: mcp-git_status+evidence-bridge
  paths:
  - SddIA/engine/execute-process/src/engine/delivery_close.rs
  - SddIA/library/codexes/codex-software-engineering/process/delivery-close-cycle.md
  - docs/audits/AUT-185.md
  - docs/features/aut-185-dcc-fail-closed-early-abort/
blocking_findings: []
non_blocking_findings:
- 'KA-TOR-01 live verify-compiled-capsules: stale_count=2 (source_drift post-edición execute-process + sddia-qa); esperado hasta rebuild release vía PPR/CI. Vacunas --lib verdes; sin missing.'
validated_base_sha: 2b03cfecb4095760b06116afd6da4c0d57346672
validated_head_sha: 50e2b03279afef3e5d85b28d4d6d87fede737ffa
validated_tree_sha: 678f1251905d40539eb70b83a3ce24006e06de52
diff_digest: sha256:8beca397ea6a3183983d61b89a0b65a7356af86795c7ac70410961927e3bae71
---

# Validación — aut-185-dcc-fail-closed-early-abort (`AUT-185`)

Argos / Verificación. Evidence Bridge `prosthesis_subprocess` @ `2026-12-07T09:10:11Z`: `TECH_FORMAL_EXECUTE_PROCESS=APTO`, `GIT_EVIDENCE_VIA_GIT_MANAGER=APTO` (`verify-process-integrity: OK`; notes `handoff-git-apto`). **Global: APTO**.

## Criterios de aceptación

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-1 | APTO | Vacunas `dcc_early_abort_*` + wire `prior_aduana_not_ok:<phase_name>` — 3/3 early-abort; `dcc_pre_remote_phase_table` en suite `dcc_` |
| AC-2 | APTO | `dcc_early_abort_aduana_evolution_skips_remote_and_forge` — 0 executed en Publicación remota / forja / Presentación tras corte |
| AC-3 | APTO | `dcc_suite_blocked_preserves_prior_push_not_ok`, `dcc_push_blocked_skips_post_push_prior_push_not_ok_wire` — reason canónico `prior_push_not_ok` |
| AC-4 | APTO | `dcc_nominal_path_no_early_skips` — camino nominal sin skips indebidos |
| AC-5 | APTO | Re-oráculo Argos: `dcc_early_abort` **3/3**, `dcc_` **50/50**; KA-TOR-01 simbólica Tekton OK; live stale post-edit documentado (no bloqueante) |

## Aduana Evidence Bridge + KM

| Check | Estado | Nota |
|-------|--------|------|
| TECH_FORMAL_EXECUTE_PROCESS | APTO | Copia handoff machine: `formal_execute_process: true`; `verify-process-integrity: OK` |
| GIT_EVIDENCE_VIA_GIT_MANAGER | APTO | Copia bridge; `git_manager_invoked: true`; notes `handoff-git-apto`; digest tekton histórico `6aa75faf…` |
| RBAC_AUTHORING_KM_POLICY | APTO | 0 writes AUT-185 bajo `docs/todos/**` en `git_status`; `pending/` vacío; kitchen/DeudaTecnica sin semillas de esta forja; Tekton/Argos no materializan KM |
| branch | APTO | `.git/HEAD` → `feat/aut-185-dcc-fail-closed-early-abort` |
| git_changes | APTO | Paths vía MCP `git_status` alineados a genoma (`delivery_close.rs`, nota códice) + persist + `docs/audits/AUT-185.md` |

## Coherencia documental

- Fase docs presentes: `objectives`, `clarify`, `spec`, `plan`, `implementation`, `execution`, `oracle-red.log`.
- Entrega funcional: halt unificado `halt_reason` + helpers pre-remote / early-abort / skip; códice con nota operativa **sin** mutar `phases[]`/`hash_signature`.
- `_agent_handoff.md` no reescrito entero por Argos.

## Veredicto

**ok** — ACs, oráculos `--lib` y aduana Evidence Bridge (TECH/GIT/KM/branch/git_changes) en APTO. Apto para DCC.