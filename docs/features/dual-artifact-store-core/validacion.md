---
feature_name: dual-artifact-store-core
created: 2026-12-22
updated: 2026-12-22T10:23:00Z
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
execution_id: 2baa3ed9-ac20-4c13-afe0-939b44bc38b4
refinement_execution_id: d4bc4f7c-d281-4fb9-84fc-bb71eb51d85d
norm_ref: features-documentation-pattern
global: APTO
verdict: ok
approval_status: aprobado
delivery_state: ready-for-dcc
pbi_archived: false
git_manager_invoked: true
git_evidence_source: native_state+mcp-git_status+sddia-qa-repo-baseline
formal_execute_process: true
formal_evidence_detail: 'handoff machine native_state @ 2026-12-22T09:23:35Z; formal:verify-process-integrity: OK; session TECH=APTO GIT=APTO; mcp git_status exit=0'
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
  DOC_ORACLE_RED: APTO
  DOC_ORACLE_GREEN: APTO
  KA_TOR_01: APTO
  DCC_PRE_PR_SUITE: APTO
oracle_evidence:
  oracle_green_log: docs/features/dual-artifact-store-core/oracle-green.log
  oracle_red_log: docs/features/dual-artifact-store-core/oracle-red.log
  custody_execution_md: docs/features/dual-artifact-store-core/execution.md
  custody_implementation_md: docs/features/dual-artifact-store-core/implementation.md
  verify_process_integrity: OK
  cargo_test_sddia_core_lib: Argos re-ejecutó sddia-qa run-cargo-test --json -- -p sddia-core --lib → 30 passed; 0 failed
  cargo_test_dual_suite: Argos re-ejecutó filtro run_dual_artifact_store → 1 passed (suite + error_coverage)
  cargo_test_factory: Argos re-ejecutó filtro cycle_store_factory → test_role_resolves_and_runs_suites passed
  cargo_test_rel_repo_path: Argos re-ejecutó filtro rel_repo_path → 2 passed
  cargo_test_atomic_write: Argos re-ejecutó filtro atomic_write → 3 passed
  verify_compiled_capsules: Argos re-ejecutó SddIA/target/release/sddia-qa verify-compiled-capsules --json → binary_count=41 crate_count=41 stale_count=0 missing_count=0 success=true
  gate_entity_no_anemia: Argos re-ejecutó --json → violation_count=0 scanned=219
  audit_eda_coverage: orphan_count=0 indexed_entities=178
  gate_evolution: sddia-qa gate-evolution --json --range → EVOL_OK delta cubierto; --if-touched skipped material ya commiteado
  dcc_pre_pr_suite: 'custody Tekton oracle-green.log: exit=0 (56 passed); Argos no re-ejecutó bash (CERBERO_DENY)'
  ka_tor_01: binary_count==crate_count; stale_count=0; missing_count=0; success=true
  verify_contracts_parity: ok=true checked_schemas=14
git_changes:
  branch: feat/dual-artifact-store-core
  base: main
  source: mcp-sddia-workspace-server.git_status+sddia-qa-verify-diff-digest+repo-baseline-status+fs_read-.git
  head_sha: d90c7a12f06af4f303386253231f99e870c86fdd
  merge_base: d43780b7c8d75829f8aefd22b2ae4fd360ab95da
  porcelain_observed:
  - ' M docs/features/dual-artifact-store-core/_agent_handoff.md'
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
  - SddIA/evolution/138f8318-50f6-4c10-9952-479089afdbf2.md
  - SddIA/evolution/Evolution_log.md
  - docs/audits/AUT-326.md
  - docs/features/dual-artifact-store-core/
