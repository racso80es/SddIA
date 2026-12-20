---
feature_name: aut-305-memory-projectors
created: 2026-12-20
updated: 2026-12-20T15:45:00Z
process: feature
phase: Verificación
agent: argos
agents: argos
branch: feat/aut-305-memory-projectors
branch_name: feat/aut-305-memory-projectors
persist_ref: docs/features/aut-305-memory-projectors
tracker_provider: linear
tracker_ref: AUT-305
pbi_ref: AUT-305
document_id: PBI-MEM2-03
execution_id: dee3b5b7-5dab-4f65-afb4-5c33df003cff
refinement_execution_id: d6df734e-97a5-4b77-9fb9-329e950a413b
norm_ref: features-documentation-pattern
global: APTO
verdict: ok
approval_status: aprobado
delivery_state: ready-for-dcc
pbi_archived: false
git_manager_invoked: true
git_evidence_source: evidence-bridge-session-prosthesis_subprocess+handoff-machine+mcp-git_status
formal_execute_process: true
formal_evidence_detail: 'handoff machine prosthesis_subprocess @ 2026-12-20T15:43:23Z; formal:verify-process-integrity: OK; session TECH=APTO GIT=APTO; mcp git_status exit=0'
git_evidence_digest: 3c3de1d564f91b8ed670c717b34cb128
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
  DOC_ORACLE_GREEN: APTO
  KA_TOR_01: APTO
  DCC_PRE_PR_SUITE: APTO
oracle_evidence:
  oracle_green_log: docs/features/aut-305-memory-projectors/oracle-green.log
  custody_execution_md: docs/features/aut-305-memory-projectors/execution.md
  custody_implementation_md: docs/features/aut-305-memory-projectors/implementation.md
  verify_process_integrity: OK
  verify_compiled_capsules: OK — 41/41 binarios nativos presentes y frescos
  verify_tools_index: OK
  dcc_pre_pr_suite: exit=0; 56 passed (custody Tekton oracle-green.log)
  ka_tor_01_custody: binary_count==crate_count; stale_count=0; missing_count=0; success=true (oracle-green + execution T5)
git_changes:
  branch: feat/aut-305-memory-projectors
  base: main
  source: mcp-sddia-workspace-server.git_status+evidence-bridge
  paths:
  - SddIA/Cargo.lock
  - SddIA/Cargo.toml
  - SddIA/engine/execute-process/Cargo.toml
  - SddIA/engine/execute-process/src/engine/executor.rs
  - SddIA/engine/execute-process/src/engine/mod.rs
  - SddIA/engine/execute-process/src/engine/residual_runner.rs
  - SddIA/engine/execute-process/src/engine/memory_atom_project.rs
  - SddIA/library/codexes/codex-software-engineering/crates/sw-memory-projector/
  - docs/audits/AUT-305.md
  - docs/features/aut-305-memory-projectors/
  porcelain_observed:
  - ' M SddIA/Cargo.lock'
  - ' M SddIA/Cargo.toml'
  - ' M SddIA/engine/execute-process/Cargo.toml'
  - ' M SddIA/engine/execute-process/src/engine/executor.rs'
  - ' M SddIA/engine/execute-process/src/engine/mod.rs'
  - ' M SddIA/engine/execute-process/src/engine/residual_runner.rs'
  - ?? SddIA/engine/execute-process/src/engine/memory_atom_project.rs
  - ?? SddIA/library/codexes/codex-software-engineering/crates/sw-memory-projector/
  - ?? docs/audits/AUT-305.md
  - ?? docs/features/aut-305-memory-projectors/
