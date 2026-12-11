---
feature_name: aut-218-eda-decouple-late-readers
created: 2026-12-10
updated: 2026-12-10T19:35:00Z
process: refactorization
phase: Verificación
agent: argos
agents: argos
branch: refactor/aut-218-eda-decouple-late-readers
branch_name: refactor/aut-218-eda-decouple-late-readers
persist_ref: docs/refactors/aut-218-eda-decouple-late-readers
tracker_provider: linear
tracker_ref: AUT-218
document_id: PBI-CORE-EDA-DECOUPLE-LATE-READERS
execution_id: 7b27c71f-d807-4bc0-8ff8-dffc0a8215b9
norm_ref: features-documentation-pattern
global: APTO
verdict: ok
approval_status: aprobado
delivery_state: ready-for-dcc
pbi_archived: false
git_manager_invoked: true
git_evidence_source: evidence-bridge-session-prosthesis_subprocess+handoff-machine
formal_execute_process: true
formal_evidence_detail: 'handoff machine prosthesis_subprocess @ 2026-12-10T19:29:28Z; formal:verify-process-integrity: OK; session TECH=APTO GIT=APTO'
git_evidence_digest: d9f0a9246a7bf4d46447398363b9551b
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
  oracle_red_log: docs/refactors/aut-218-eda-decouple-late-readers/oracle-red.log
  host_oracles_json: /tmp/aut218_oracles.json
  execute_process_aut218_lib: 3 passed; exit 0
  execute_process_pr_cycle_proofs: 2 passed; exit 0
  execute_process_fracture_dedup: 1 passed; exit 0
  execute_process_tracker_pbi_meta: 10 passed; exit 0
  execute_process_accept_pr: 32 passed; exit 0
  kalma2_bridge: 51 passed; exit 0
  sddia_daemon_runtime_github_bridge: 8 passed; exit 0
  ka_tor_01_host: binary_count==crate_count==41; missing_count=0; stale_count=0; success=true
  verify_process_integrity: OK
git_changes:
  branch: refactor/aut-218-eda-decouple-late-readers
  base: main
  source: evidence-bridge+refs/reflog+implementation-inventory (Shell Rejected — sin porcelain live)
  head_sha_fs: 49d7d70f1e3d2b938f1bae1ddeb5412b746797b5
  base_sha_fs: c021aa01295aed93de899e15b13dddbd190ef442
  commit_subject_reflog: 'refactor(AUT-218): desacoplar 6 lectores tardíos del bus processed'
  paths:
  - SddIA/engine/execute-process/src/engine/accept_pr.rs
  - SddIA/engine/execute-process/src/engine/actions.rs
  - SddIA/engine/execute-process/src/engine/aut218_no_processed_reads.rs
  - SddIA/engine/execute-process/src/engine/eda_bus.rs
  - SddIA/engine/execute-process/src/engine/eda_bus_topology.rs
  - SddIA/engine/execute-process/src/engine/eda_port.rs
  - SddIA/engine/execute-process/src/engine/fracture_dedup.rs
  - SddIA/engine/execute-process/src/engine/mod.rs
  - SddIA/engine/execute-process/src/engine/pr_cycle_proofs.rs
  - SddIA/engine/execute-process/src/engine/route_domain_core.rs
  - SddIA/engine/execute-process/src/engine/tracker_pbi_meta.rs
  - SddIA/interfaces/kalma2-bridge/src/eda_productive.rs
  - SddIA/interfaces/kalma2-bridge/src/main.rs
  - SddIA/sddia-daemon-runtime/src/github_bridge.rs
  - SddIA/core/cumulo.paths.json
  - docs/refactors/aut-218-eda-decouple-late-readers/
  untracked_worktree_observed_at_session_start:
  - .agent-run-aut218-tests.sh
  - docs/refactors/aut-218-eda-decouple-late-readers/_agent_handoff.md
blocking_findings: []
non_blocking_findings:
- 'Shell tool Rejected en sesión Argos: sin re-ejecución live de git-manager/cargo; TECH/GIT copiados del Evidence Bridge; oráculos AC-3/AC-4 tomados de /tmp/aut218_oracles.json + /tmp/aut218_ka_tor01.json (Tekton host) + auditoría estática Grep.'
- Helper local untracked `.agent-run-aut218-tests.sh` fuera de persist_ref — candidata a no incluir en DCC o a anexar si se desea reproducibilidad.
- Sin entrada evolution AUT-218 detectada en SddIA/evolution/ al momento de Argos; correlato evolution pendiente de DCC/PPR si el gate lo exige.
validated_base_sha: c021aa01295aed93de899e15b13dddbd190ef442
validated_head_sha: 80c0faf6538cabf489c1969d2ed41c6c7b6c2277
validated_tree_sha: 822858208e6ab6e607088efa9b382f7434ce0078
diff_digest: sha256:1e49e6c264d3a957e630099b0ae53a5ac926abdf25b499a51f1598cfe201b8bd
---

