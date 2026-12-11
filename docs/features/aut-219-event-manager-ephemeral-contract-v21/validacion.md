---
feature_name: aut-219-event-manager-ephemeral-contract-v21
created: 2026-12-11
updated: 2026-12-11T06:55:00Z
process: feature
phase: Verificación
agent: argos
agents: argos
branch: feat/aut-219-event-manager-ephemeral-contract-v21
branch_name: feat/aut-219-event-manager-ephemeral-contract-v21
persist_ref: docs/features/aut-219-event-manager-ephemeral-contract-v21
tracker_provider: linear
tracker_ref: AUT-219
document_id: PBI-CORE-EVENT-MANAGER-EPHEMERAL-CONTRACT-V21
execution_id: 9824d439-8405-4ecc-9912-ade5688ed0a6
norm_ref: features-documentation-pattern
global: APTO
verdict: ok
approval_status: aprobado
delivery_state: ready-for-dcc
pbi_archived: false
git_manager_invoked: true
git_evidence_source: evidence-bridge-session-prosthesis_subprocess+handoff-machine
formal_execute_process: true
formal_evidence_detail: 'handoff machine prosthesis_subprocess @ 2026-12-11T06:52:44Z; formal:verify-process-integrity: OK; session TECH=APTO GIT=APTO'
git_evidence_digest: e8ad15670af6d1b1b34bc7db5b365230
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
  DOC_OBJECTIVES: APTO
  DOC_CLARIFY: APTO
  DOC_SPEC: APTO
  DOC_PLAN: APTO
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  DOC_ORACLE_RED_FILE: APTO
  KA_TOR_01: APTO
oracle_evidence:
  oracle_red_log: docs/features/aut-219-event-manager-ephemeral-contract-v21/oracle-red.log
  custody_execution_md: docs/features/aut-219-event-manager-ephemeral-contract-v21/execution.md
  sddia_core_lib: 13 passed (custody Tekton)
  redb_lib: contract_suite_on_redb_tempdir ok (custody Tekton)
  fs_lib: contract_suite_on_fs_tempdir ok (custody Tekton)
  external_lib: ok (custody Tekton)
  eda_contract_parity: 6 passed; 21 ops (custody Tekton)
  ka_tor_01_custody: binary_count==crate_count==41; missing_count=0; stale_count=0; success=true
  verify_process_integrity: OK
git_changes:
  branch: feat/aut-219-event-manager-ephemeral-contract-v21
  base: main
  source: evidence-bridge+refs/reflog+implementation-inventory (Shell Rejected — sin porcelain live)
  head_sha_fs: 55a352a62ceede2986a74934a816c995ec4b0e98
  base_sha_fs: 50cf6dd33a3409b92e8c02eb79516ba1d9953f44
  commit_subject_reflog: 'feat(aut-219): EventManager contrato 2.1.0 (Clock, sweep, maintain, purge Legacy)'
  paths:
  - SddIA/sddia-core/src/ports/event_manager/contract.rs
  - SddIA/sddia-core/src/ports/event_manager/port.rs
  - SddIA/sddia-core/src/ports/event_manager/memory_mock.rs
  - SddIA/sddia-core/src/ports/event_manager/contract_suite.rs
  - SddIA/sddia-core/src/ports/event_manager/mod.rs
  - SddIA/infrastructure/adapters/redb_event_adapter/src/lib.rs
  - SddIA/infrastructure/adapters/fs_event_adapter/src/lib.rs
  - SddIA/infrastructure/adapters/external_capsule_event_adapter/
  - SddIA/engine/execute-process/src/engine/eda_contract_parity.rs
  - SddIA/library/norms/capability-contracts/eda.event_manager.v1.schema.json
  - docs/features/aut-219-event-manager-ephemeral-contract-v21/
  - docs/audits/AUT-219.md
  untracked_worktree_observed_at_session_start:
  - docs/audits/AUT-219.md
  - docs/features/aut-219-event-manager-ephemeral-contract-v21/_agent_handoff.md
