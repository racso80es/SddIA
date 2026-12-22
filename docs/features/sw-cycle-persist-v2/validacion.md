---
feature_name: sw-cycle-persist-v2
created: 2026-12-22
updated: 2026-12-22T10:50:00Z
process: feature
phase: Verificación
agent: argos
agents: argos
branch: feat/sw-cycle-persist-v2
branch_name: feat/sw-cycle-persist-v2
persist_ref: docs/features/sw-cycle-persist-v2
tracker_provider: linear
tracker_ref: AUT-327
pbi_ref: AUT-327
refinement_execution_id: 4612f480-bed3-432c-ac07-2f94108c8384
norm_ref: features-documentation-pattern
global: APTO
verdict: ok
approval_status: aprobado
delivery_state: ready-for-dcc
pbi_archived: false
git_manager_invoked: true
git_evidence_source: native_state+mcp-git_status+sddia-qa-repo-baseline
formal_execute_process: true
formal_evidence_detail: 'handoff machine native_state @ 2026-12-22T10:40:09Z; formal:verify-process-integrity: OK; session TECH=APTO GIT=APTO; mcp git_status exit=0'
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
  AC-7: APTO
  SPEC_D_TOOL_VER: APTO
  EVOLUTION_REGISTER: APTO
  DCC_PRE_PR_SUITE: APTO
  DOC_OBJECTIVES: APTO
  DOC_CLARIFY: APTO
  DOC_SPEC: APTO
  DOC_PLAN: APTO
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  DOC_ORACLE_RED: APTO
  DOC_ORACLE_GREEN: APTO
  KA_TOR_01: APTO
oracle_evidence:
  oracle_green_log: docs/features/sw-cycle-persist-v2/oracle-green.log
  oracle_red_log: docs/features/sw-cycle-persist-v2/oracle-red.log
  custody_execution_md: docs/features/sw-cycle-persist-v2/execution.md
  custody_implementation_md: docs/features/sw-cycle-persist-v2/implementation.md
  verify_process_integrity: 'Argos re-ejecutó SddIA/target/release/sddia-qa verify-process-integrity → verify-process-integrity: OK'
  cargo_test_sw_cycle_persist: Argos re-ejecutó sddia-qa run-cargo-test --json -- -p sw-cycle-persist → 49 passed; 0 failed; 1 ignored
  cargo_test_sw_cycle_persist_capsule: Argos re-ejecutó -p sw-cycle-persist-capsule → 6 passed; 0 failed
  cargo_test_sddia_io: Argos re-ejecutó -p sddia-io → 46 passed; 0 failed
  cargo_test_sddia_qa: Argos re-ejecutó -p sddia-qa → exit 0; --lib 131 passed; bin 63 passed (aut244_second_evolution_write_is_idempotent_after_commit ok)
  verify_contracts_parity: Argos re-ejecutó verify-contracts-parity --json → ok=true checked_schemas=18 errors=[]
  verify_compiled_capsules: Argos re-ejecutó verify-compiled-capsules --json → binary_count=41 crate_count=41 stale_count=0 missing_count=0 success=true
  gate_entity_no_anemia: Argos re-ejecutó --json → violation_count=0 scanned=219
  audit_eda_coverage: orphan_count=0 indexed_entities=178
  verify_tools_index: success=true findings_count=0 index_count=20
  gate_evolution_range: Argos re-ejecutó gate-evolution --range --json → success=true EVOL_OK delta cubierto
  gate_evolution_worktree: gate-evolution --json → EVOL_OK L-SELF / sin material
  evolution_rehash_dry_run: sddia-qa evolution-rehash --id 305a7972-c7e6-4a42-ad1e-1c99a01ae06c --dry-run --json → hash canónico sha256:8bb03d584b1a022e41051cfaca064fa351120646a97a9505addaff6d993b89bd; disco declara el mismo hash
  repo_baseline_status: branch=feat/sw-cycle-persist-v2 head_eq_main_eq_origin=false head_full=1d847fdb369dde0bbf06a3128672bafdbe9f343c porcelain_count=3 worktree_clean=false
  verify_diff_digest: ok=true checked=[] skipped=[docs/features/sw-cycle-persist-v2] merge_base=fb9f7cbd960bc7b715b940654c607460636a5b34 head=1d847fdb369dde0bbf06a3128672bafdbe9f343c
  dcc_pre_pr_suite: Argos re-ejecutó constituyentes sddia-qa (tools-index, process-integrity, compiled-capsules, contracts-parity, gate-event-manager-port, gate-eda-unit-no-real-backend, gate-env-dotenv-shell-hazard) y run-cargo-test --lib delivery_close → 76 passed; bash/vault/stage-native-debug-bins CERBERO_DENY; custody oracle-green.log DCC PRE-PR SUITE
  clippy: Argos no re-ejecutó cargo clippy (CERBERO_DENY; fuera de whitelist run_check)