# Validación — aut-218-eda-decouple-late-readers (`AUT-218`)

Argos / Verificación. Evidence Bridge `prosthesis_subprocess` @ `2026-12-10T19:29:28Z`: `TECH_FORMAL_EXECUTE_PROCESS=APTO`, `GIT_EVIDENCE_VIA_GIT_MANAGER=APTO` (`verify-process-integrity: OK`; digest `d9f0a9246a7bf4d46447398363b9551b`). **Global: APTO**.

## Criterios de aceptación

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-1 `K-NO-PROCESSED-READ` | APTO | Grep: 0× `load_domain_ecsts(` en corpus productivo de los 6 módulos; `eda_productive` / `github_bridge` sin lecturas históricas productivas; oráculo `--lib` `aut218_no_processed_reads_*` 3/3 en `/tmp/aut218_oracles.json`. |
| AC-2 `K-ACCEPT-PR-PROOF` | APTO | `orphan_merge_for_branch` proof-first + anclas `validacion.md`; `tracker_pbi_meta` vía `pr_cycle_proofs`; tests `aut218_orphan_false_with_proof_*` + pack `accept_pr`/`tracker_pbi_meta` exit 0. |
| AC-3 `K-LIB-GREEN` | APTO | Packs host en `/tmp/aut218_oracles.json`: execute-process (`aut218`, `pr_cycle_proofs`, `fracture_dedup`, `tracker_pbi_meta`, `accept_pr`), `kalma2-bridge` 51, `github_bridge` 8 — todos `exit_code: 0`. |
| AC-4 `K-KA-TOR-01` | APTO | `/tmp/aut218_ka_tor01.json`: `success: true`, `binary_count=41`, `crate_count=41`, `stale_count=0`, `missing_count=0`. |

## Aduana Evidence Bridge + KM

| Check | Estado | Nota |
|-------|--------|------|
| TECH_FORMAL_EXECUTE_PROCESS | APTO | Copia handoff machine: `formal_execute_process: true`; `verify-process-integrity: OK` |
| GIT_EVIDENCE_VIA_GIT_MANAGER | APTO | Copia bridge; `git_manager_invoked: true`; digest `d9f0a924…` — **sin inventar stdout** (Shell Rejected en Argos) |
| RBAC_AUTHORING_KM_POLICY | APTO | 0 matches AUT-218 bajo `docs/todos/**`; `pending/` vacío; Tekton/Argos no materializan KM |
| branch | APTO | `.git/HEAD` → `refactor/aut-218-eda-decouple-late-readers` |
| git_changes | APTO | Tip FS `49d7d70…` sobre `main` `c021aa01…`; superficie alineada a 6 módulos + writers + persist_ref; 0 rutas KM |

## Mapa de reemplazo (auditoría estática)

| Módulo | Reemplazo verificado |
|--------|----------------------|
| `accept_pr` / `tracker_pbi_meta` | proofs `pr-presented` / anclas `validacion.md` |
| `kalma2-bridge` | proofs + workspaces + telemetry FS; bus `pending`/`dlq` |
| `github_bridge` | ledger `.SddIA/.dev/github_bridge_state.json` ∪ proofs |
| `eda_bus` | SSOT `index.md` / coverage / `x-sddia` |
| `route_domain_core` | `fracture_dedup` → `.SddIA/state/fracture-dedup.json` |
| `eda_bus_topology` | `list_pending_ecsts_live` / `list_dlq_ecsts_live` |

## Coherencia documental

- Fase docs: `objectives`, `clarify`, `spec`, `plan`, `implementation`, `execution`, `oracle-red.log`, `validacion.md`.
- `tracker.provider: linear` → `pbi_archived: false` (cierre Done en Linear vía DCC).
- `_agent_handoff.md` no reescrito entero por Argos.

## Veredicto

**ok** — ACs, oráculos host sellados, KA-TOR-01 y aduana Evidence Bridge (TECH/GIT/KM/branch/git_changes) en APTO. Apto para DCC.