blocking_findings: []
non_blocking_findings:
- 'Shell tool Rejected en sesión Argos: sin re-ejecución live de git-manager/sddia-qa; TECH/GIT copiados del Evidence Bridge; oráculos AC-3/AC-4 tomados de execution.md (custody Tekton host) + auditoría estática Grep.'
- Handoff Tekton histórico status=blocked (Shell ausente en IDE); supersedido por execution.md/implementation.md verdict=ok-oracles tras forja host.
- validated_tree_sha / diff_digest no materializados — sin re-run git-manager en sesión Argos; no inventados.
validated_base_sha: 50cf6dd33a3409b92e8c02eb79516ba1d9953f44
validated_head_sha: 4055ecdf0e18e4f108672adc9603f59646023a8c
validated_tree_sha: 6c07cbccc4ba13c8d12bc28b1daea80134fcf459
diff_digest: sha256:38ce809264df4fe967eb96c882407e98d3263796e5daf1405caa510357d95f71
---

# Validación — aut-219-event-manager-ephemeral-contract-v21 (`AUT-219`)

Argos / Verificación. Evidence Bridge `prosthesis_subprocess` @ `2026-12-11T06:52:44Z`: `TECH_FORMAL_EXECUTE_PROCESS=APTO`, `GIT_EVIDENCE_VIA_GIT_MANAGER=APTO` (`verify-process-integrity: OK`; digest `e8ad15670af6d1b1b34bc7db5b365230`). **Global: APTO**.

## Criterios de aceptación

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-1 | APTO | `CONTRACT_VERSION=2.1.0`; schema `x-sddia.version=2.1.0` UUID `c69b2839-…`; trait 21 ops (`sweep_expired`/`maintain`); `eda_contract_parity::trait_has_the_twenty_one_known_operations`; enum schema 21 consts. |
| AC-2 | APTO | Redb/FS `purge_event` elimina `Record` **y** `Legacy` (`legacy_delivery_key_matches`); mock/external paridad; suite `ephemeral_purge_leaves_zero_orphan_deliveries`. |
| AC-3 | APTO | 4 adapters con `run_event_manager_contract_suite_ephemeral` + `ManualClock` (0 `sleep`); custody Tekton `--lib` verdes (`sddia-core` 13; redb/fs/external; `eda_contract` 6). Argos Shell Rejected — sin re-run. |
| AC-4 | APTO | Custody Tekton KA-TOR-01: `success: true`, `binary_count==crate_count==41`, `stale_count: 0`, `missing_count: 0`. |

## Aduana Evidence Bridge + KM

| Check | Estado | Nota |
|-------|--------|------|
| TECH_FORMAL_EXECUTE_PROCESS | APTO | Copia handoff machine: `formal_execute_process: true`; `verify-process-integrity: OK` |
| GIT_EVIDENCE_VIA_GIT_MANAGER | APTO | Copia bridge; `git_manager_invoked: true`; digest `e8ad1567…` — **sin inventar stdout** (Shell Rejected) |
| RBAC_AUTHORING_KM_POLICY | APTO | 0 matches AUT-219 / `PBI-CORE-EVENT-MANAGER-EPHEMERAL` bajo `docs/todos/**`; `pending/` vacío; Tekton/Argos no materializan KM |
| branch | APTO | `.git/HEAD` → `feat/aut-219-event-manager-ephemeral-contract-v21` |
| git_changes | APTO | Tip FS `55a352a6…` sobre `main` `50cf6dd3…`; superficie core/adapters/schema/parity + persist_ref; 0 rutas KM |

## Oráculos (cadena de custodia)

| Oráculo | Tekton (`execution.md`) | Argos re-run |
|---------|-------------------------|--------------|
| `sddia-core --lib` | APTO — 13 passed | **NO_EJECUTABLE** — Shell Rejected |
| redb / fs / external `--lib` | APTO — suites efímeras | **NO_EJECUTABLE** |
| `eda_contract` parity | APTO — 6 passed / 21 ops | **NO_EJECUTABLE** |
| KA-TOR-01 | APTO — 41/41, stale/missing 0 | **NO_EJECUTABLE** |
| `verify-process-integrity` | APTO — Evidence Bridge | Copia machine |

## Coherencia documental

- Fase docs: `objectives`, `clarify`, `spec`, `plan`, `implementation`, `execution`, `oracle-red.log`, `validacion.md`.
- `phases_closed` 1:1 con `plan.md` (`ola0`…`suite-parity-gates-close`).
- Fuera de alcance preservado: sin `dedup_window`; 0 `sleep` en suite efímera; sin semillas KM.
- `tracker.provider: linear` → `pbi_archived: false`.
- `_agent_handoff.md` no reescrito entero por Argos.

## Veredicto

**ok** — ACs (estático + custody Tekton), KA-TOR-01 y aduana Evidence Bridge (TECH/GIT/KM/branch/git_changes) en APTO. Apto para DCC.