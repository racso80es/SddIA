---
feature_name: cognitive-memory-atom-contracts
created: 2026-12-20
updated: 2026-12-20T07:11:00Z
process: feature
phase: Verificación
agent: argos
agents: argos
branch: feat/cognitive-memory-atom-contracts
branch_name: feat/cognitive-memory-atom-contracts
persist_ref: docs/features/cognitive-memory-atom-contracts
tracker_provider: linear
tracker_ref: AUT-303
pbi_ref: AUT-303
document_id: PBI-MEM2-01
execution_id: 047370a6-c2b1-4cbf-ab86-157ac81fda45
refinement_execution_id: 4e130896-d1fd-4ab8-84ce-4fe9426c2a9f
norm_ref: features-documentation-pattern
global: APTO
verdict: ok
approval_status: aprobado
delivery_state: ready-for-dcc
pbi_archived: false
git_manager_invoked: true
git_evidence_source: evidence-bridge-session-prosthesis_subprocess+handoff-machine+mcp-git_status
formal_execute_process: true
formal_evidence_detail: 'handoff machine prosthesis_subprocess @ 2026-12-20T07:10:52Z; formal:verify-process-integrity: OK; session TECH=APTO GIT=APTO; mcp git_status exit=0'
git_evidence_digest: 751dfedf4ddb7ea905fc1ed0208a43cc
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
oracle_evidence:
  oracle_green_log: docs/features/cognitive-memory-atom-contracts/oracle-green.log
  custody_execution_md: docs/features/cognitive-memory-atom-contracts/execution.md
  custody_implementation_md: docs/features/cognitive-memory-atom-contracts/implementation.md
  verify_process_integrity: OK
  verify_compiled_capsules: OK — 41/41 binarios nativos presentes y frescos
  verify_tools_index: OK
  dcc_pre_pr_suite: exit=0; 56 passed (custody Tekton oracle-green.log)
  ka_tor_01_custody: binary_count==crate_count; stale_count=0; missing_count=0; success=true (oracle-green + execution T5)
git_changes:
  branch: feat/cognitive-memory-atom-contracts
  base: main
  source: mcp-sddia-workspace-server.git_status+evidence-bridge
  paths:
  - SddIA/Cargo.toml
  - SddIA/Cargo.lock
  - SddIA/sddia-core/src/ports/cognitive_memory/
  - SddIA/infrastructure/adapters/lancedb_atoms_repo/
  - SddIA/infrastructure/adapters/lancedb-atoms-repo.md
  - SddIA/infrastructure/adapters/index.md
  - SddIA/tools/lancedb-memory-adapter/
  - docs/features/cognitive-memory-atom-contracts/
  - docs/audits/AUT-303.md
  porcelain_observed:
  - ' M SddIA/Cargo.lock'
  - ' M SddIA/Cargo.toml'
  - ' M SddIA/infrastructure/adapters/index.md'
  - ' M SddIA/sddia-core/src/ports/cognitive_memory/contract.rs'
  - ' M SddIA/sddia-core/src/ports/cognitive_memory/contract_suite.rs'
  - ' M SddIA/sddia-core/src/ports/cognitive_memory/memory_mock.rs'
  - ' M SddIA/sddia-core/src/ports/cognitive_memory/mod.rs'
  - ' M SddIA/tools/lancedb-memory-adapter/Cargo.toml'
  - ' M SddIA/tools/lancedb-memory-adapter/src/main.rs'
  - ?? SddIA/infrastructure/adapters/lancedb-atoms-repo.md
  - ?? SddIA/infrastructure/adapters/lancedb_atoms_repo/
  - ?? docs/audits/AUT-303.md
  - ?? docs/features/cognitive-memory-atom-contracts/
