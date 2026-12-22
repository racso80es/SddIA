---
feature_name: dual-artifact-store-core
created: 2026-12-22
updated: 2026-12-22T09:08:00Z
process: feature
phase: Verificación
agent: argos
agents: argos
branch: feat/dual-artifact-store-core
branch_name: feat/dual-artifact-store-core
persist_ref: docs/features/dual-artifact-store-core
tracker_provider: linear
tracker_ref: AUT-326
pbi_ref: AUT-326
execution_id: "2baa3ed9-ac20-4c13-afe0-939b44bc38b4"
refinement_execution_id: d4bc4f7c-d281-4fb9-84fc-bb71eb51d85d
norm_ref: features-documentation-pattern
global: NO_APTO
verdict: fail
approval_status: no-aprobado
delivery_state: verification-failed
pbi_archived: false
git_manager_invoked: true
git_evidence_source: evidence-bridge-session-prosthesis_subprocess+handoff-machine+mcp-git_status
formal_execute_process: true
formal_evidence_detail: 'handoff machine prosthesis_subprocess @ 2026-12-22T09:03:52Z; formal:verify-process-integrity: OK; session TECH=APTO GIT=APTO; mcp git_status exit=0'
git_evidence_digest: 92086402a169c9c915a0dfffd869db58
checks:
  global: NO_APTO
  branch: APTO
  git_changes: APTO
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC-1: APTO
  AC-2: APTO
  AC-3: NO_APTO
  AC-4: APTO
  AC-5: APTO
  AC-6: NO_APTO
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
  oracle_green_log: docs/features/dual-artifact-store-core/oracle-green.log
  oracle_red_log: docs/features/dual-artifact-store-core/oracle-red.log
  custody_execution_md: docs/features/dual-artifact-store-core/execution.md
  custody_implementation_md: docs/features/dual-artifact-store-core/implementation.md
  verify_process_integrity: OK
  cargo_test_sddia_core_lib: 'Argos re-ejecutó sddia-qa run-cargo-test --json -- -p sddia-core --lib → 30 passed; 0 failed'
  verify_compiled_capsules: 'Argos re-ejecutó SddIA/target/release/sddia-qa verify-compiled-capsules --json → binary_count=41 crate_count=41 stale_count=0 missing_count=0 success=true'
  gate_entity_no_anemia: 'Argos re-ejecutó --json → violation_count=0 scanned=219'
  audit_eda_coverage: 'orphan_count=0 indexed_entities=178; uuid 4c448c82-de41-460f-b24f-82a84fa5ed69 last_hash sha256:13e04556b55f2cee22e233375817ccd2020872a107a376dec5c62e0957e3e5f4'
  gate_evolution: 'sddia-qa gate-evolution --json → EVOL_OK L-SELF / sin material; Evolution_log sin fila AUT-326 / 13e04556'
  dcc_pre_pr_suite: 'custody Tekton oracle-green.log: exit=0 (56 passed); Argos no re-ejecutó bash (CERBERO_DENY)'
  ka_tor_01: 'binary_count==crate_count; stale_count=0; missing_count=0; success=true'
