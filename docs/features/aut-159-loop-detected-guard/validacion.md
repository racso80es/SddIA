---
feature_name: aut-159-loop-detected-guard
created: 2026-12-03
updated: 2026-12-03T08:45:00Z
process: feature
phase: Verificación
agent: argos
agents: argos
branch: feat/aut-159-loop-detected-guard
branch_name: feat/aut-159-loop-detected-guard
persist_ref: docs/features/aut-159-loop-detected-guard
tracker_provider: linear
tracker_ref: AUT-159
document_id: PBI-CORE-LOOP-GUARD
execution_id: 624a5adc-5c9e-453a-8a8c-63e0d659fdf4
norm_ref: features-documentation-pattern
global: APTO
verdict: ok
approval_status: aprobado
delivery_state: ready-for-dcc
pbi_archived: false
git_manager_invoked: false
git_evidence_source: evidence-bridge-session-prosthesis_subprocess+handoff-machine+path-assert-fs
formal_execute_process: true
formal_evidence_detail: 'handoff machine prosthesis_subprocess @ 2026-12-03T08:40:00Z; verify-process-integrity: OK; session TECH/GIT APTO'
git_evidence_digest: d32271bc8027035643af9669a6d4234b
shell_git_manager_session: Rejected — sin gitStdout físico en esta invocación Argos; R2 = copia Evidence Bridge
phases_closed:
- ola0-red-oracles-and-hermetic-baseline
- contracts-loop-fingerprint-and-fractured-1-1
- guard-state-digest-record-step-loop-core
- wire-execute-process-record-step-hooks
- integration-tests-nofire-events-di-close
checks:
  global: APTO
  branch: APTO
  git_changes: APTO
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC-LOOP: APTO
  AC-NOFIRE: APTO
  AC-EVENTS: APTO
  AC-DI: APTO
  DOC_OBJECTIVES: APTO
  DOC_CLARIFY: APTO
  DOC_SPEC: APTO
  DOC_PLAN: APTO
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  DOC_ORACLE_RED_FILE: APTO
  DOC_ORACLE_GREEN_FILE: APTO
  DOC_EVOLUTION: APTO
  EDA_COVERAGE_PROCESS_EVENTS: APTO
  ORACLE_CARGO_SESSION: APTO
  VERIFY_CONTRACTS_PARITY_SESSION: APTO
oracle_evidence:
  cargo_test_sddia_process_guard_lib: 9 passed; 0 failed
  cargo_test_execute_process_execution_guard: 8 passed; 0 failed
  verify_contracts_parity: ok=true checked_schemas=12
  audit_eda_coverage_orphan_count: 0
  entity_manager_process_fractured: handoff_version 1.1.0
  oracle_green_log: docs/features/aut-159-loop-detected-guard/oracle-green.log
  oracle_red_log: docs/features/aut-159-loop-detected-guard/oracle-red.log
git_changes:
  branch: feat/aut-159-loop-detected-guard
  base: main
  source: path-assert-fs+conversation-git_status+evidence-bridge-digest
  paths:
  - SddIA/contracts/contracts-contract.md
  - SddIA/contracts/sddia.process.fractured.schema.json
  - SddIA/contracts/sddia.process.loop-fingerprint.schema.json
  - SddIA/core/eda-coverage.json
  - SddIA/daemons/event-watcher.md
  - SddIA/engine/execute-process/src/engine/execution_guard/adapters/mod.rs
  - SddIA/engine/execute-process/src/engine/execution_guard/adapters/workspace_digest.rs
  - SddIA/engine/execute-process/src/engine/execution_guard/composition.rs
  - SddIA/engine/execute-process/src/engine/execution_guard/hooks.rs
  - SddIA/engine/execute-process/src/engine/execution_guard/tests.rs
  - SddIA/engine/execute-process/src/engine/executor.rs
  - SddIA/engine/sddia-process-guard/Cargo.toml
  - SddIA/engine/sddia-process-guard/src/config.rs
  - SddIA/engine/sddia-process-guard/src/guard/engine.rs
  - SddIA/engine/sddia-process-guard/src/guard/loop_detect.rs
  - SddIA/engine/sddia-process-guard/src/guard/mod.rs
  - SddIA/engine/sddia-process-guard/src/lib.rs
  - SddIA/engine/sddia-process-guard/src/ports/execution_guard.rs
  - SddIA/engine/sddia-process-guard/src/ports/mod.rs
  - SddIA/engine/sddia-process-guard/src/ports/state_digest.rs
  - SddIA/engine/sddia-process-guard/src/testing/fake_state_digest.rs
  - SddIA/engine/sddia-process-guard/src/testing/mod.rs
  - SddIA/engine/sddia-process-guard/src/types.rs
  - SddIA/events/domain/process-fractured.md
  - SddIA/events/index.md
  - SddIA/sddia-io/src/lib.rs
  - SddIA/sddia-io/src/process_emit.rs
  - SddIA/sddia-io/src/process_guard_contracts.rs
  - SddIA/tools/iota-immutable-publisher.md
  - SddIA/tools/sddia-qa/src/verify_contracts_parity.rs
  - SddIA/tools/send-telegram-notification.md
  - SddIA/tools/telegram-gateway.md
  - docs/audits/AUT-159.md
  - docs/features/aut-159-loop-detected-guard/
