---
global: APTO
verdict: ok
checks:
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
  DOC_OBJECTIVES: APTO
  DOC_CLARIFY: APTO
  DOC_SPEC: APTO
  DOC_PLAN: APTO
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  DOC_ORACLE_GREEN_FILE: APTO
  P7_SCOPE: APTO
  KA-TOR-01: APTO
branch: feat/aut-370-productores-v2-epoch-aware
branch_name: feat/aut-370-productores-v2-epoch-aware
feature_name: aut-370-productores-v2-epoch-aware
created: 2026-12-31
updated: 2026-12-31
process: feature
phase: Verificación
persist_ref: docs/features/aut-370-productores-v2-epoch-aware
tracker_ref: AUT-370
pbi_ref: AUT-370
execution_id: 93d5ba13-b292-4d46-ac28-431c30669f86
agent: argos
norm_ref: features-documentation-pattern
evidence_source: prosthesis_subprocess
git_evidence_digest: f6c92bc55c46a6ba280ffb3622baec08
formal_evidence_detail: 'verify-process-integrity: OK'
git_manager_invoked: true
blocking_findings: []
non_blocking_findings:
- 'ARCHIVE_V2_PBI_ARCHIVED_ORDER_VS_SPEC: en phase_capsules.rs L1985-L1995, ArchivePreDoneGate::V2Apto { pbi_archived: false } retorna skip antes de done_gate mientras spec.md §4.5 situaba done_gate antes; fail-closed acorde a L-ARCHIVE-SEED en PBI-4b y sin impacto en V1ReadOnly ni DoneGate::Git.'
- 'CRITERIA_DOT_SEPARATOR_TRIM: en sw-cycle-persist/src/ops/criteria.rs L109-L111, is_name_separator admite ''.'' (AC-1. Detalle) pero trim_start_matches en name_part omite ''.'', conservando el punto inicial en name; id y determinismo intactos.'
- 'TEST_REENTRY_V1_WITH_OPTIN_SINGLE_PASS: en tests/aut370_epoch_producers.rs, reentry_v1_with_optin_stays_v1 invoca solo GenesisSchema::V1 sin segunda pasada con GenesisSchema::V2; el codigo productivo (materialize_objectives_epoch_aware) auditado conserva V1ReadOnly ante opt-in v2.'
- 'TEST_ARCHIVE_V2_FALSE_VS_MD_TRUE_SEAM: archive_v2_reads_pbi_archived_from_json_after_done_gate ejercita pbi_archived=true en JSON y no el caso cruzado JSON false vs frontmatter true; auditado por lectura directa en phase_capsules.rs L1985-L2040 (read_frontmatter_map restringido a LegacyV1).'
- 'EVOL_AUTO_SEAL_PENDING_DCC: sddia-qa gate-evolution --range reporta EVOL_MATERIAL_UNREGISTERED en los 9 ficheros productivos del diff; el registro de evolucion corresponde al cierre DCC.'
- 'DOCS_AUDITS_AUT370_PRESENT: docs/audits/AUT-370.md corresponde al artefacto automatico llm-interaction-audit.'
- 'OBSERVATIONAL_AUT367_TELEMETRY: consulta solo lectura de telemetry-rollup (2026-12-31) mantiene memory_usage.useful_hit_rate=0.0 (query_attempts=5, inject_count=5) y memory-store-status reporta memory_atoms.lance=626 filas (gemini-embedding-001 homogeneo, sin purga).'
oracle_evidence:
  AC-1: sw-cycle-persist --lib 73/73 ok (criteria_*, optin_precedence_input_over_env); aut370_epoch_producers genesis_*/reentry_*/workspace_wire_*/v1_* verdes en vivo via sddia-qa run-cargo-test
  AC-2: ppr_v1_uses_imprenta_unchanged, ppr_v2_writes_dual_pair_and_reads_back, ppr_mixed_is_err_with_friction, ppr_v2_rejects_windows_git_changes_and_missing_execution_id verdes en vivo; sddia-io/src/imprenta.rs 0 B diff
  AC-3: lifecycle_v2_forge_ready_from_execution_json, lifecycle_v2_delivery_gate_from_validacion_json, lifecycle_v2_mixed_fail_closed, archive_v2_reads_pbi_archived_from_json_after_done_gate, archive_mixed_is_err verdes en vivo
  AC-4: genesis_without_optin_is_v1_byte_identical, parse_existing_*, mixed_is_err_workspace_materialize, workspace_mixed_propagates_not_v2_genesis_err y 1433/1433 execute-process --lib verdes en vivo
  AC-5: 'sddia-qa run-cargo-test en vivo: execute-process --lib 1433/1433, sw-cycle-persist --lib 73/73, sddia-qa --lib 187/187, aut370_epoch_producers 22/22; verify-contracts-parity ok=true (19 schemas, 0 errors)'
  AC-6: 'sddia-qa verify-compiled-capsules --json en vivo: success=true, binary_count=43, crate_count=43, stale_count=0, missing_count=0, profiles_checked=[release, debug]'
  AC-7: gate-evolution --range confirma 9 ficheros productivos (0 en sddia-core/, 0 en sddia-io/, 0 en Cargo.toml, 0 en handlers/); aut354_ac3_p7_line_budget ok en vivo (108967 <= 109000); 0 rutas absolutas de host DA-2
