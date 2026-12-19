---
feature_name: memory-provider-selector
created: 2026-12-19
updated: 2026-12-19T15:55:33Z
process: feature
phase: Verificación
agent: argos
agents: argos
branch: feat/memory-provider-selector
branch_name: feat/memory-provider-selector
persist_ref: docs/features/memory-provider-selector
tracker_provider: linear
tracker_ref: AUT-300
pbi_ref: AUT-300
document_id: PBI-MEM-02
execution_id: 17eedbda-914f-4e89-9975-098d7a3d4ae9
norm_ref: features-documentation-pattern
global: APTO
verdict: ok
approval_status: aprobado
delivery_state: ready-for-dcc
pbi_archived: false
git_manager_invoked: true
git_evidence_source: evidence-bridge-session-prosthesis_subprocess+handoff-machine+mcp-git_status
formal_execute_process: true
formal_evidence_detail: 'handoff machine prosthesis_subprocess @ 2026-12-19T15:55:33Z; formal:verify-process-integrity: OK; session TECH=APTO GIT=APTO; mcp git_status exit=0'
git_evidence_digest: aa390d8f733797b56ffa15445b48aef6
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
  DOC_ORACLE_GREEN: APTO
  KA_TOR_01: APTO
oracle_evidence:
  oracle_green_log: docs/features/memory-provider-selector/oracle-green.log
  custody_execution_md: docs/features/memory-provider-selector/execution.md
  memory_provider_resolve_lib: 7 passed (precedence MAN-36 + ac1_oracle; custody Tekton)
  clippy_execute_process: exit=101 deuda preexistente fuera touchpoints AUT-300 (non-blocking)
  ka_tor_01_custody: binary_count==crate_count==41; missing_count=0; stale_count=0; success=true
  dcc_pre_pr_suite: exit=0
  verify_process_integrity: OK
  seal_capsules: count_ok=2 count_err=0 (execute-process, sddia-qa)
git_changes:
  branch: feat/memory-provider-selector
  base: main
  source: mcp-sddia-workspace-server.git_status+evidence-bridge
  paths:
  - SddIA/engine/execute-process/src/engine/memory_provider_resolve.rs
  - SddIA/engine/execute-process/src/engine/mod.rs
  - SddIA/engine/execute-process/src/engine/memory_evolution_ingest_core.rs
  - SddIA/engine/execute-process/src/engine/handlers/user_preference.rs
  - SddIA/engine/execute-process/src/engine/handlers/aiua_stimulus.rs
  - .dev/.env.example
  - docs/features/memory-provider-selector/
  - docs/audits/AUT-300.md
  porcelain_observed:
  - ' M docs/features/memory-provider-selector/_agent_handoff.md'
  - ?? docs/audits/AUT-300.md
blocking_findings: []
non_blocking_findings:
- 'clippy -p execute-process --lib -D warnings exit=101: deuda preexistente en crate; fuera de touchpoints AUT-300 (oracle-green.log).'
- 'cargo test -p execute-process --lib completo: 6 fallos forge_hu/forge_pbi (lab Linear project_id); módulo memory_provider_resolve 7/7 verde — no bloquean AC.'
- Argos no re-ejecuta clippy/tests/seal en esta sesión; AC-1…AC-4 oráculos tomados de oracle-green.log + execution.md (custody Tekton) + aduana Evidence Bridge.
validated_base_sha: 7553650bdd8a7be653c4a6c9624155557f1f7125
validated_head_sha: 4bd962abd25c903010fa412fd466d18f6918fb32
validated_tree_sha: 0f5b989941ef18ba45b7d76f2977ae5605c3e179
diff_digest: sha256:d0b4fabccce5b2520daf961f29bae4f330333e8d554ad0a357eaf502a51acf5d
---

# Validación — memory-provider-selector (`AUT-300`)

Argos / Verificación. Evidence Bridge `prosthesis_subprocess` @ `2026-12-19T15:55:33Z`: `TECH_FORMAL_EXECUTE_PROCESS=APTO`, `GIT_EVIDENCE_VIA_GIT_MANAGER=APTO` (`verify-process-integrity: OK`; digest `aa390d8f733797b56ffa15445b48aef6`). Session inject: TECH/GIT APTO. **Global: APTO** · **verdict: ok**.

## Criterios de aceptación

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-1 | APTO | Oráculo unitario `ac1_oracle_no_hardcoded_adapter_in_productive_surfaces`; cutover en evolution / user_preference / aiua_stimulus; custody `memory_provider_resolve` 7/7 (`oracle-green.log`). |
| AC-2 | APTO | Tests de precedencia MAN-36 SO≻instancia≻global/binding en `memory_provider_resolve::tests` (custody Tekton). |
| AC-3 | APTO | Default solo en `capability-bindings.md`; sin const default en Rust (`implementation.md` / AC-3). |
| AC-4 | APTO | Seal 2/2; KA-TOR-01 `41/41`, `stale_count:0`, `missing_count:0`, `success:true`; DCC suite exit 0; 0 DA-2 / 0 `sddia-io` (`oracle-green.log`). |

## Aduana Evidence Bridge + KM

| Check | Estado | Nota |
|-------|--------|------|
| TECH_FORMAL_EXECUTE_PROCESS | APTO | Copia handoff machine: `formal_execute_process: true`; `verify-process-integrity: OK` |
| GIT_EVIDENCE_VIA_GIT_MANAGER | APTO | Copia bridge (`git_manager_invoked: true`; digest `aa390d8f…`) + `git_status` MCP (exit 0) — **sin inventar stdout** |
| RBAC_AUTHORING_KM_POLICY | APTO | Porcelain sin `docs/todos/**`; `pending/` vacío; kitchen/DeudaTecnica sin semillas AUT-300/MEM-02; Argos 0 writes KM |
| branch | APTO | Inject / cascada / `execution.md`: `feat/memory-provider-selector` |
| git_changes | APTO | Superficie acotada: resolver + 3 call-sites + `.env.example` + persist_ref; porcelain residual handoff + `docs/audits/AUT-300.md` |

## Oráculos (cadena de custodia)

| Oráculo | Tekton (`oracle-green.log`) | Argos |
|---------|------------------------------|-------|
| `memory_provider_resolve --lib` | APTO — 7 passed | Custody |
| release `-p execute-process -p sddia-qa` | APTO — exit 0 | Custody |
| seal-capsules | APTO — 2/2 | Custody |
| KA-TOR-01 | APTO — 41/41, stale/missing 0 | Custody |
| DCC pre-PR suite | APTO — exit 0 | Custody |
| `verify-process-integrity` | APTO — Evidence Bridge | Copia machine |
| clippy execute-process | NO_APTO crate (deuda previa) | Non-blocking vs AUT-300 |

## Coherencia documental

- Cascada: `objectives`, `clarify`, `spec`, `plan`, `implementation`, `execution`, `oracle-green.log`, `validacion.md`.
- `phases_closed` T0–T4 1:1 con `plan.md` / `execution.md`.
- Fuera de alcance preservado: MEM-03…05; 0 `sddia-io`; 0 semillas KM desde Tekton/Argos.
- `tracker.provider: linear` → `pbi_archived: false`.
- `_agent_handoff.md` no editado por Argos.

## Veredicto

ok — ACs (custody Tekton), KA-TOR-01 y aduana Evidence Bridge (TECH/GIT/KM/branch/git_changes) en APTO. Apto para DCC.