---
feature_name: aut-310-desacoplo-lancedb-core
created: 2026-12-21
updated: 2026-12-21T11:19:00Z
process: feature
phase: Verificación
agent: argos
agents: argos
branch: feat/aut-310-desacoplo-lancedb-core
branch_name: feat/aut-310-desacoplo-lancedb-core
persist_ref: docs/features/aut-310-desacoplo-lancedb-core
tracker_provider: linear
tracker_ref: AUT-310
pbi_ref: AUT-310
document_id: KAIZEN-AUT-310-LANCEDB-DECOUPLE
execution_id: d375642d-5635-4ff1-9dbe-842a7b35813a
refinement_execution_id: f97e8d21-f40c-4b05-95a5-99e2eeb067f9
norm_ref: features-documentation-pattern
global: APTO
verdict: ok
approval_status: aprobado
delivery_state: ready-for-dcc
pbi_archived: false
git_manager_invoked: true
git_evidence_source: evidence-bridge-session-prosthesis_subprocess+handoff-machine+mcp-git_status
formal_execute_process: true
formal_evidence_detail: 'handoff machine prosthesis_subprocess @ 2026-12-21T11:19:01Z; formal:verify-process-integrity: OK; session TECH=APTO GIT=APTO; mcp git_status exit=0'
git_evidence_digest: b5a89e6719ba11c726f206dce8254648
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
  oracle_green_log: docs/features/aut-310-desacoplo-lancedb-core/oracle-green.log
  custody_execution_md: docs/features/aut-310-desacoplo-lancedb-core/execution.md
  custody_implementation_md: docs/features/aut-310-desacoplo-lancedb-core/implementation.md
  verify_process_integrity: OK
  verify_compiled_capsules: OK — 41/41 binarios nativos presentes y frescos
  verify_tools_index: OK
  dcc_pre_pr_suite: exit=0; 56 passed (custody Tekton oracle-green.log)
  ka_tor_01_custody: binary_count==crate_count; stale_count=0; missing_count=0; success=true (oracle-green + execution T5)
git_changes:
  branch: feat/aut-310-desacoplo-lancedb-core
  base: main
  source: mcp-sddia-workspace-server.git_status+evidence-bridge
  paths:
  - SddIA/Cargo.lock
  - SddIA/core/memory/Cargo.toml
  - SddIA/core/memory/src/lib.rs
  - SddIA/core/memory/src/cognitive/
  - SddIA/infrastructure/adapters/lancedb_atoms_repo/Cargo.toml
  - SddIA/infrastructure/adapters/lancedb_atoms_repo/src/lib.rs
  - SddIA/infrastructure/adapters/lancedb_evolution_repo/Cargo.toml
  - SddIA/infrastructure/adapters/lancedb_preferences_repo/Cargo.toml
  - SddIA/infrastructure/adapters/lancedb_thought_repo/Cargo.toml
  - SddIA/sddia-core/Cargo.toml
  - SddIA/sddia-core/src/ports/cognitive_memory/
  - SddIA/tools/lancedb-memory-adapter/Cargo.toml
  - SddIA/tools/lancedb-memory-adapter/src/main.rs
  - docs/audits/AUT-310.md
  - docs/features/aut-310-desacoplo-lancedb-core/
  porcelain_observed:
  - ' M SddIA/Cargo.lock'
  - ' M SddIA/core/memory/Cargo.toml'
  - ' M SddIA/core/memory/src/lib.rs'
  - ' M SddIA/infrastructure/adapters/lancedb_atoms_repo/Cargo.toml'
  - ' M SddIA/infrastructure/adapters/lancedb_atoms_repo/src/lib.rs'
  - ' M SddIA/infrastructure/adapters/lancedb_evolution_repo/Cargo.toml'
  - ' M SddIA/infrastructure/adapters/lancedb_preferences_repo/Cargo.toml'
  - ' M SddIA/infrastructure/adapters/lancedb_thought_repo/Cargo.toml'
  - ' M SddIA/sddia-core/Cargo.toml'
  - ' D SddIA/sddia-core/src/ports/cognitive_memory/contract.rs'
  - ' D SddIA/sddia-core/src/ports/cognitive_memory/contract_suite.rs'
  - ' D SddIA/sddia-core/src/ports/cognitive_memory/error.rs'
  - ' M SddIA/sddia-core/src/ports/cognitive_memory/memory_factory.rs'
  - ' M SddIA/sddia-core/src/ports/cognitive_memory/memory_mock.rs'
  - ' M SddIA/sddia-core/src/ports/cognitive_memory/mod.rs'
  - ' D SddIA/sddia-core/src/ports/cognitive_memory/port.rs'
  - ' D SddIA/sddia-core/src/ports/cognitive_memory/version_gate.rs'
  - ' M SddIA/tools/lancedb-memory-adapter/Cargo.toml'
  - ' M SddIA/tools/lancedb-memory-adapter/src/main.rs'
  - ?? SddIA/core/memory/src/cognitive/
  - ?? docs/audits/AUT-310.md
  - ?? docs/features/aut-310-desacoplo-lancedb-core/