git_changes:
- SddIA/engine/execute-process/src/engine/cycle_persist/mod.rs
- SddIA/engine/execute-process/src/engine/lifecycle_phase_action.rs
- SddIA/engine/execute-process/src/engine/phase_capsules.rs
- SddIA/engine/execute-process/src/engine/ppr_review_verdict.rs
- SddIA/engine/execute-process/src/engine/workspace_init.rs
- SddIA/engine/execute-process/tests/aut370_epoch_producers.rs
- SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/criteria.rs
- SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/epoch_io.rs
- SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/mod.rs
- docs/audits/AUT-370.md
- docs/features/aut-370-productores-v2-epoch-aware/
validated_base_sha: 65472d3860f9e572728763152bee86e01ceb840c
validated_head_sha: 976026c1f1d76dcc5a05a1688f0ee5a8ca2080e0
validated_tree_sha: 377383778914b21866b3e4c633a7a5b87d116413
diff_digest: sha256:aabf6cbd1941d27eef5780d8f4eadf390b6cd13b37be113390fa2d7074cdb907
---

# Validación Argos — AUT-370 (`feat/aut-370-productores-v2-epoch-aware`)

## Dictamen

**`global: APTO` / `verdict: ok`** — Auditoría independiente de fase **Verificación** (`process: feature`, `execution_id: 93d5ba13-b292-4d46-ac28-431c30669f86`, `persist_ref: docs/features/aut-370-productores-v2-epoch-aware`, `merge_base: 65472d38`, `HEAD: 05e023e2`).

La entrega implementa los cuatro productores y escritores de ciclo epoch-aware sobre `FsDualArtifactStore` / `sw-cycle-persist` v2 (`workspace_init`, `ppr_review_verdict`, `lifecycle_phase_action`, `capsule_feature_pbi_archive`) alojando la lógica de dominio puro en `sw-cycle-persist/src/ops/{criteria.rs, epoch_io.rs}` y el cableado quirúrgico en `execute-process/src/engine/` dentro del presupuesto P7 (`108967 <= 109000` LOC). Se conserva v1 por defecto (Protocolo de Acero), génesis v2 estrictamente bajo opt-in (`cycle_schema` > `SDDIA_CYCLE_PERSIST_V2` > `V1`), `detect_epoch` como autoridad en expedientes existentes, fail-closed ante `MixedSchemaVersion`, y `0` cambios en `SddIA/sddia-core/`, `SddIA/sddia-io/` y `Cargo.toml`.

## 1. Aduana Argos — Evidence Bridge + KM (R1/R2/R3)

| Check | Resultado | Evidencia |
|-------|-----------|-----------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | Copiado del bloque `Runtime evidence (machine)` (`schema: kalma2-agent-runtime-evidence/v1`, `source: prosthesis_subprocess`, `formal_execute_process: true`, `formal_evidence_detail: "verify-process-integrity: OK"`). Corroborado en vivo vía MCP `run_check`: `sddia-qa verify-process-integrity` → `verify-process-integrity: OK`. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Copiado del bloque `Runtime evidence (machine)` (`git_manager_invoked: true`, `git_evidence_digest: "f6c92bc55c46a6ba280ffb3622baec08"`). Corroborado vía MCP `git_status` y `sddia-qa repo-baseline-status --json` (`branch: feat/aut-370-productores-v2-epoch-aware`, `head_short: 05e023e2`). |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | `0` escrituras bajo `docs/todos/**` (`docs/todos/pending` vacío; `git_status` y `gate-evolution --range` sin ficheros bajo `docs/todos/`). |

## 2. Matriz de Criterios de Aceptación (AC-1..AC-7)