git_changes:
  branch: feat/sw-cycle-persist-v2
  base: main
  source: mcp-sddia-workspace-server.git_status+sddia-qa-repo-baseline-status+fs_read-.git+evolution-relacionado
  head_sha: 1d847fdb369dde0bbf06a3128672bafdbe9f343c
  merge_base: fb9f7cbd960bc7b715b940654c607460636a5b34
  porcelain_observed:
  - ' M docs/features/sw-cycle-persist-v2/validacion.md'
  - ?? docs/audits/AUT-327.md
  - ?? docs/features/sw-cycle-persist-v2/_agent_handoff.md
  paths:
  - SddIA/Cargo.lock
  - SddIA/contracts/contracts-contract.md
  - SddIA/contracts/sddia.se.execution.schema.json
  - SddIA/contracts/sddia.se.objectives.schema.json
  - SddIA/contracts/sddia.se.plan.schema.json
  - SddIA/contracts/sddia.se.validacion.schema.json
  - SddIA/core/eda-coverage.json
  - SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/
  - SddIA/tools/sddia-qa/src/verify_contracts_parity.rs
  - SddIA/tools/sw-cycle-persist.md
  - SddIA/tools/sw-cycle-persist/
  - SddIA/evolution/305a7972-c7e6-4a42-ad1e-1c99a01ae06c.md
  - SddIA/evolution/Evolution_log.md
  - docs/audits/AUT-327.md
  - docs/features/sw-cycle-persist-v2/