blocking_findings: []
non_blocking_findings:
- Argos no re-ejecuta clippy/tests/seal en esta sesión; AC-1…AC-6, KA-TOR-01 y DCC tomados de oracle-green.log + execution.md/implementation.md (custody Tekton) + auditoría estática MCP (Cargo.toml satélite/atoms/repos).
- Porcelain sin docs/todos/**; pending/ vacío; kitchen sin semillas AUT-310.
- Sin validated_*_sha / diff_digest rematerializados en esta sesión Argos — no inventados.
validated_base_sha: e192d70b0e6ba90f40f2fc4c6a1fe684d08f3a90
validated_head_sha: 25c824adfd554a264fe18a6ba823c06f316132b7
validated_tree_sha: 0405ef312c07f3ae280196f33a469606486fc7cb
diff_digest: sha256:8986286554f69c2a96b7c8d99a40d27731b35c15f49cc2a574266b8d725c0e76
---

# Validación — aut-310-desacoplo-lancedb-core (`AUT-310`)

Argos / Verificación. Evidence Bridge `prosthesis_subprocess` @ `2026-12-21T11:19:01Z`: `TECH_FORMAL_EXECUTE_PROCESS=APTO`, `GIT_EVIDENCE_VIA_GIT_MANAGER=APTO` (`verify-process-integrity: OK`; digest `b5a89e6719ba11c726f206dce8254648`). Session inject: TECH/GIT APTO. **Global: APTO** · **verdict: ok**.

## Criterios de aceptación

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-1 | APTO | Estático MCP: `lancedb-memory-adapter` y `sddia-infrastructure-lancedb-atoms` dependen de `sddia-core-memory` / `sddia-io`, **sin** `sddia-core` (Cargo.toml). Custody Tekton: `cargo tree` sin nodo `sddia-core`. |
| AC-2 | APTO | Custody: test inverso `aut186_inverse_path_deps_expand_sddia_qa_when_execute_process_changes` + arista crate cortada (`execution.md` / `implementation.md`). |
| AC-3 | APTO | Estático MCP: cuatro `lancedb_*_repo` con `lancedb = { version = "=0.37.1", default-features = false }`. Custody: lock sin crates cloud. |
| AC-4 | APTO | Laudo 1-A + 2-B: fan-out sin arista `sddia-core`; sin cold baseline `8ef775ac`; sin `[profile.release]` (`implementation.md`). |
| AC-5 | APTO | Custody: tests `--lib` cognitive/atoms/satellite/core-memory; smokes `memory-store-status` + `memory-query` (`execution.md`). |
| AC-6 | APTO | `verify-compiled-capsules: OK — 41/41`; `stale_count: 0`; `missing_count: 0`; `success: true`; seal `count_ok=41` (`oracle-green.log`). |

## Aduana Evidence Bridge + KM

| Check | Estado | Nota |
|-------|--------|------|
| TECH_FORMAL_EXECUTE_PROCESS | APTO | Copia handoff machine: `formal_execute_process: true`; `verify-process-integrity: OK` |
| GIT_EVIDENCE_VIA_GIT_MANAGER | APTO | Copia bridge (`git_manager_invoked: true`; digest `b5a89e6719ba11c726f206dce8254648`) + `git_status` MCP (exit 0) — **sin inventar stdout** |
| RBAC_AUTHORING_KM_POLICY | APTO | Porcelain sin `docs/todos/**`; `pending/` vacío; kitchen sin semillas AUT-310; Argos 0 writes KM |
| branch | APTO | Inject / cascada / `implementation.md`: `feat/aut-310-desacoplo-lancedb-core` |
| git_changes | APTO | Superficie acotada: wire → `core/memory/cognitive`, reexport/corte en `sddia-core`, atoms+satélite, trim features cuatro repos, persist_ref, `docs/audits/AUT-310.md` |

## Oráculos (cadena de custodia)

| Oráculo | Tekton (`oracle-green.log`) | Argos |
|---------|------------------------------|-------|
| `verify-process-integrity` | APTO — OK | Copia machine Evidence Bridge |
| `verify-compiled-capsules` | APTO — 41/41 frescos | Custody |
| `verify-tools-index` | APTO — OK | Custody |
| DCC / CA-12 suite | APTO — 56 passed | Custody |
| KA-TOR-01 | APTO — parity stale/missing 0 | Custody |
| ACs Cargo/tree/tests | APTO — T0–T5 cerrados | Estático MCP + custody |

## Coherencia documental

- Cascada: `objectives`, `clarify`, `spec`, `plan`, `implementation`, `execution`, `oracle-green.log`, `validacion.md`.
- `phases_closed` T0–T5 1:1 con plan/ejecución.
- Fuera de alcance preservado: cold baseline `8ef775ac`; `[profile.release]`; `memory-maintain` sin dry-run; 0 writes KM desde Tekton/Argos.
- `tracker.provider: linear` → `pbi_archived: false`.
- `_agent_handoff.md` no editado por Argos.

## Veredicto

ok — ACs (estático + custody Tekton), KA-TOR-01, DCC y aduana Evidence Bridge (TECH/GIT/KM/branch/git_changes) en APTO. Apto para DCC.