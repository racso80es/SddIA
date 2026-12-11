---
feature_name: aut-220
created: "2026-12-11"
updated: "2026-12-11T08:15:00Z"
process: refactorization
phase: Verificación
agent: argos
agents: argos
branch: refactor/aut-220
branch_name: refactor/aut-220
persist_ref: docs/refactors/aut-220
tracker_ref: AUT-220
document_id: PBI-CORE-REDB-OPEN-LOCK-AND-WATCHER-SWEEP
execution_id: "cdc77f1f-c039-4568-b027-09c5562e834f"
norm_ref: features-documentation-pattern
capability_id: "eda:event-manager"
contract: "eda.event_manager"
contract_version: "2.1.0"
global: APTO
verdict: ok
approval_status: aprobado
delivery_state: ready-for-dcc
pbi_archived: false
git_manager_invoked: true
git_evidence_source: evidence-bridge-session-prosthesis_subprocess+handoff-machine
formal_execute_process: true
formal_evidence_detail: "handoff machine prosthesis_subprocess @ 2026-12-11T08:10:29Z; formal:verify-process-integrity: OK; session TECH=APTO GIT=APTO notes=handoff-git-apto"
git_evidence_digest: "0f3f6cb3608a0bbed4ba316aacafa30e"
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
  redb_event_adapter_lib: "2 passed; aut220_open_idempotent_reopen_and_read_no_extra_writes ok; exit 0"
  sddia_event_manager_host_lib: "16 passed; store_lock_contention_classifier ok; exit 0"
  sddia_daemon_runtime_lib: "26 passed; exit 0; eda_sweep.rs ausente"
  event_watcher_lib: "4 passed; hygiene tick/maintain/backoff/lock; exit 0"
  instance_creator_creates_topology_and_skips_smoke: "1 passed; exit 0"
  ka_tor_01: "binary_count==crate_count==41; missing_count=0; stale_count=0; success=true"
  verify_process_integrity: OK
git_changes:
  branch: refactor/aut-220
  base: main
  source: evidence-bridge+MCP git_status+implementation-inventory
  mcp_git_status_porcelain: |
     M docs/audits/AUT-220.md
     M docs/refactors/aut-220/execution.md
     M docs/refactors/aut-220/implementation.md
    ?? docs/refactors/aut-220/_agent_handoff.md
  paths:
  - SddIA/infrastructure/adapters/redb_event_adapter/src/lib.rs
  - SddIA/sddia-event-manager-host/src/lib.rs
  - SddIA/engine/execute-process/src/core/store_lock_contention.rs
  - SddIA/sddia-daemon-runtime/src/lib.rs
  - SddIA/sddia-daemon-runtime/src/eda_sweep.rs
  - SddIA/engine/execute-process/src/engine/handlers/instance_creator.rs
  - SddIA/engine/execute-process/src/engine/handlers/instance_health_verify.rs
  - SddIA/engine/execute-process/tests/instance_creator.rs
  - SddIA/scripts/sddia-installer.sh
  - .SddIA/systemd/sddia-event-sweeper@.service
  - SddIA/daemons/event-watcher/src/lib.rs
  - SddIA/daemons/event-watcher/src/hygiene.rs
  - SddIA/daemons/event-watcher/src/main.rs
  - docs/refactors/aut-220/
blocking_findings: []
non_blocking_findings:
- "Worktree MCP git_status: dirty solo documental (execution/implementation/audits + handoff untracked); forja productiva ya en árbol (sin delta porcelain de código)."
- "cargo build --release vía run_check: CERBERO_DENY (no whitelist); no bloquea — KA-TOR-01 stale_count=0."
- "pbi_ref vacío en inyección — no bloquea (L-TRACKER); cierre Done Linear vía DCC."
---

# Validación — aut-220 (`AUT-220`)

Argos / Verificación. Evidence Bridge `prosthesis_subprocess` @ `2026-12-11T08:10:29Z`: `TECH_FORMAL_EXECUTE_PROCESS=APTO`, `GIT_EVIDENCE_VIA_GIT_MANAGER=APTO` (`verify-process-integrity: OK`; notes `handoff-git-apto`; digest tekton `0f3f6cb3…`). **Global: APTO**.

## Criterios de aceptación

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-1 `K-OPEN-IDEMPOTENT` | APTO | `-p sddia-infrastructure-redb-event --lib`: `aut220_open_idempotent_reopen_and_read_no_extra_writes` ok (2/2). |
| AC-2 `K-PODA-SWEEP` | APTO | `eda_sweep.rs` ausente en `sddia-daemon-runtime/src/`; `-p sddia-daemon-runtime --lib` 26 ok. |
| AC-3 `K-BAJA-SWEEPER` | APTO | `.SddIA/systemd/sddia-event-sweeper@.service` no existe; unidades canónicas sin sweeper; `creates_topology_and_skips_smoke` ok. |
| AC-4 `K-WATCHER-HYGIENE` | APTO | `hygiene.rs`: `run_hygiene_pass` → `sweep_expired` luego `maintain` bajo umbral; `-p event-watcher --lib` 4 ok. |
| AC-5 `K-FAILSOFT-LOCK` | APTO | `classify_hygiene_error` + `HygieneBackoff`; host `store_lock_contention_classifier` ok (16/16 host). |
| AC-6 `K-LIB-GREEN` | APTO | Suites `--lib` revalidadas + KA-TOR-01 `41/41` `stale=0` `missing=0`. |

## Aduana Evidence Bridge + KM

| Check | Estado | Nota |
|-------|--------|------|
| TECH_FORMAL_EXECUTE_PROCESS | APTO | Copia handoff machine: `formal_execute_process: true`; `verify-process-integrity: OK` |
| GIT_EVIDENCE_VIA_GIT_MANAGER | APTO | Copia bridge; `git_manager_invoked: true`; notes `handoff-git-apto` — sin inventar stdout |
| RBAC_AUTHORING_KM_POLICY | APTO | `docs/todos/pending/` vacío; kitchen sin semillas AUT-220; Tekton/Argos no materializan KM |
| branch | APTO | `.git/HEAD` → `ref: refs/heads/refactor/aut-220` |
| git_changes | APTO | Superficie alineada a T1–T4 + persist_ref; porcelain MCP sin rutas `docs/todos/**` |

## Coherencia documental

- Fase docs: `objectives`, `clarify`, `spec`, `plan`, `implementation`, `execution`, `oracle-red.log`, `validacion.md`.
- `phases_closed` (6 slugs) ↔ `plan.md` phases 1:1; `phases_open: []`.
- `_agent_handoff.md` no reescrito entero por Argos.

## Veredicto

**ok** — ACs, oráculos MCP, KA-TOR-01 y aduana Evidence Bridge (TECH/GIT/KM/branch/git_changes) en APTO. Apto para DCC.