blocking_findings: []
non_blocking_findings:
- Argos no re-ejecuta clippy/tests/seal en esta sesión; AC-1…AC-6, KA-TOR-01 y DCC tomados de oracle-green.log + execution.md/implementation.md (custody Tekton) + auditoría estática MCP.
- Porcelain sin docs/todos/**; pending/ vacío; kitchen sin semillas AUT-305/MEM2-03.
- Sin validated_*_sha / diff_digest rematerializados en esta sesión Argos — no inventados.
validated_base_sha: 23be72d7b60e68453b5f7596605334c87b09aa70
validated_head_sha: d575f5de302f1603ac14d014688dcdbb70f0ad1e
validated_tree_sha: 124f93f03dc1c07f114295ba7bc5cf9eca894347
diff_digest: sha256:885a20ba8a5e3b3dcc4a92f2df30f9a29ce375f90b5c541433f787698325d222
---

# Validación — aut-305-memory-projectors (`AUT-305`)

Argos / Verificación. Evidence Bridge `prosthesis_subprocess` @ `2026-12-20T15:43:23Z`: `TECH_FORMAL_EXECUTE_PROCESS=APTO`, `GIT_EVIDENCE_VIA_GIT_MANAGER=APTO` (`verify-process-integrity: OK`; digest `3c3de1d564f91b8ed670c717b34cb128`). Session inject: TECH/GIT APTO. **Global: APTO** · **verdict: ok**.

## Criterios de aceptación

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-1 | APTO | `memory_atom_project`: `Recovered` → `episodic_memory`; reemisión → `superseded` (custody Tekton T0 + `oracle-green.log` / `validacion` pre-resume) |
| AC-2 | APTO | Co-activación pasiva capsule/file → `capability_usage`; identidad vacía omitida (custody T1) |
| AC-3 | APTO | Crate `sw-memory-projector` bajo codex SE; porcelain sin cambios `sddia-core`; literales opacos (custody T3 + `implementation.md`) |
| AC-4 | APTO | `--lib` mock: 2 tests SE + 6 nativo (`InMemoryMemoryMock`); sin I/O LanceDB (custody T4) |
| AC-5 | APTO | `store_key` relativa en payload + VMI proyección `store_key` (no `store_path` absoluto); contraste VMI documentado fuera de alcance |
| AC-6 | APTO | `verify-compiled-capsules: OK — 41/41`; KA-TOR-01 parity `stale_count: 0` `missing_count: 0` `success: true` (`oracle-green.log`) |

## Aduana Evidence Bridge + KM

| Check | Estado | Nota |
|-------|--------|------|
| TECH_FORMAL_EXECUTE_PROCESS | APTO | Copia handoff machine: `formal_execute_process: true`; `verify-process-integrity: OK` |
| GIT_EVIDENCE_VIA_GIT_MANAGER | APTO | Copia bridge (`git_manager_invoked: true`; digest `3c3de1d564f91b8ed670c717b34cb128`) + `git_status` MCP (exit 0) — **sin inventar stdout** |
| RBAC_AUTHORING_KM_POLICY | APTO | Porcelain sin `docs/todos/**`; `pending/` vacío; kitchen sin semillas AUT-305/MEM2-03; Argos 0 writes KM |
| branch | APTO | Inject / cascada / `execution.md`: `feat/aut-305-memory-projectors` |
| git_changes | APTO | Superficie acotada: `memory_atom_project`, hook residual/executor, crate `sw-memory-projector`, workspace Cargo, persist_ref, `docs/audits/AUT-305.md` |

## Oráculos (cadena de custodia)

| Oráculo | Tekton (`oracle-green.log`) | Argos |
|---------|------------------------------|-------|
| `verify-process-integrity` | APTO — OK | Copia machine Evidence Bridge |
| `verify-compiled-capsules` | APTO — 41/41 frescos | Custody |
| `verify-tools-index` | APTO — OK | Custody |
| DCC / CA-12 suite | APTO — 56 passed | Custody |
| KA-TOR-01 | APTO — parity stale/missing 0 | Custody |
| ACs mock/proyector | APTO — T0–T5 cerrados | Estático MCP + custody |

## Coherencia documental

- Cascada: `objectives`, `clarify`, `spec`, `plan`, `implementation`, `execution`, `oracle-green.log`, `validacion.md`.
- `phases_closed` T0–T5 1:1 con plan/ejecución.
- Fuera de alcance preservado: M4; MEM-02…05; VMI absoluto legacy; 0 writes KM desde Tekton/Argos.
- `tracker.provider: linear` → `pbi_archived: false`.
- `_agent_handoff.md` no editado por Argos.

## Veredicto

ok — ACs (estático + custody Tekton), KA-TOR-01, DCC y aduana Evidence Bridge (TECH/GIT/KM/branch/git_changes) en APTO. Apto para DCC.