---
feature_name: aut-220
created: 2026-12-11
updated: 2026-12-11T08:20:00Z
process: refactorization
phase: Verificación
agent: argos
agents: argos
branch: refactor/aut-220
branch_name: refactor/aut-220
persist_ref: docs/refactors/aut-220
tracker_ref: AUT-220
document_id: PBI-CORE-REDB-OPEN-LOCK-AND-WATCHER-SWEEP
execution_id: 56c855e5-9e47-4b9e-b669-f3cab8574109
norm_ref: features-documentation-pattern
global: APTO
verdict: ok
approval_status: aprobado
delivery_state: ready-for-dcc
pbi_archived: false
git_manager_invoked: true
git_evidence_source: evidence-bridge-session-prosthesis_subprocess+handoff-machine+mcp-git_status
formal_execute_process: true
formal_evidence_detail: 'handoff machine prosthesis_subprocess @ 2026-12-11T08:19:46Z; formal:verify-process-integrity: OK; session TECH=APTO GIT=APTO notes=handoff-git-apto'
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
  DOC_OBJECTIVES: APTO
  DOC_CLARIFY: APTO
  DOC_SPEC: APTO
  DOC_PLAN: APTO
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  DOC_ORACLE_RED_FILE: APTO
  KA_TOR_01: APTO
oracle_evidence:
  oracle_red_log: docs/refactors/aut-220/oracle-red.log
  redb_event_adapter_lib: 2 passed (aut220_open_idempotent_reopen_and_read_no_extra_writes); exit 0
  sddia_daemon_runtime_lib: 26 passed; exit 0
  event_watcher_lib: 4 passed; exit 0
  execute_process_store_lock_contention: 1 passed; exit 0
  execute_process_creates_topology_and_skips_smoke: 1 passed; exit 0
  ka_tor_01: binary_count==crate_count==41; missing_count=0; stale_count=0; success=true
  verify_process_integrity: OK
git_changes:
  branch: refactor/aut-220
  base: main
  source: evidence-bridge+mcp-git_status+implementation-inventory
  mcp_git_status_stdout: |
     M docs/audits/AUT-220.md
     M docs/refactors/aut-220/clarify.md
     M docs/refactors/aut-220/execution.md
     M docs/refactors/aut-220/implementation.md
     M docs/refactors/aut-220/objectives.md
     M docs/refactors/aut-220/plan.md
     M docs/refactors/aut-220/spec.md
    ?? docs/refactors/aut-220/_agent_handoff.md
  paths_productive_in_tree:
  - SddIA/infrastructure/adapters/redb_event_adapter/src/lib.rs
  - SddIA/sddia-event-manager-host/src/lib.rs
  - SddIA/engine/execute-process/src/core/store_lock_contention.rs
  - SddIA/sddia-daemon-runtime/src/lib.rs
  - SddIA/sddia-daemon-runtime/src/eda_sweep.rs (deleted)
  - SddIA/engine/execute-process/src/engine/handlers/instance_creator.rs
  - SddIA/engine/execute-process/src/engine/handlers/instance_health_verify.rs
  - SddIA/engine/execute-process/tests/instance_creator.rs
  - SddIA/scripts/sddia-installer.sh
  - .SddIA/systemd/sddia-event-sweeper@.service (deleted)
  - SddIA/daemons/event-watcher/src/lib.rs
  - SddIA/daemons/event-watcher/src/hygiene.rs
  - SddIA/daemons/event-watcher/src/main.rs
  - docs/refactors/aut-220/
blocking_findings: []
non_blocking_findings:
- 'Tekton: cargo build --release -p event-watcher vía run_check → CERBERO_DENY (executable not in whitelist); no bloquea — KA-TOR-01 stale_count=0/missing_count=0.'
- 'Worktree sucio solo docs persist_ref + docs/audits/AUT-220.md + _agent_handoff.md untracked; código productivo T1–T4 ya en árbol (ausente del porcelain).'
---

# Validación — aut-220 (`AUT-220`)

Argos / Verificación. Evidence Bridge `prosthesis_subprocess` @ `2026-12-11T08:19:46Z`: `TECH_FORMAL_EXECUTE_PROCESS=APTO`, `GIT_EVIDENCE_VIA_GIT_MANAGER=APTO` (`verify-process-integrity: OK`; notes `handoff-git-apto`). **Global: APTO**.

## Criterios de aceptación

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-1 `K-OPEN-IDEMPOTENT` | APTO | `-p sddia-infrastructure-redb-event --lib`: `aut220_open_idempotent_reopen_and_read_no_extra_writes` ok (2/2). |
| AC-2 `K-PODA-SWEEP` | APTO | `eda_sweep.rs` ausente en `sddia-daemon-runtime/src/`; `-p sddia-daemon-runtime --lib` 26/26. |
| AC-3 `K-BAJA-SWEEPER` | APTO | Sin `sddia-event-sweeper@.service` en `.SddIA/systemd/`; `creates_topology_and_skips_smoke` ok. |
| AC-4 `K-WATCHER-HYGIENE` | APTO | `event-watcher` `hygiene.rs` + `tick` sweep→maintain; `-p event-watcher --lib` 4/4. |
| AC-5 `K-FAILSOFT-LOCK` | APTO | Host classifier + backoff; `-p execute-process --lib store_lock_contention` 1/1; `lock_message_classified` en hygiene. |
| AC-6 `K-LIB-GREEN` | APTO | Suites `-p` anteriores verdes + KA-TOR-01 `41/41`, `stale_count=0`, `missing_count=0`. |

## Aduana Evidence Bridge + KM

| Check | Estado | Nota |
|-------|--------|------|
| TECH_FORMAL_EXECUTE_PROCESS | APTO | Copia handoff machine prótesis: `formal_execute_process: true`; `verify-process-integrity: OK` |
| GIT_EVIDENCE_VIA_GIT_MANAGER | APTO | Copia bridge; `git_manager_invoked: true`; notes `handoff-git-apto` — sin inventar stdout; MCP `git_status` exit 0 (cápsula nativa) |
| RBAC_AUTHORING_KM_POLICY | APTO | Sin writes KM de esta entrega bajo `docs/todos/**`; `pending/` vacío; Tekton/Argos no materializan semillas |
| branch | APTO | `.git/HEAD` → `ref: refs/heads/refactor/aut-220` |
| git_changes | APTO | Porcelain MCP: solo docs `docs/refactors/aut-220/*` + audit; productiva ya tipada; 0 rutas KM |

## Coherencia documental

- Fase docs: `objectives`, `clarify`, `spec`, `plan`, `implementation`, `execution`, `oracle-red.log`, `validacion.md`.
- `phases_closed` 6/6 alineados a `plan.md` (`ola0`…`t-close-lib-validacion`); `phases_open: []`.
- `_agent_handoff.md` no reescrito entero por Argos.

## Veredicto

**ok** — ACs, oráculos MCP revalidados, KA-TOR-01 y aduana Evidence Bridge (TECH/GIT/KM/branch/git_changes) en APTO. Apto para DCC.