blocking_findings: []
non_blocking_findings:
- Argos no re-ejecuta clippy/tests/seal en esta sesión; AC-1…AC-6 y KA-TOR-01 tomados de oracle-green.log + execution.md/implementation.md (custody Tekton) + auditoría estática MCP.
- Porcelain sin docs/todos/**; pending/ vacío; kitchen sin semillas AUT-303/MEM2.
validated_base_sha: 003a55c3a54a58d3fefb33040c86cac385de320f
validated_head_sha: 0b8efbbb165583ebd11c8820b76dab9a3a4e94a4
validated_tree_sha: 151c204694814d57e13c790a90d6cc99510a92a0
diff_digest: sha256:a9b71f7720a51f32ac9bc97746e9915bac3faacf02c4a65dd1bfec0bdd15a049
---

# Validación — cognitive-memory-atom-contracts (`AUT-303`)

Argos / Verificación. Evidence Bridge `prosthesis_subprocess` @ `2026-12-20T07:10:52Z`: `TECH_FORMAL_EXECUTE_PROCESS=APTO`, `GIT_EVIDENCE_VIA_GIT_MANAGER=APTO` (`verify-process-integrity: OK`; digest `751dfedf4ddb7ea905fc1ed0208a43cc`). Session inject: TECH/GIT APTO. **Global: APTO** · **verdict: ok**.

## Criterios de aceptación

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-1 | APTO | `QueryBudget` con `top_k`/`max_tokens`/`domain`/`collection`/`status`/`trust_tier`; `knn_limit` + `apply_max_tokens`; crate `lancedb_atoms_repo` + ops `atoms.*` (custody Tekton T2/T3). |
| AC-2 | APTO | `superseded_by` + `STATUS_SUPERSEDED` en contrato 1.1.0; mock/suite lineage; upsert satélite con lineage (custody T1/T2). |
| AC-3 | APTO | Porcelain sin `lancedb_evolution_repo` / `evolution_schema`; átomos en tabla/crate propios (`memory_atoms` / `lancedb_atoms_repo`); `implementation.md` T4. |
| AC-4 | APTO | `memory_mock.rs` + `contract_suite.rs` tocados; custody `--lib` verde (`oracle-green.log` / execution T1/T5). |
| AC-5 | APTO | Fixture/ops satélite con rutas relativas de cúmulo (custody T3/T5; `execution.md`). |
| AC-6 | APTO | `verify-compiled-capsules: OK — 41/41`; KA-TOR-01 parity sin conteo mágico fijado en docs Argos (`oracle-green.log`). |

## Aduana Evidence Bridge + KM

| Check | Estado | Nota |
|-------|--------|------|
| TECH_FORMAL_EXECUTE_PROCESS | APTO | Copia handoff machine: `formal_execute_process: true`; `verify-process-integrity: OK` |
| GIT_EVIDENCE_VIA_GIT_MANAGER | APTO | Copia bridge (`git_manager_invoked: true`; digest `751dfedf…`) + `git_status` MCP (exit 0) — **sin inventar stdout** |
| RBAC_AUTHORING_KM_POLICY | APTO | Porcelain sin `docs/todos/**`; `pending/` vacío; kitchen sin semillas AUT-303/MEM2; Argos 0 writes KM |
| branch | APTO | Inject / cascada / `execution.md`: `feat/cognitive-memory-atom-contracts` |
| git_changes | APTO | Superficie acotada: contrato cognitivo, `lancedb_atoms_repo`, satélite `atoms.*`, persist_ref, `docs/audits/AUT-303.md` |

## Oráculos (cadena de custodia)

| Oráculo | Tekton (`oracle-green.log`) | Argos |
|---------|------------------------------|-------|
| `verify-process-integrity` | APTO — OK | Copia machine Evidence Bridge |
| `verify-compiled-capsules` | APTO — 41/41 frescos | Custody |
| `verify-tools-index` | APTO — OK | Custody |
| DCC / CA-12 suite | APTO — 56 passed | Custody |
| KA-TOR-01 | APTO — parity stale/missing 0 | Custody |
| ACs mock/adaptador | APTO — T0–T5 cerrados | Estático + custody |

## Coherencia documental

- Cascada: `objectives`, `clarify`, `spec`, `plan`, `implementation`, `execution`, `oracle-green.log`, `validacion.md`.
- `phases_closed` T0–T5 1:1 con plan/ejecución.
- Fuera de alcance preservado: M4; MEM-02…05; 0 writes KM desde Tekton/Argos.
- `tracker.provider: linear` → `pbi_archived: false`.
- `_agent_handoff.md` no editado por Argos.

## Veredicto

ok — ACs (estático + custody Tekton), KA-TOR-01 y aduana Evidence Bridge (TECH/GIT/KM/branch/git_changes) en APTO. Apto para DCC.