git_changes:
  branch: feat/dual-artifact-store-core
  base: main
  source: mcp-sddia-workspace-server.git_status+evidence-bridge
  paths:
  - SddIA/Cargo.lock
  - SddIA/core/eda-coverage.json
  - SddIA/library/norms/features-documentation-pattern.md
  - SddIA/library/norms/index.md
  - SddIA/sddia-core/Cargo.toml
  - SddIA/sddia-core/src/lib.rs
  - SddIA/sddia-core/src/atomic_write.rs
  - SddIA/sddia-core/src/jcs.rs
  - SddIA/sddia-core/src/primitives/
  - SddIA/sddia-core/src/ports/cycle_artifact_store/
  - docs/audits/AUT-326.md
  - docs/features/dual-artifact-store-core/
  porcelain_observed:
  - ' M SddIA/Cargo.lock'
  - ' M SddIA/core/eda-coverage.json'
  - ' M SddIA/library/norms/features-documentation-pattern.md'
  - ' M SddIA/library/norms/index.md'
  - ' M SddIA/sddia-core/Cargo.toml'
  - ' M SddIA/sddia-core/src/lib.rs'
  - ' M SddIA/sddia-core/src/ports/cycle_artifact_store/contract.rs'
  - ' M SddIA/sddia-core/src/ports/cycle_artifact_store/error.rs'
  - ' M SddIA/sddia-core/src/ports/cycle_artifact_store/memory_mock.rs'
  - ' M SddIA/sddia-core/src/ports/cycle_artifact_store/mod.rs'
  - ?? SddIA/sddia-core/src/atomic_write.rs
  - ?? SddIA/sddia-core/src/jcs.rs
  - ?? SddIA/sddia-core/src/ports/cycle_artifact_store/contract_suite.rs
  - ?? SddIA/sddia-core/src/ports/cycle_artifact_store/cycle_store_factory.rs
  - ?? SddIA/sddia-core/src/ports/cycle_artifact_store/derivable.rs
  - ?? SddIA/sddia-core/src/ports/cycle_artifact_store/dual_port.rs
  - ?? SddIA/sddia-core/src/ports/cycle_artifact_store/dual_store.rs
  - ?? SddIA/sddia-core/src/ports/cycle_artifact_store/envelope.rs
  - ?? SddIA/sddia-core/src/ports/cycle_artifact_store/version_gate.rs
  - ?? SddIA/sddia-core/src/primitives/
  - ?? docs/audits/AUT-326.md
  - ?? docs/features/dual-artifact-store-core/
blocking_findings:
  - 'AC-3: run_dual_artifact_store_contract_suite no cubre PairIncomplete, StateIntegrityMismatch, NarrativeIntegrityMismatch ni MixedSchemaVersion. Helpers tamper_state_hash/drop_narrative quedan dead_code. Los tests dual_store solo cubren empty_dir_allows_first_v2_write y legacy_v1_rejects_dual_write (InvalidRequest). El AC exige que la suite cubra los cinco errores tipados nuevos, roundtrip y anti-traversal sobre InMemoryCycleArtifactStore.'
  - 'AC-6 / T4.5 / spec §9.8: no hay registro de evolución correlacionado. Evolution_log.md no contiene AUT-326, dual-artifact ni hash 13e04556. Porcelain git-manager no lista SddIA/evolution/**. gate-evolution devolvió L-SELF / sin material, insuficiente frente al plan T4.5 y a la vía genómica de la enmienda.'
non_blocking_findings:
  - 'oracle-red.log de T0 captura filtros cargo con 0 tests y result ok; el rojo material es el grep de norma 1.0.0 / v2 pairs authorized False.'
  - 'implementation.md omite frontmatter items; execution.md omite items_applied y el baseline hermético KZ-PRM-03. Cascada de fase presente.'
  - 'DCC suite no re-ejecutada por Argos (bash fuera de whitelist); se conserva custody de oracle-green.log.'
  - 'Porcelain sin docs/todos/**; pending/ vacío; kitchen sin semillas AUT-326. Argos 0 writes KM.'
  - 'Sin validated_*_sha / diff_digest rematerializados en esta sesión Argos — no inventados.'
---

# Validación — dual-artifact-store-core (`AUT-326`)

Argos / Verificación. Evidence Bridge `prosthesis_subprocess` @ `2026-12-22T09:03:52Z`: `TECH_FORMAL_EXECUTE_PROCESS=APTO`, `GIT_EVIDENCE_VIA_GIT_MANAGER=APTO` (`verify-process-integrity: OK`; digest `92086402a169c9c915a0dfffd869db58`). Session inject: TECH/GIT APTO. **Global: NO_APTO** · **verdict: fail**.