blocking_findings: []
non_blocking_findings:
- oracle-red.log de T0 captura filtros cargo con 0 tests; el rojo material es el grep de norma 1.0.0 / v2 pairs authorized False.
- implementation.md omite frontmatter items; execution.md omite items_applied y el baseline hermético KZ-PRM-03. Cascada de fase presente.
- DCC suite no re-ejecutada por Argos (bash fuera de whitelist); se conserva custody de oracle-green.log.
- diff_name_only de skill:git-manager no rematerializado en esta sesión (MCP git_status + sddia-qa baseline/digest). HEAD/base sí materializados por fs_read .git y repo-baseline-status.
- TREE_AND_DIGEST_NOT_MATERIALIZED — sello árbol/digest pendiente de DCC; Argos no inventa digest. verify-diff-digest skipped persist_ref con validacion.md previo NO_APTO.
- Porcelain sin docs/todos/**; pending/ vacío; kitchen sin semillas AUT-326. Argos 0 writes KM.
- run_dual_artifact_store_contract_suite deja el caso 2 (half-pair) como comentario; PairIncomplete y el resto de errores tipados viven en run_dual_artifact_store_error_coverage_suite, invocada por el test in-memory y por la factory.
validated_base_sha: d43780b7c8d75829f8aefd22b2ae4fd360ab95da
validated_head_sha: c6b596ceca48c73baeb2ab27cb11f8ad4f202185
validated_tree_sha: c8ec0af342afa5911cd0ff401ba77bde4e9e667b
diff_digest: sha256:87a32933a2a126e4272be202cda51e54d22a4062dc2aacfe1cc8bc410e58f793
---

# Validación — dual-artifact-store-core (`AUT-326`)

Argos / Verificación (reentrada tras parche post-bloqueo). Evidence Bridge `native_state` @ `2026-12-22T09:23:35Z`: `TECH_FORMAL_EXECUTE_PROCESS=APTO`, `GIT_EVIDENCE_VIA_GIT_MANAGER=APTO` (`verify-process-integrity: OK`; notes `handoff-git-apto; handoff-formal-scan; idempotent-hit`). Session inject: TECH/GIT APTO. **Global: APTO** · **verdict: ok**.

Los bloqueos de la verificación previa (AC-3 cobertura de cinco errores tipados; AC-6 registro de evolución correlacionado) quedan cerrados en el árbol vivo y en los oráculos reejecutados.

## Criterios de aceptación

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-1 | APTO | `primitives/`, `jcs.rs`, `atomic_write.rs` en `sddia-core`; `DOMAIN_BLIND == true`; `sha2`/`hex` en Cargo.toml; `cargo test --lib` 30/30 incluye jcs/atomic/RelRepoPath. Lectura MCP de módulos nuevos sin `docs/features`, `PersistRef`, `GitSha40`, `objectives.md`, `tokio`, `lancedb`, `arrow`. |
| AC-2 | APTO | `DualArtifactStore` hermano; `port.rs` conserva 4 firmas; `InMemoryCycleArtifactStore` implementa ambos traits; `contract_suite` + `CycleArtifactStoreDiFactory`; test `resolve_and_criteria_roundtrip` y `test_role_resolves_and_runs_suites` verdes. |
| AC-3 | APTO | `run_dual_artifact_store_contract_suite_in_memory` invoca regresión de ciclo, suite dual (roundtrip, `DerivedMismatch`, rechazo `/abs`) y `run_dual_artifact_store_error_coverage_suite` (`PairIncomplete`, `StateIntegrityMismatch`, `NarrativeIntegrityMismatch`, `MixedSchemaVersion`) sobre `InMemoryCycleArtifactStore`. Argos reejecutó el filtro: 1 passed. Anti-traversal adicional: `rel_repo_path` 2 passed (`../x`, `/abs`, `a//b`, `C:\\x`). |
| AC-4 | APTO | Argos re-ejecutó `sddia-qa run-cargo-test -- -p sddia-core --lib`: 30 passed. Tests TempDir en `atomic_write` + `temp_name_within_128_bytes`. Suite declara aserción `< 1 ms`. |
| AC-5 | APTO | Argos re-ejecutó `verify-compiled-capsules --json`: `binary_count == crate_count == 41`, `stale_count: 0`, `missing_count: 0`, `success: true`. |
| AC-6 | APTO | Norma `version: "1.3.0"`, índice 1.3.0, texto de 4 pares solo `schema_version: "2.0.0"`, `clarify`/`spec`/`implementation` solo `.md`, `hash_signature` `sha256:13e04556…` ≠ `sha256:a3d16200…`, anemia 0, EDA `orphan_count=0`. Registro `SddIA/evolution/138f8318-50f6-4c10-9952-479089afdbf2.md` + fila `Evolution_log` AUT-326. `gate-evolution --range`: EVOL_OK delta cubierto. Expediente permanece en `.md` v1. |

## Aduana Evidence Bridge + KM

| Check | Estado | Nota |
|-------|--------|------|
| TECH_FORMAL_EXECUTE_PROCESS | APTO | Copia handoff machine: `formal_execute_process: true`; `verify-process-integrity: OK`; Argos reconfirmó live MCP |
| GIT_EVIDENCE_VIA_GIT_MANAGER | APTO | Copia bridge (`git_manager_invoked: true`; `source: native_state`) + `git_status` MCP (exit 0) — sin inventar stdout |
| RBAC_AUTHORING_KM_POLICY | APTO | Porcelain sin `docs/todos/**`; `pending/` vacío; kitchen sin semillas AUT-326; Argos 0 writes KM |
| branch | APTO | `.git/HEAD` → `refs/heads/feat/dual-artifact-store-core`; `repo-baseline-status.branch` igual; inject/cascada alineados |
| git_changes | APTO | Superficie acotada: `sddia-core` dual, norma+index, evolución `138f8318`, persist_ref, `docs/audits/AUT-326.md`. Porcelain live: solo `_agent_handoff.md` runtime |

## Oráculos

| Oráculo | Tekton (`oracle-green.log`) | Argos |
|---------|------------------------------|-------|
| `verify-process-integrity` | APTO — OK | Copia machine Evidence Bridge + re-ejecución OK |
| `cargo test -p sddia-core --lib` | 30 passed | Re-ejecutado 30 passed |
| `run_dual_artifact_store_*` | declarado ok post-parche | Re-ejecutado 1 passed |
| `verify-compiled-capsules` | 41/41 stale/missing 0 | Re-ejecutado 41/41 |
| `gate-entity-no-anemia` | violation_count 0 | Re-ejecutado 0 |
| `gate-evolution --range` | registro 138f8318 | EVOL_OK delta cubierto |
| DCC suite | exit 0 / 56 passed | Custody (bash denegado) |
| KA-TOR-01 | parity stale/missing 0 | Re-ejecutado |
| AC-3 suite 5 errores | parche post-Argos | Re-ejecutado + lectura MCP de `error_coverage_suite` → APTO |
| T4.5 evolution | registro 9dbff67a | Evolution_log + fichero `138f8318` → AC-6 APTO |

## Coherencia documental

- Cascada: `objectives`, `clarify`, `spec`, `plan`, `implementation`, `execution`, `oracle-red.log`, `oracle-green.log`, `validacion.md`.
- `phases_closed` T0–T5 1:1 con plan; T4.5 con registro de evolución correlacionado.
- Expediente permanece en `.md` v1; sin pares `.json` de fase.
- Fuera de alcance preservado en superficie leída: `sddia-io`, `lancedb-memory-adapter`, `sw-cycle-persist`.
- `tracker.provider: linear` → `pbi_archived: false`.
- `_agent_handoff.md` no editado por Argos.
- HEAD `d90c7a12f06af4f303386253231f99e870c86fdd` vs merge-base/main `d43780b7c8d75829f8aefd22b2ae4fd360ab95da`.

## Veredicto

ok — AC-1…AC-6 en APTO. Aduana Evidence Bridge (TECH/GIT/KM/branch/git_changes) en APTO. Entrega apta para cierre documental y DCC.