---
feature_name: sw-cycle-persist-v2
created: 2026-12-22
updated: 2026-12-22T10:32:00Z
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
execution_id: "6a565ad5-39e4-494f-9ff6-c406ec07406b"
refinement_execution_id: 4612f480-bed3-432c-ac07-2f94108c8384
norm_ref: features-documentation-pattern
global: NO_APTO
verdict: fail
approval_status: rechazado
delivery_state: verification-rejected
pbi_archived: false
git_manager_invoked: true
git_evidence_source: prosthesis_subprocess+mcp-git_status+sddia-qa-repo-baseline
formal_execute_process: true
formal_evidence_detail: 'handoff machine prosthesis_subprocess @ 2026-12-22T10:28:51Z; formal:verify-process-integrity: OK; session TECH=APTO GIT=APTO; mcp git_status exit=0'
checks:
  global: NO_APTO
  branch: APTO
  git_changes: NO_APTO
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
  SPEC_D_TOOL_VER: NO_APTO
  EVOLUTION_REGISTER: NO_APTO
  DCC_PRE_PR_SUITE: NO_APTO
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
  verify_process_integrity: Argos re-ejecutó sddia-qa verify-process-integrity → verify-process-integrity: OK
  cargo_test_sw_cycle_persist: Argos re-ejecutó sddia-qa run-cargo-test --json -- -p sw-cycle-persist → 49 passed; 0 failed; 1 ignored
  cargo_test_sw_cycle_persist_capsule: Argos re-ejecutó -p sw-cycle-persist-capsule → 6 passed; 0 failed
  cargo_test_sddia_io: Argos re-ejecutó -p sddia-io → 46 passed; 0 failed
  cargo_test_sddia_qa: Argos re-ejecutó -p sddia-qa → 63 passed (lib main); 0 failed
  verify_contracts_parity: Argos re-ejecutó verify-contracts-parity --json → ok=true checked_schemas=18 errors=[]
  verify_compiled_capsules: Argos re-ejecutó verify-compiled-capsules --json → binary_count=41 crate_count=41 stale_count=0 missing_count=0 success=true
  gate_entity_no_anemia: Argos re-ejecutó --json → violation_count=0 scanned=219
  audit_eda_coverage: orphan_count=0 indexed_entities=178
  verify_tools_index: success=true findings_count=0 index_count=20
  gate_evolution_range: EVOL_OK L-SELF / sin material (origin/main...HEAD vacío; HEAD=main)
  repo_baseline_status: branch=feat/sw-cycle-persist-v2 head_eq_main_eq_origin=true porcelain_count=28 worktree_clean=false
  verify_diff_digest: ok=true checked=[] merge_base=head=fb9f7cbd960bc7b715b940654c607460636a5b34
  dcc_pre_pr_suite: Argos no re-ejecutó bash (CERBERO_DENY); oracle-green.log no contiene salida DCC
  clippy: Argos no re-ejecutó cargo clippy (CERBERO_DENY)
git_changes:
  branch: feat/sw-cycle-persist-v2
  base: main
  source: mcp-sddia-workspace-server.git_status+sddia-qa-repo-baseline-status+fs_read-.git
  head_sha: fb9f7cbd960bc7b715b940654c607460636a5b34
  merge_base: fb9f7cbd960bc7b715b940654c607460636a5b34
  porcelain_observed:
  - ' M SddIA/Cargo.lock'
  - ' M SddIA/contracts/contracts-contract.md'
  - ' M SddIA/core/eda-coverage.json'
  - ' M SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/Cargo.toml'
  - ' M SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/git_sha40.rs'
  - ' M SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/lib.rs'
  - ' M SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/check_open_acs.rs'
  - ' M SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/read_validacion.rs'
  - ' M SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/reseal_validacion.rs'
  - ' M SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/persist_ref.rs'
  - ' M SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/testing/fake_artifact_fs.rs'
  - ' M SddIA/tools/sddia-qa/src/verify_contracts_parity.rs'
  - ' M SddIA/tools/sw-cycle-persist.md'
  - ' M SddIA/tools/sw-cycle-persist/Cargo.toml'
  - ' M SddIA/tools/sw-cycle-persist/src/main.rs'
  - '?? SddIA/contracts/sddia.se.execution.schema.json'
  - '?? SddIA/contracts/sddia.se.objectives.schema.json'
  - '?? SddIA/contracts/sddia.se.plan.schema.json'
  - '?? SddIA/contracts/sddia.se.validacion.schema.json'
  - '?? SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/domain_computer.rs'
  - '?? SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/dto_v2/'
  - '?? SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/epoch.rs'
  - '?? SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/fs_dual_store.rs'
  - '?? SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/schema_emit.rs'
  - '?? SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/slots.rs'
  - '?? SddIA/tools/sw-cycle-persist/src/capsule_ops.rs'
  - '?? docs/audits/AUT-327.md'
  - '?? docs/features/sw-cycle-persist-v2/'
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
  - docs/audits/AUT-327.md
  - docs/features/sw-cycle-persist-v2/