| AC | Estado | Evidencia auditada |
|----|--------|--------------------|
| **AC-1** | **APTO** | `workspace_init.rs` (L910–L951) y `sw-cycle-persist/src/ops/{criteria.rs, epoch_io.rs}` implementan precedencia `DD-OPTIN` (`cycle_schema` > `SDDIA_CYCLE_PERSIST_V2` > `V1`), censo previo (`New`/`V1`/`V2`/error `Mixed`), extracción determinista en Rust `std` (`AC-*`, `Criterio de cierre` → `CC-*` en `bug-fix`, `CRITERIA_EXTRACTION_EMPTY` fail-closed en `bug-fix` vacío, `OBJ-1` en `feature`/`refactorization`), génesis dual `objectives.{json,md}` (`schema_version: 2.0.0`), reentrada V2 no-op con `ReadMode::Full` preservando `integrity.narrative_sha256` y expedientes V1 RO sin conversión. Verificado en vivo en `sw-cycle-persist --lib` (73/73) y `tests/aut370_epoch_producers.rs`. |
| **AC-2** | **APTO** | `ppr_review_verdict.rs` delega en `ppr_v2_apply_after_verdict` tras renderizar narrativa vía `sddia-io` sin modificarlo (`imprenta.rs` intacto, 0 B diff). En `V2Strict` proyecta `VerdictProjectionInput → ValidacionPayloadV2` (fail-closed en `global` desconocido, `branch` o `execution_id` ausente, rutas absolutas/`..` en `git_changes`, preservación monótona de `pbi_archived`) y escribe par `validacion.{json,md}` vía `FsDualArtifactStore::write` (sobrescritura segura en segundas rondas). En `V1ReadOnly`/`New` mantiene Imprenta sin cambios; `MixedSchemaVersion` falla con `FRICTION_REVIEW_VERDICT_CONTRACT`. |
| **AC-3** | **APTO** | `lifecycle_phase_action.rs` delega en `lifecycle_v2_bool_from_persist_ref` (`execution.json` + `derived.blocked_ids` para `persist_forge_artifacts_ready` y `persist_execution_oracles_incomplete`; `validacion.json` vía `read_cycle_validacion` para `validacion_blocks_delivery_close`, sin scraping de `.md` en `V2Strict`, preservando `V1ReadOnly`). `phase_capsules.rs::capsule_feature_pbi_archive` usa `archive_pre_done_gate` leyendo `ValidacionPayloadV2` (`global` y `pbi_archived`) sin invocar `read_frontmatter_map(validacion.md)` en `V2Strict`. |
| **AC-4** | **APTO** | Sin opt-in (`GenesisSchema::V1`), `workspace_init` emite `objectives.md` byte-idéntico al flujo v1 sin `objectives.json` ni claves JSON adicionales (`genesis_without_optin_is_v1_byte_identical`). `MixedSchemaVersion` falla cerrado en los cuatro productores (`mixed_is_err_workspace_materialize`, `workspace_mixed_propagates_not_v2_genesis_err`, `ppr_mixed_is_err_with_friction`, `lifecycle_v2_mixed_fail_closed`, `archive_mixed_is_err`). |
| **AC-5** | **APTO** | Re-verificación independiente en vivo vía `sddia-qa run-cargo-test`: `execute-process --lib` **1433 passed; 0 failed** (1 ignored), `sw-cycle-persist --lib` **73 passed; 0 failed** (1 ignored), `sddia-qa --lib` **187 passed; 0 failed**, y los **22/22** tests de integración en `tests/aut370_epoch_producers.rs` verdes. `sddia-qa verify-contracts-parity --json` → `ok: true`, `checked_schemas: 19`, `errors: []`. `oracle-green.log` registra la corrida con `RUSTFLAGS="-Dwarnings"` y `rc=0`. |
| **AC-6** | **APTO** | `sddia-qa verify-compiled-capsules --json` en vivo: `success: true`, `binary_count: 43`, `crate_count: 43`, `profiles_checked: ["release", "debug"]`, `stale_count: 0`, `missing_count: 0` (invariante `KA-TOR-01` satisfecha). |
| **AC-7** | **APTO** | `gate-evolution --range --json` confirma exactamente 9 ficheros productivos en `origin/main...HEAD`: `0` en `SddIA/sddia-core/`, `0` en `SddIA/sddia-io/`, `0` en `Cargo.toml` (`execute-process` y `sw-cycle-persist`) y `0` en `handlers/`. `aut354_ac3_p7_line_budget` verde en vivo (`108967 <= 109000` LOC). `0` rutas absolutas de host DA-2 en artefactos/payloads nuevos; `eda_event_token_hygiene`, `gate-entity-no-anemia` (`0` violaciones) y `gate-allowlist-ratchet` (`ok: true`) verdes. |

## 3. Re-verificación independiente (Argos vía MCP `run_check`)