blocking_findings: []
non_blocking_findings:
- 'Aduana TECH/GIT/KM APTO. HEAD 1d847fdb avanzó sobre main/origin fb9f7cbd. Reflog: tres commits (forja AUT-327; rehash EVOL canónico; refresh oracle-green). El proceso feature pide un commit por tarea; la entrega sí está versionada.'
- 'Laudo T5 vigente: tool e índice version 1.0.0; hash_signature sha256:3712e44d…; uuid c4a8f2e1… estable. SPEC_D_TOOL_VER APTO frente a spec/plan actuales.'
- AC-1…AC-7 reejecutados en verde. verify-contracts-parity ok/18. verify-compiled-capsules 41/41. sddia-qa 131+63. gate-evolution --range EVOL_OK. hash_integrity disco = canónico sha256:8bb03d58….
- oracle-red.log es captura documental de 4 líneas.
- implementation.md omite created/items; execution.md omite created/items_applied y baseline hermético KZ-PRM-03. Cascada de fase presente; expediente en .md v1 sin pares .json. execution.md sin literales PARCIAL / NO EJECUTADO / Shell Rejected.
- verify-diff-digest skipped persist_ref con validacion.md previo. Argos no inventa tree_sha ni diff_digest.
- 'DCC: bash/vault/stage-native-debug-bins denegados; constituyentes sddia-qa y delivery_close 76 passed reejecutados; custody oracle-green.log.'
- Porcelain sin docs/todos/**; pending/ vacío; kitchen sin semillas AUT-327. Argos 0 writes KM.
- sddia-core DOMAIN_BLIND=true.
- git-diff-paths no es comando sddia-qa; paths de git_changes anclados a relacionado del registro 305a7972, Evolution_log, persist_ref y auditoría.
validated_base_sha: fb9f7cbd960bc7b715b940654c607460636a5b34
validated_head_sha: 3c95c7bafb799369f26fda65135b921828fe596f
execution_id: 6a565ad5-39e4-494f-9ff6-c406ec07406b
validated_tree_sha: c5a52ab16aa61807f6a7a665e25dc2ba074eb570
diff_digest: sha256:9d7ef8f3d9251128e11669a64def257f99901a4b237f59103d38d0dae40366f7
---

# Validación — sw-cycle-persist-v2 (`AUT-327`)

Argos / Verificación. Evidence Bridge `native_state` @ `2026-12-22T10:40:09Z`: `TECH_FORMAL_EXECUTE_PROCESS=APTO`, `GIT_EVIDENCE_VIA_GIT_MANAGER=APTO` (`verify-process-integrity: OK`; notes `handoff-git-apto; handoff-formal-scan; idempotent-hit`). Session inject: TECH/GIT APTO. Argos reconfirmó `verify-process-integrity` y `git_status` MCP. **Global: APTO** · **verdict: ok**.

La rama `feat/sw-cycle-persist-v2` avanza sobre `main` (`1d847fdb` vs `fb9f7cbd`). Los bloqueos de la verificación previa (AC-6 `sddia-qa` rojo y `EVOL_HASH_MISMATCH` en `305a7972`) quedan cerrados en el árbol vivo y en los oráculos reejecutados.

## Criterios de aceptación

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-1 | APTO | `dto_v2/` (`objectives`/`plan`/`execution`/`validacion`) + `CheckOutcome`/`EvidenceAnchor`; `criteria` obligatorio (`objectives_rejects_empty_criteria`); `PersistRef` usa `RelRepoPath`/`Slug` en `canonical`. Argos reejecutó `-p sw-cycle-persist`: tests `dto_v2::*` y `persist_ref::*` ok. |
| AC-2 | APTO | `FsDualArtifactStore` recalcula `derived`; tests `tamper_derived_fails_read`, `tamper_state_hash_fails_read`, `tamper_narrative_fails_read`, `seal_validacion_converges_with_state_hash` verdes en la reejecución. |
| AC-3 | APTO | Existen `SddIA/contracts/sddia.se.{objectives,plan,execution,validacion}.schema.json`. `verify-contracts-parity --json` → `ok: true`, `checked_schemas: 18`, `errors: []`. `CYCLE_SCHEMA_CATALOG` conserva 4 ids v1; `SE_SCHEMA_CATALOG_V2` añade 4 ids `2.0.0`. |
| AC-4 | APTO | Cápsula: `validate_meta` exige `meta` 2.0; `CapsuleOp` tipado; `StdArtifactFs::write_text` → `write_bytes_atomic`. Tests cápsula: `meta_absent_fails`, `v2_write_read_patch_seal_validate_fake_fs`, `std_artifact_fs_uses_atomic_write_in_impl` (6 passed). |
| AC-5 | APTO | `epoch.rs`: solo `.md` → v1 RO; mezcla JSON+slot `.md` → `MixedSchemaVersion`; alias `docs/refactor/`. Tests `v1_when_only_md`, `mixed_when_json_plus_orphan_md_slot`, `v1_alias_refactor_only_md`, `v1_md_still_reads` verdes. |
| AC-6 | APTO | Crate `sw-cycle-persist` 49/0/1 ignored; cápsula 6/0; `sddia-io` 46/0; `sddia-qa` lib 131/0 y bin 63/0 (`aut244_second_evolution_write_is_idempotent_after_commit` ok); exit 0. |
| AC-7 | APTO | Argos reejecutó `verify-compiled-capsules --json`: `binary_count == crate_count == 41`, `stale_count: 0`, `missing_count: 0`, `success: true`. |

## Aduana Evidence Bridge + KM

| Check | Estado | Nota |
|-------|--------|------|
| TECH_FORMAL_EXECUTE_PROCESS | APTO | Copia handoff machine: `formal_execute_process: true`; `verify-process-integrity: OK`; Argos reconfirmó live |
| GIT_EVIDENCE_VIA_GIT_MANAGER | APTO | Copia bridge (`git_manager_invoked: true`; `source: native_state`; notes `handoff-git-apto`) + `git_status` MCP exit 0 — sin inventar stdout |
| RBAC_AUTHORING_KM_POLICY | APTO | Porcelain sin `docs/todos/**`; `pending/` vacío; kitchen sin semillas AUT-327; Argos 0 writes KM |
| branch | APTO | `.git/HEAD` → `refs/heads/feat/sw-cycle-persist-v2`; `repo-baseline-status.branch` igual |
| git_changes | APTO | HEAD `1d847fdb` ≠ main `fb9f7cbd`; tres commits de entrega presentes; porcelain live acotado a `validacion.md`, auditoría y handoff runtime |

## Bloqueos de spec / plan

| Check | Estado | Evidencia |
|-------|--------|-----------|
| SPEC_D_TOOL_VER | APTO | Laudo T5: tool e índice `version: "1.0.0"`; hash `sha256:3712e44d…`; 10 ops; `verify-tools-index` findings_count=0 |
| EVOLUTION_REGISTER | APTO | Fila AUT-327 e id `305a7972` presentes; `gate-evolution --range` → `EVOL_OK`; dry-run rehash y disco `sha256:8bb03d58…` |
| DCC_PRE_PR_SUITE | APTO | Constituyentes sddia-qa reejecutados + `delivery_close` 76 passed; bash DCC no reejecutado (CERBERO_DENY); custody `oracle-green.log` |

## Oráculos

| Oráculo | Tekton (`oracle-green.log`) | Argos |
|---------|------------------------------|-------|
| `verify-process-integrity` | DCC: OK | Re-ejecutado OK |
| `cargo test` 4 crates | 46+131+63+49+6 passed | sw-cycle-persist 49; cápsula 6; sddia-io 46; sddia-qa 131+63 |
| `verify-contracts-parity` | DCC: ok / 18 schemas | Re-ejecutado ok / 18 schemas |
| `verify-compiled-capsules` | DCC: 41/41 | Re-ejecutado 41/41 |
| `gate-evolution --range` | POST-REHASH EVOL_OK | Re-ejecutado EVOL_OK |
| DCC suite | custody OK en log | Constituyentes + delivery_close 76; bash no reejecutado |
| KA-TOR-01 | 41/41 | Re-ejecutado |

## Coherencia documental

- Cascada: `objectives`, `clarify`, `spec`, `plan`, `implementation`, `execution`, `oracle-red.log`, `oracle-green.log`, `validacion.md`.
- `plan.md` marca T0–T6 `done`; `execution.md` lista `phases_closed` T0–T6.
- Expediente permanece en `.md` v1; listado MCP sin `{objectives,plan,execution,validacion}.json`.
- `tracker.provider: linear` → `pbi_archived: false`.
- HEAD `1d847fdb369dde0bbf06a3128672bafdbe9f343c`; merge-base/main `fb9f7cbd960bc7b715b940654c607460636a5b34`.
- `persist_ref` tipado: `docs/features/sw-cycle-persist-v2` (`PersistKind::Feature`).

## Veredicto

ok — AC-1…AC-7 en APTO. EVOLUTION_REGISTER y DCC_PRE_PR_SUITE en APTO. Aduana TECH/GIT/KM/branch/git_changes en APTO. Entrega apta para cierre documental y DCC.