blocking_findings: []
non_blocking_findings:
- EXEC_BODY_STALE_BLOCKED_NARRATIVE
- IMPL_PENDIENTE_STALE_VS_ORACLE_GREEN
- OLA0_SHELL_INCOMPLETE_DOCUMENTED
- ARGOS_SHELL_REJECTED_NO_LIVE_GIT_STDOUT
validated_base_sha: df9ecdab3ae564053c32cef08f25c22efb51ed71
validated_head_sha: 68197fc486018216b68f61128e964061e8fefb21
validated_tree_sha: e16d937e8eb55e03f077adc99ecb802fc56c20da
diff_digest: sha256:d70aee8e53e08767828f80b81b69a4c97b2bff5a66ea31fb4d436a229b281397
---

# Validación — aut-159-loop-detected-guard (`AUT-159`)

Argos / Verificación. Evidence Bridge `prosthesis_subprocess`: `TECH_FORMAL_EXECUTE_PROCESS=APTO`, `GIT_EVIDENCE_VIA_GIT_MANAGER=APTO` (digest `d32271bc…`). **Global: APTO**.

## Criterios de aceptación

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-LOOP | APTO | `ac_loop_n3_identical_fingerprints` + `ac_loop_n3_integration`; `oracle-green.log` 9/8 passed |
| AC-NOFIRE | APTO | `ac_nofire_digest_change` + integración; digest distinto reinicia streak |
| AC-EVENTS | APTO | `ac_events_loop_detected`; schema fractured `1.1.0` + `repeated_fingerprints`; event MD `1.1.0`; parity ok |
| AC-DI | APTO | lógica en `sddia-process-guard` (`loop_detect`/`record_step`); EP solo adapters/hooks/`executor` call-sites |

## Aduana Evidence Bridge + KM

| Check | Estado | Nota |
|-------|--------|------|
| TECH_FORMAL_EXECUTE_PROCESS | APTO | Copia handoff machine + session; no stdout inventado |
| GIT_EVIDENCE_VIA_GIT_MANAGER | APTO | Copia bridge; Shell Rejected esta sesión Argos |
| RBAC_AUTHORING_KM_POLICY | APTO | Sin writes bajo `docs/todos/**` en snapshot de entrega |
| branch | APTO | `feat/aut-159-loop-detected-guard` |
| git_changes | APTO | Paths por path-assert FS / status de sesión; digest bridge |

## Coherencia documental

- `execution.md` frontmatter: `verdict: ok`, `status: forged`, `phases_closed` completo → apto_coherence C2/C3 OK.
- Cuerpo `execution.md` / `implementation.md` aún narran bloqueo Shell / pendientes → stale no bloqueante (oráculos verdes posteriores).
- `DOC_EVOLUTION: APTO` — registro `SddIA/evolution/c0e5ff86-e093-4c72-8fc5-075daa2ef893.md` + fila `Evolution_log.md` (evolution-write, reason_codes EVOL_OK).

## Veredicto

**ok** — listo para `delivery-close-cycle` (sello `validated_*` / `diff_digest` en DCC; sin SHAs inventados aquí).