blocking_findings:
- git_changes: repo-baseline-status head_eq_main_eq_origin=true; merge_base=HEAD=fb9f7cbd960bc7b715b940654c607460636a5b34; porcelain_count=28; worktree_clean=false. El proceso feature exige un commit por tarea vía skill:git-manager. verify-diff-digest checked=[] porque el rango origin/main...HEAD está vacío.
- SPEC_D_TOOL_VER: spec.md §9 / D-TOOL-VER y plan T5.3 exigen tool sw-cycle-persist version 1.1.0 e índice 1.1.0. Vivo: SddIA/tools/sw-cycle-persist.md version 1.0.0; SddIA/tools/index.md fila 1.0.0; porcelain no incluye tools/index.md. El laudo T5 de implementation.md no sustituye refine-item (KZ-PRM-06).
- EVOLUTION_REGISTER: Evolution_log.md abre con AUT-326 (138f8318); no hay fila AUT-327. gate-evolution --range → L-SELF / sin material. spec §11 y plan T5.5 exigen registro correlacionado del diff genómico.
- DCC_PRE_PR_SUITE: plan T6.6 exige run-dcc-pre-pr-validation-suite.sh. Argos recibió CERBERO_DENY sobre bash. oracle-green.log solo contiene cargo test; no hay custodia física de DCC. No se inventa éxito.
non_blocking_findings:
- AC-1..AC-7 oráculos mecánicos reejecutados por Argos en verde sobre el árbol de trabajo.
- oracle-red.log es captura documental de 4 líneas, no stdout de cargo/sddia-qa en rojo.
- implementation.md omite created/items; execution.md omite created/items_applied y el baseline hermético KZ-PRM-03. Cascada de fase presente; patrón v1 .md sin pares .json en persist_ref.
- validacion.md previo declaraba global APTO sin frontmatter Argos (branch/checks/git_changes/verdict). Argos sobrescribe.
- clippy -D warnings de T6.1 no reejecutado (cargo fuera de whitelist).
- TREE_AND_DIGEST_NOT_MATERIALIZED: Argos no inventa tree_sha ni diff_digest; HEAD no avanza sobre main.
- Porcelain sin docs/todos/**; pending/ vacío; kitchen sin semillas AUT-327. Argos 0 writes KM.
- sddia-core DOMAIN_BLIND=true; porcelain no incluye sddia-core ni sddia-io. Expediente permanece v1.
validated_base_sha: fb9f7cbd960bc7b715b940654c607460636a5b34
validated_head_sha: fb9f7cbd960bc7b715b940654c607460636a5b34
---

# Validación — sw-cycle-persist-v2 (`AUT-327`)

Argos / Verificación. Evidence Bridge `prosthesis_subprocess` @ `2026-12-22T10:28:51Z`: `TECH_FORMAL_EXECUTE_PROCESS=APTO`, `GIT_EVIDENCE_VIA_GIT_MANAGER=APTO` (`verify-process-integrity: OK`). Session inject: TECH/GIT APTO. Argos reconfirmó `verify-process-integrity` y `git_status` MCP. **Global: NO_APTO** · **verdict: fail**.

Los oráculos de AC-1…AC-7 cierran en verde sobre el árbol de trabajo. El veredicto global no se eleva: la rama no tiene commits de la feature (`HEAD == main`), la tool permanece en `1.0.0` frente a D-TOOL-VER `1.1.0`, no hay registro de evolución AUT-327, y la suite DCC no está materializada.

## Criterios de aceptación

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-1 | APTO | `dto_v2/` (`objectives`/`plan`/`execution`/`validacion`) + `CheckOutcome`/`EvidenceAnchor`; `criteria` obligatorio (`validate_objectives_payload` + test `objectives_rejects_empty_criteria`); `PersistRef` usa `RelRepoPath`/`Slug` en `canonical`. Argos reejecutó `-p sw-cycle-persist`: tests `dto_v2::*` y `persist_ref::*` ok. |
| AC-2 | APTO | `FsDualArtifactStore` recalcula `derived`; tests `tamper_derived_fails_read`, `tamper_state_hash_fails_read`, `tamper_narrative_fails_read`, `seal_validacion_converges_with_state_hash` verdes en la reejecución. |
| AC-3 | APTO | Existen `SddIA/contracts/sddia.se.{objectives,plan,execution,validacion}.schema.json`. `verify-contracts-parity --json` → `ok: true`, `checked_schemas: 18`, `errors: []`. `CYCLE_SCHEMA_CATALOG` conserva 4 ids v1; `SE_SCHEMA_CATALOG_V2` añade 4 ids `2.0.0`. |
| AC-4 | APTO | Cápsula: `validate_meta` exige `meta` 2.0; `CapsuleOp` tipado; `StdArtifactFs::write_text` → `write_bytes_atomic`. Tests cápsula: `meta_absent_fails`, `v2_write_read_patch_seal_validate_fake_fs`, `std_artifact_fs_uses_atomic_write_in_impl` (6 passed). |
| AC-5 | APTO | `epoch.rs`: solo `.md` → v1 RO; mezcla JSON+slot `.md` → `MixedSchemaVersion`; alias `docs/refactor/`. `legacy_v1_dir_rejects_dual_write`. Tests `v1_when_only_md`, `mixed_when_json_plus_orphan_md_slot`, `v1_alias_refactor_only_md`, `v1_md_still_reads` verdes. |
| AC-6 | APTO | Argos reejecutó `run-cargo-test` por crate: sw-cycle-persist 49/0/1 ignored; cápsula 6/0; sddia-io 46/0; sddia-qa 63/0. Cobertura fail-closed visible en esos tests. |
| AC-7 | APTO | Argos reejecutó `verify-compiled-capsules --json`: `binary_count == crate_count == 41`, `stale_count: 0`, `missing_count: 0`, `success: true`. |

## Aduana Evidence Bridge + KM

| Check | Estado | Nota |
|-------|--------|------|
| TECH_FORMAL_EXECUTE_PROCESS | APTO | Copia handoff machine: `formal_execute_process: true`; `verify-process-integrity: OK`; Argos reconfirmó live |
| GIT_EVIDENCE_VIA_GIT_MANAGER | APTO | Copia bridge (`git_manager_invoked: true`; `source: prosthesis_subprocess`; digest `da951e3a875e9d604a628668e74fbf16`) + `git_status` MCP exit 0 — sin inventar stdout |
| RBAC_AUTHORING_KM_POLICY | APTO | Porcelain sin `docs/todos/**`; `pending/` vacío; kitchen sin semillas AUT-327; Argos 0 writes KM |
| branch | APTO | `.git/HEAD` → `refs/heads/feat/sw-cycle-persist-v2`; `repo-baseline-status.branch` igual |
| git_changes | NO_APTO | Superficie de producto presente solo en worktree; `HEAD == main`; 0 commits de tarea; `verify-diff-digest` `checked: []` |

## Bloqueos de spec / plan (no relajables)

| Check | Estado | Evidencia |
|-------|--------|-----------|
| SPEC_D_TOOL_VER | NO_APTO | Tool e índice `version: "1.0.0"`; spec/plan exigen `1.1.0`. Hash `sha256:3712e44d…` y 10 ops sí están en el `.md`. |
| EVOLUTION_REGISTER | NO_APTO | Sin fila AUT-327 en `Evolution_log.md`; `gate-evolution --range` sin material commiteado |
| DCC_PRE_PR_SUITE | NO_APTO | Sin log DCC en `oracle-green.log`; bash denegado a Argos |

## Oráculos

| Oráculo | Tekton (`oracle-green.log`) | Argos |
|---------|------------------------------|-------|
| `verify-process-integrity` | no presente en el log | Re-ejecutado OK |
| `cargo test` 4 crates | 46+131+63+49+6 passed (incluye execute-process) | Re-ejecutado por crate; 4 packages de AC-6 verdes |
| `verify-contracts-parity` | no presente en oracle-green | Re-ejecutado ok / 18 schemas |
| `verify-compiled-capsules` | no presente en oracle-green | Re-ejecutado 41/41 |
| DCC suite | no presente | No materializado |
| KA-TOR-01 | — | Re-ejecutado |

## Coherencia documental

- Cascada: `objectives`, `clarify`, `spec`, `plan`, `implementation`, `execution`, `oracle-red.log`, `oracle-green.log`, `validacion.md`.
- `plan.md` marca T0–T6 `done`; `execution.md` lista `phases_closed` T0–T6. El árbol git no respalda commits por fase.
- Expediente permanece en `.md` v1; listado MCP sin `{objectives,plan,execution,validacion}.json`.
- `tracker.provider: linear` → `pbi_archived: false`.
- HEAD `fb9f7cbd960bc7b715b940654c607460636a5b34` = merge-base/main.

## correction_blueprint_md

```yaml
phases:
  - name: "Cerrar D-TOOL-VER 1.1.0"
    intent: "Actualizar tool sw-cycle-persist e índice a version 1.1.0 vía action:execute-process entity-manager; rechazar idempotent."
    delegates_to: ["action:execute-process", "skill:filesystem-manager"]
  - name: "Registrar evolución correlacionada"
    intent: "Emitir registro Evolution_log AUT-327 del diff genómico (tool, contratos sddia.se.*, crate)."
    delegates_to: ["skill:sddia-evolution-register", "skill:filesystem-manager"]
  - name: "Commits por tarea vía git-manager"
    intent: "Un commit por T0–T6 en feat/sw-cycle-persist-v2; HEAD debe avanzar sobre main."
    delegates_to: ["skill:git-manager"]
  - name: "Materializar DCC y reabrir Verificación"
    intent: "Ejecutar run-dcc-pre-pr-validation-suite.sh, capturar log bajo persist_ref, reauditar Argos."
    delegates_to: ["skill:shell-executor", "agent:argos"]
```

## Veredicto

fail — AC-1…AC-7 en APTO sobre worktree. git_changes, D-TOOL-VER, evolución y DCC en NO_APTO. Entrega no apta para cierre documental ni DCC.