## Criterios de aceptación

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-1 | APTO | `primitives/`, `jcs.rs`, `atomic_write.rs` en `sddia-core`; `DOMAIN_BLIND == true`; `sha2`/`hex` en Cargo.toml; `cargo test --lib` 30/30 incluye jcs/atomic/RelRepoPath. Lectura MCP de módulos nuevos sin `docs/features`, `PersistRef`, `GitSha40`, `objectives.md`, `tokio`, `lancedb`, `arrow`. |
| AC-2 | APTO | `DualArtifactStore` hermano; `port.rs` conserva 4 firmas; `InMemoryCycleArtifactStore` implementa ambos traits; `contract_suite` + `CycleArtifactStoreDiFactory`; test `resolve_and_criteria_roundtrip` y `test_role_resolves_and_runs_suites` verdes. |
| AC-3 | NO_APTO | La suite dual cubre roundtrip, `DerivedMismatch` y rechazo `/abs`. No ejercita `PairIncomplete`, `StateIntegrityMismatch`, `NarrativeIntegrityMismatch` ni `MixedSchemaVersion`. Helpers de tamper/drop no se invocan. |
| AC-4 | APTO | Argos re-ejecutó `sddia-qa run-cargo-test -- -p sddia-core --lib`: 30 passed. Tests TempDir en `atomic_write` + `temp_name_within_128_bytes`. Suite declara aserción `< 1 ms`. |
| AC-5 | APTO | Argos re-ejecutó `verify-compiled-capsules --json`: `binary_count == crate_count == 41`, `stale_count: 0`, `missing_count: 0`, `success: true`. |
| AC-6 | NO_APTO | Norma `version: "1.3.0"`, índice 1.3.0, texto de 4 pares solo `schema_version: "2.0.0"`, `clarify`/`spec`/`implementation` solo `.md`, `hash_signature` `sha256:13e04556…` ≠ `sha256:a3d16200…`, anemia 0, EDA covered. Falta el registro de evolución correlacionado exigido por T4.5 / spec §9. |

## Aduana Evidence Bridge + KM

| Check | Estado | Nota |
|-------|--------|------|
| TECH_FORMAL_EXECUTE_PROCESS | APTO | Copia handoff machine: `formal_execute_process: true`; `verify-process-integrity: OK` |
| GIT_EVIDENCE_VIA_GIT_MANAGER | APTO | Copia bridge (`git_manager_invoked: true`; digest `92086402a169c9c915a0dfffd869db58`) + `git_status` MCP (exit 0) — sin inventar stdout |
| RBAC_AUTHORING_KM_POLICY | APTO | Porcelain sin `docs/todos/**`; `pending/` vacío; kitchen sin semillas AUT-326; Argos 0 writes KM |
| branch | APTO | Inject / cascada / `execution.md`: `feat/dual-artifact-store-core` |
| git_changes | APTO | Superficie acotada: `sddia-core` dual, norma+index, `eda-coverage.json`, persist_ref, `docs/audits/AUT-326.md` |

## Oráculos

| Oráculo | Tekton (`oracle-green.log`) | Argos |
|---------|------------------------------|-------|
| `verify-process-integrity` | APTO — OK | Copia machine Evidence Bridge + re-ejecución OK |
| `cargo test -p sddia-core --lib` | 30 passed | Re-ejecutado 30 passed |
| `verify-compiled-capsules` | 41/41 stale/missing 0 | Re-ejecutado 41/41 |
| `gate-entity-no-anemia` | violation_count 0 | Re-ejecutado 0 |
| DCC suite | exit 0 / 56 passed | Custody (bash denegado) |
| KA-TOR-01 | parity stale/missing 0 | Re-ejecutado |
| AC-3 suite 5 errores | declarado APTO | Estático MCP: cobertura incompleta → NO_APTO |
| T4.5 evolution | declarado done | Evolution_log sin AUT-326 → AC-6 NO_APTO |

## Coherencia documental

- Cascada: `objectives`, `clarify`, `spec`, `plan`, `implementation`, `execution`, `oracle-red.log`, `oracle-green.log`, `validacion.md`.
- `phases_closed` T0–T5 1:1 con plan; T4.5 sin evidencia de evolución.
- Expediente permanece en `.md` v1; sin pares `.json` de fase.
- Fuera de alcance preservado en porcelain: `sddia-io`, `lancedb-memory-adapter`, `sw-cycle-persist`.
- `tracker.provider: linear` → `pbi_archived: false`.
- `_agent_handoff.md` no editado por Argos.

## Veredicto

fail — AC-3 y AC-6 en NO_APTO. Aduana Evidence Bridge (TECH/GIT/KM/branch/git_changes) en APTO. Entrega no apta para DCC hasta cerrar la suite de los cinco errores tipados y el registro de evolución de la norma.
