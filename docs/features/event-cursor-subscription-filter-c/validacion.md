---
feature_name: event-cursor-subscription-filter-c
created: 2026-12-18
updated: 2026-12-18T17:15:00Z
process: feature
phase: Verificación
agent: argos
agents: argos
branch: feat/event-cursor-subscription-filter-c
branch_name: feat/event-cursor-subscription-filter-c
persist_ref: docs/features/event-cursor-subscription-filter-c
tracker_provider: linear
tracker_ref: AUT-291
document_id: AUT-291
execution_id: a1072529-0ace-486b-b526-67431c859753
norm_ref: features-documentation-pattern
global: APTO
verdict: ok
approval_status: aprobado
delivery_state: ready-for-dcc
pbi_archived: false
git_manager_invoked: true
git_evidence_source: evidence-bridge-prosthesis_subprocess+handoff-machine+mcp-git_status
formal_execute_process: true
formal_evidence_detail: 'verify-process-integrity: OK'
evidence_bridge_notes: handoff-git-apto; git_evidence_digest=95326cb2c887be8c0a9dab64629b5655; session TECH=APTO GIT=APTO notes=(none)
git_evidence_digest: 95326cb2c887be8c0a9dab64629b5655
phases_closed:
- ola0_red_oracles_aut291
- core_subscribe_contract_mock_suite
- redb_seq_subscribe
- cli_subscribe_query_fix_f5
- vaccines_gates_kator_doc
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
  AC-6: APTO
blocking_findings: []
non_blocking_findings:
- 'clippy -D warnings: deuda previa en sddia-core/cycle_artifact_store (2 hallazgos ajenos); Canal 2 sin warnings nuevos (oracle-green.log)'
git_changes:
  branch: feat/event-cursor-subscription-filter-c
  base: main
  source: evidence-bridge+implementation.md+execution.md+mcp-git_status
  paths:
  - SddIA/engine/execute-process/src/engine/eda_contract_parity.rs
  - SddIA/engine/execute-process/src/engine/event_store_query.rs
  - SddIA/engine/execute-process/src/main.rs
  - SddIA/infrastructure/adapters/redb_event_adapter/src/lib.rs
  - SddIA/sddia-core/src/ports/event_manager/contract.rs
  - SddIA/sddia-core/src/ports/event_manager/contract_suite.rs
  - SddIA/sddia-core/src/ports/event_manager/event_query.rs
  - SddIA/sddia-core/src/ports/event_manager/memory_mock.rs
  - SddIA/sddia-core/src/ports/event_manager/mod.rs
  - SddIA/sddia-core/src/ports/event_manager/port.rs
  - SddIA/engine/execute-process.md
  - docs/audits/AUT-291.md
  - docs/features/event-cursor-subscription-filter-c/
validated_base_sha: 18349be9237b21f1213d525b4e10fd27aae342b1
validated_head_sha: bcbe9cfb74861e076ddd6969f6a61a16c5ef1777
validated_tree_sha: a6286554c0437e60e6e2e77e14d65b03f4e6af0e
diff_digest: sha256:238dab76970ba521fad4e4ac435ec805aa61ab1aaa98a6bd9b44fc1c8c641567
---

# Validación — event-cursor-subscription-filter-c (`AUT-291`)

Argos / Verificación. Evidence Bridge `prosthesis_subprocess` @ `2026-12-18T17:13:28Z`: `TECH_FORMAL_EXECUTE_PROCESS=APTO`, `GIT_EVIDENCE_VIA_GIT_MANAGER=APTO` (`verify-process-integrity: OK`; digest `95326cb2c887be8c0a9dab64629b5655`). **Global: APTO** · `verdict: ok`.

## Evidence Bridge (R1 / R2 / R3)

Copia del bloque machine en `_agent_handoff.md` + Runtime evidence (session) — **sin inventar stdout**:

| Campo | Valor |
|-------|-------|
| `schema` | `kalma2-agent-runtime-evidence/v1` |
| `source` | `prosthesis_subprocess` |
| `materialized_at` | `2026-12-18T17:13:28Z` |
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** |
| `formal_execute_process` | `true` |
| `git_manager_invoked` | `true` |
| `formal_evidence_detail` | `verify-process-integrity: OK` |
| `git_evidence_digest` | `95326cb2c887be8c0a9dab64629b5655` |
| `notes` | `(none)` — session; bridge sin notes |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** — `docs/todos/pending/` vacío; kitchen/DeudaTecnica sin semillas AUT-291; Tekton/Argos 0 writes KM ilegítimos |

## Criterios de aceptación

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-1 | APTO | DTOs + default `subscribe_events` + tests mock (`implementation.md`; `oracle-green.log`) |
| AC-2 | APTO | `aut291_subscribe_suite_memory_mock` + `aut291_subscribe_suite_redb_ephemeral` OK |
| AC-3 | APTO | `cursor_out_of_range` / InvalidRequest (`implementation.md`) |
| AC-4 | APTO | adapters compilan; default en FS/External/Recording; `cargo check` crates tocados OK |
| AC-5 | APTO | CLI `--subscribe-events` + fix `_family` / `list_events`; io_contracts cápsula |
| AC-6 | APTO | `eda_contract_parity` 6 passed; KA-TOR-01 `41/41` `stale_count: 0` `success: true`; seal `count_ok: 12` |

## branch / git_changes

| Check | Estado | Evidencia |
|-------|--------|-----------|
| `branch` | APTO | inject `feat/event-cursor-subscription-filter-c` ≡ frontmatter docs de fase + oracle-green |
| `git_changes` | APTO | Touchpoints `implementation.md` + `persist_ref`; bridge GIT APTO |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | APTO | Evidence Bridge `prosthesis_subprocess` (copia); digest `95326cb2…` |

MCP `git_status` (stdout cápsula, sin inventar):

- `M` `SddIA/engine/execute-process/src/engine/eda_contract_parity.rs`
- `M` `SddIA/engine/execute-process/src/engine/event_store_query.rs`
- `M` `SddIA/engine/execute-process/src/main.rs`
- `M` `SddIA/infrastructure/adapters/redb_event_adapter/src/lib.rs`
- `M` `SddIA/sddia-core/src/ports/event_manager/{contract,contract_suite,event_query,memory_mock,mod,port}.rs`
- `??` `SddIA/engine/execute-process.md`
- `??` `docs/audits/AUT-291.md`
- `??` `docs/features/event-cursor-subscription-filter-c/`

Sin `validated_*_sha` / `diff_digest` rematerializados en esta sesión Argos — **no inventados**.

## Notas

- Argos **no** escribe bajo `docs/todos/`.
- Fases `plan.md` todas `status: done`; `execution.md` `phases_closed` 1:1.
- Clippy: deuda previa ajena en `cycle_artifact_store` — no bloqueante para Canal 2.
- Tracker `linear`: `pbi_archived: false`; cierre issue = DCC/`state_map.done`.