- `sddia-qa verify-process-integrity` → `verify-process-integrity: OK`.
- `sddia-qa verify-contracts-parity --json` → `ok: true`, `checked_schemas: 19`, `errors: []`.
- `sddia-qa verify-compiled-capsules --json` → `success: true`, `binary_count: 43`, `crate_count: 43`, `stale_count: 0`, `missing_count: 0`, `profiles_checked: ["release", "debug"]`.
- `sddia-qa verify-diff-digest --json` → `ok: true`, `merge_base: "65472d3860f9e572728763152bee86e01ceb840c"`, `head_sha: "05e023e262ce90642cea04526b0aca14cd1aee0d"`.
- `sddia-qa run-cargo-test --json -- -p sw-cycle-persist --lib` → `exit_code: 0`, **73 passed; 0 failed; 1 ignored**.
- `sddia-qa run-cargo-test --json -- -p execute-process --lib aut354_ac3_p7_line_budget` → `exit_code: 0`, **1 passed; 0 failed**.
- `sddia-qa run-cargo-test --json -- -p execute-process --lib` → `exit_code: 0`, **1433 passed; 0 failed; 1 ignored**.
- `sddia-qa run-cargo-test --json -- -p sddia-qa --lib` → `exit_code: 0`, **187 passed; 0 failed**.
- `sddia-qa run-cargo-test --json -- -p execute-process <filtros>` sobre `tests/aut370_epoch_producers.rs` (`genesis_`, `reentry_`, `ppr_`, `lifecycle_v2_`, `archive_`, `v1_`, `parse_existing_`, `workspace_`, `mixed_is_err_`, `optin_precedence_`) → `exit_code: 0`, **22/22 passed; 0 failed**.
- `sddia-qa gate-entity-no-anemia --json --if-touched` → `ok: true`, `violation_count: 0`.
- `sddia-qa gate-allowlist-ratchet --json` → `ok: true`, `violations: []`.
- Lectura observacional P.X (`AUT-367`, solo lectura): `telemetry-rollup --date 2026-12-31 --json` (`useful_hit_rate: 0.0`, `query_attempts: 5`, `inject_count: 5`) y `memory-store-status --json` (`memory_atoms.lance: 626` filas, `gemini-embedding-001` homogéneo; sin purga).

## 4. Auditoría documental bajo `docs/features/aut-370-productores-v2-epoch-aware/`

- `objectives.md`, `clarify.md`, `spec.md`, `plan.md` (`T0..T4` en `done`), `implementation.md`, `execution.md` y `oracle-green.log` presentes, coherentes con el PBI refinado `AUT-370` y libres de rutas absolutas de host.
- Sello diff (`validated_*_sha`, `diff_digest`): pendiente de la fase posterior de cierre DCC.

## 5. Hallazgos bloqueantes

Ninguno.

## 6. Hallazgos no bloqueantes

1. `ARCHIVE_V2_PBI_ARCHIVED_ORDER_VS_SPEC`: en `phase_capsules.rs` L1985–L1995, `V2Apto { pbi_archived: false }` retorna *skip* antes de `done_gate`, mientras `spec.md` §4.5 colocaba `done_gate` antes; comportamiento fail-closed alineado con `L-ARCHIVE-SEED` para PBI-4b y sin impacto en `V1ReadOnly` ni en `DoneGate::Git`.
2. `CRITERIA_DOT_SEPARATOR_TRIM`: en `sw-cycle-persist/src/ops/criteria.rs` L109–L111, `is_name_separator` acepta `'.'` (`AC-1. Detalle`) pero `name_part` no recorta `'.'`, dejando `". Detalle"` en `name`; el identificador `AC-1` y el determinismo se preservan.
3. `TEST_REENTRY_V1_WITH_OPTIN_SINGLE_PASS`: `reentry_v1_with_optin_stays_v1` solo invoca `GenesisSchema::V1` sin segunda reentrada con `GenesisSchema::V2`; el comportamiento productivo está verificado por lectura de `materialize_objectives_epoch_aware`.
4. `TEST_ARCHIVE_V2_FALSE_VS_MD_TRUE_SEAM`: `archive_v2_reads_pbi_archived_from_json_after_done_gate` cubre `pbi_archived: true` en JSON y no el cruce JSON `false` vs frontmatter `.md` `true`; código auditado en `phase_capsules.rs` L1985–L2040 (`read_frontmatter_map` solo en `LegacyV1`).
5. `EVOL_AUTO_SEAL_PENDING_DCC`: `gate-evolution --range` señala `EVOL_MATERIAL_UNREGISTERED` en los 9 ficheros productivos (sello correspondiente a DCC).
6. `DOCS_AUDITS_AUT370_PRESENT`: `docs/audits/AUT-370.md` corresponde al artefacto automático `llm-interaction-audit`.
7. `OBSERVATIONAL_AUT367_TELEMETRY`: observabilidad `AUT-367` leída en solo lectura (`useful_hit_rate: 0.0`, `memory_atoms.lance: 626` filas, sin purga).