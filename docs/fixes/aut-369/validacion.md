---
global: NO_APTO
verdict: blocked
checks:
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  F2_DOC_GATE: NO_APTO
  F3_TECH_GATE: NO_APTO
  F4_RBAC_GATE: APTO
  ROOT_TOPOLOGY_CLEAN: APTO
  AC-1: APTO
  AC-2: APTO
  AC-3: APTO
  AC-4: APTO
  AC-5: APTO
  AC-6: APTO
  AC-7: NO_APTO
  AC-8: NO_APTO
  AC-9: APTO
  AC-10: APTO
  AC-11: NO_APTO
  DOC_SPEC: APTO
  DOC_PLAN: APTO
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: NO_APTO
  DOC_CLOSURE: NO_APTO
  KA-TOR-01: NO_APTO
  GIT_COMMIT_DELIVERY: NO_APTO
  P7_SCOPE: APTO
git_changes:
- SddIA/engine/execute-process/src/engine/cycle_persist/repo_artifact_fs.rs
- SddIA/engine/execute-process/tests/repo_artifact_fs.rs
- SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/dto_v2/check.rs
- SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/dto_v2/mod.rs
- SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/fs_dual_store.rs
- SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/check_open_acs.rs
- SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/read_validacion.rs
- SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/validacion_manifest.rs
- SddIA/sddia-core/src/ports/cycle_artifact_store/dual_store.rs
- SddIA/sddia-core/src/primitives/rel_repo_path.rs
- docs/fixes/aut-369/objectives.md
- docs/fixes/aut-369/spec.md
- docs/fixes/aut-369/plan.md
- docs/fixes/aut-369/implementation.md
- docs/fixes/aut-369/execution.md
- docs/fixes/aut-369/validacion.md
branch: fix/aut-369
branch_name: fix/aut-369
feature_name: aut-369
created: "2026-12-31"
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-369
tracker_ref: AUT-369
pbi_ref: AUT-369
execution_id: "412efc4a-03d6-406d-9f6f-be935341988f"
agent: argos
runtime_evidence_source: prosthesis_subprocess
formal_evidence_detail: "verify-process-integrity: OK"
git_evidence_digest: "50ebe7d998ab14399ab4359dd2474926"
git_manager_invoked: true
head_sha: "31e1dd60ae00dcd94e6b93a57d4cd10f79065c87"
merge_base: "31e1dd60ae00dcd94e6b93a57d4cd10f79065c87"
blocking_findings:
- "KA_TOR_01_STALE_BINARIES: sddia-qa verify-compiled-capsules --json falló (exit_code: 1, stale_count: 17, source_drift en execute-process, sw-cycle-persist, sddia-qa, sddia-workspace-server y 13 binarios más). Recompilar binarios release del workspace y confirmar stale_count: 0."
- "GIT_UNCOMMITTED_DELIVERY: sddia-qa repo-baseline-status --json reporta head_eq_main_eq_origin: true (head: 31e1dd60, porcelain_count: 12, worktree_clean: false). Los cambios en SddIA/ y docs/fixes/aut-369/ no están commiteados en fix/aut-369; verify-diff-digest y gate-evolution --range evalúan un rango vacío."
- "DOC_CLOSURE_EXECUTION_LITERALS: docs/fixes/aut-369/execution.md contiene el literal prohibido 'NO EJECUTADO' (2 ocurrencias: commit y rust-warning-gate), omite el total numérico exacto de líneas P7 (exigido por AC-11) y deja sin acreditar RUSTFLAGS=-Dwarnings / rust-warning-gate."
- "MISSING_V2STRICT_TESTS_AC7_AC8: SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/check_open_acs.rs implementa la lógica V2Strict fail-closed pero no añade ningún test unitario para AC-7 (objectives.json ausente, objectives.md manipulado, validacion.md ausente con validacion.json presente, validacion.json corrupto) ni el nuevo test V2Strict de AC-8 (CheckOutcome::NoApto abierto vs exento con global apto + non_blocking_findings)."
non_blocking_findings:
- "PBI_FILE_NOT_MATERIALIZED: el fichero del PBI AUT-369 y el acta 9c8b5eb8 no están materializados en el piloto; el alcance queda anclado en semilla, objectives.md y spec.md."
- "SEAL_AND_INMEMORY_TEST_PARITY_NOTE: aunque la implementación productiva de seal en fs_dual_store.rs y de patch_state/seal en DualInMemoryBackend cumple D3, conviene añadir tests explícitos para seal (no reescritura y rechazo con .md ausente/manipulado) y para DualInMemoryBackend (AC-3/AC-4/AC-6)."
---

# Validación — AUT-369 (Argos / Verificación)

## Dictamen

**global: NO_APTO** / **verdict: blocked** — Auditoría independiente sobre la entrega de `AUT-369` (`fix/aut-369`, `HEAD: 31e1dd60`).

La implementación productiva de los seis hallazgos (**D1–D6**: `NoApto.is_closed()==false`, `NO_APLICABLE`/`NO-APLICABLE`, `patch_state`/`seal` sin mutar `.md` con verificación fail-closed de `state_sha256` y `narrative_sha256`, `check_open_acs`/`read_validacion` fail-closed `ReadMode::Full` en `V2Strict`, `RelRepoPath` en `EvidenceAnchor::Artifact` y `RepoArtifactFs` con `RelRepoPath` + `write_bytes_atomic`) es correcta y todas las suites actuales compilan y pasan sin regresiones. Sin embargo, existen **4 hallazgos bloqueantes** que impiden emitir `APTO`.

## Hallazgos bloqueantes (remediación requerida)

1. **`KA_TOR_01_STALE_BINARIES` (`KA-TOR-01: NO_APTO`)**: `SddIA/target/release/sddia-qa verify-compiled-capsules --json` devolvió `exit_code: 1`, `success: false`, `stale_count: 17` (`binary_count: 26`, `crate_count: 43`) por `source_drift` en 17 cápsulas release tras modificar `sddia-core`, `sw-cycle-persist` y `execute-process` (entre ellas `execute-process`, `sw-cycle-persist`, `sddia-qa`, `sddia-workspace-server`, `sddia-audit-kit`, `sddia-invoke`, `sddia-artifacts`). Recompilar los binarios release afectados y confirmar `stale_count: 0`.
2. **`GIT_UNCOMMITTED_DELIVERY` (`GIT_COMMIT_DELIVERY: NO_APTO`)**: `sddia-qa repo-baseline-status --json` devolvió `branch: "fix/aut-369"`, `head_eq_main_eq_origin: true`, `head_full: "31e1dd60ae00dcd94e6b93a57d4cd10f79065c87"`, `worktree_clean: false`, `porcelain_count: 12`. Toda la entrega sigue sin commitear en el árbol de trabajo, dejando vacío el rango `merge-base..HEAD` para `verify-diff-digest` y `gate-evolution --range`. Commitear la entrega vía `skill:git-manager`.
3. **`DOC_CLOSURE_EXECUTION_LITERALS` (`DOC_EXECUTION: NO_APTO`, `DOC_CLOSURE: NO_APTO`, `AC-11: NO_APTO`)**: `docs/fixes/aut-369/execution.md` contiene 2 ocurrencias del literal prohibido `NO EJECUTADO` (commit/rama y `rust-warning-gate`), incompatible con `validate_doc_closure_coherence` (`apto_coherence.rs`), omite el recuento numérico exacto de líneas P7 (`aut354_ac3_p7_line_budget`) exigido por AC-11 y no acredita la ejecución del gate sin warnings (`RUSTFLAGS="-Dwarnings"`).
4. **`MISSING_V2STRICT_TESTS_AC7_AC8` (`AC-7: NO_APTO`, `AC-8: NO_APTO`)**: `SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/check_open_acs.rs` solo conserva los 8 tests v1 previos (AUT-274/AUT-313). Faltan los tests unitarios `V2Strict` exigidos por AC-7 (`objectives.json` ausente → `Err`, `objectives.md` manipulado → `Err`, `validacion.md` ausente con `validacion.json` presente → `Err`, `validacion.json` con hash corrupto → `Err`) y el nuevo test `V2Strict` de AC-8 (`CheckOutcome::NoApto` abierto vs exento únicamente con `global: apto` + `non_blocking_findings`).

## Aduana Argos — Evidence Bridge y KM (R1/R2/R3)

| Check | Estado | Evidencia |
|-------|--------|-----------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | Copiado del bloque `### Runtime evidence (machine)` más reciente (`schema: kalma2-agent-runtime-evidence/v1`, `materialized_at: "2026-12-31T15:36:43Z"`, `source: prosthesis_subprocess`, `formal_execute_process: true`, `TECH_FORMAL_EXECUTE_PROCESS: APTO`, `formal_evidence_detail: "verify-process-integrity: OK"`). Reconfirmado en vivo. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Copiado del bloque `### Runtime evidence (machine)` (`git_manager_invoked: true`, `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`, `notes: "handoff-git-apto"`; digest previo `"50ebe7d998ab14399ab4359dd2474926"`). Reconfirmado vía MCP `git_status` y `sddia-qa repo-baseline-status --json`. |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | 0 escrituras bajo `docs/todos/**`; `docs/todos/pending` vacío (`[]`). |

## Matriz de Criterios de Aceptación

| AC | Estado | Evidencia auditada |
|----|--------|--------------------|
| **AC-1 (D1)** | **APTO** | `dto_v2/check.rs::CheckOutcome::is_closed` excluye `NoApto`; `dto_v2/validacion.rs::compute_derived` usa `is_closed()`; test `no_apto_is_not_closed_and_derived_lists_open` verde en vivo. |
| **AC-2 (D2)** | **APTO** | `validacion_manifest.rs::CheckResult::parse` mapea `NO_APLICABLE`, `NO-APLICABLE` y `NO APLICABLE` a `NotApplicable` (`is_closed() == true`) manteniendo `NO_APTO` abierto; `check_open_acs.rs` delega en `is_closed()`; test `spanish_no_aplicable_parses_closed` verde. |
| **AC-3 (D3)** | **APTO** | `fs_dual_store.rs` usa `write_envelope_only` (solo JSON) en `patch_state` y `seal`; test `patch_state_does_not_rewrite_md` verde (nota no bloqueante: añadir cobertura análoga para `seal` y contador de escrituras). |
| **AC-4 (D3)** | **APTO** | `read_verified_narrative` en `fs_dual_store.rs` retorna `NarrativeIntegrityMismatch` ante `.md` manipulado (sin mutar `.json`) y `PairIncomplete` ante `.md` ausente en kind `paired` (sin recrearlo), invocado en `patch_state` y `seal`; tests `patch_state_tampered_narrative_fails_without_json_change` y `patch_state_missing_md_pair_incomplete` verdes (nota no bloqueante: replicar tests para `seal`). |
| **AC-5 (D3)** | **APTO** | `patch_state` (y `seal`) invocan `verify_state_hash(&env)?`; test `patch_state_tampered_state_hash_fails` verde. |
| **AC-6 (D3)** | **APTO** | `sddia-core/.../dual_store.rs` (`DualInMemoryBackend`) valida `verify_state_hash`, `PairIncomplete` y `verify_narrative_hash` en `patch_state` y `seal`; `cargo test -p sddia-core` verde (44 passed; 0 failed, `contract_suite` verde). |
| **AC-7 (D4)** | **NO_APTO** | Lógica implementada en `check_open_acs.rs` y `read_validacion.rs` (`ReadMode::Full`), pero **0 tests `V2Strict`** añadidos en `check_open_acs.rs` para los 4 casos fail-closed exigidos por el spec. |
| **AC-8 (D4)** | **NO_APTO** | Las 8 regresiones v1 (AUT-274/AUT-313) están verdes, pero falta el nuevo test `V2Strict` exigido por AC-8 para par íntegro + `CheckOutcome::NoApto` con/sin exención `non_blocking_findings`. |
| **AC-9 (D5)** | **APTO** | `RelRepoPath` implementa `Serialize`/`Deserialize` vía `RelRepoPath::parse`; `EvidenceAnchor::Artifact.rel_path` tipado `RelRepoPath` con `#[schemars(with = "String")]`; tests `serde_roundtrip_and_rejects_bad_wire` y `evidence_artifact_rel_path_rejects_bad_and_roundtrips` verdes; `verify-contracts-parity --json` verde (`checked_schemas: 19, ok: true`) y `sddia.se.validacion.schema.json` mantiene `"rel_path": { "type": "string" }`. |
| **AC-10 (D6)** | **APTO** | `RepoArtifactFs` valida con `RelRepoPath` (conservando strip `./`) y escribe con `write_bytes_atomic`; tests en `execute-process/tests/repo_artifact_fs.rs` (`repo_fs_read_write`, `repo_fs_rejects_traversal_and_absolute`, `repo_fs_dot_slash_prefix_ok`) verdes (3/3). |
| **AC-11** | **NO_APTO** | Suites de tests y P7 verdes en vivo, pero `execution.md` omite el total numérico de líneas P7 y reporta `rust-warning-gate` sin ejecutar; binarios release desactualizados (`stale_count: 17`). |

## Verificación independiente ejecutada (Argos vía MCP `run_check`)

- `SddIA/target/release/sddia-qa repo-baseline-status --json` → `exit_code: 0`, `branch: "fix/aut-369"`, **`head_eq_main_eq_origin: true`**, `porcelain_count: 12`, `worktree_clean: false`.
- `SddIA/target/release/sddia-qa verify-compiled-capsules --json` → **`exit_code: 1`**, `success: false`, `binary_count: 26`, `crate_count: 43`, **`stale_count: 17`**, `missing_count: 0`.
- `SddIA/target/release/sddia-qa verify-process-integrity` → `exit_code: 0`, `verify-process-integrity: OK`.
- `SddIA/target/release/sddia-qa verify-tools-index` → `exit_code: 0`, `verify-tools-index: OK`.
- `SddIA/target/release/sddia-qa verify-contracts-parity --json` → `exit_code: 0`, `ok: true`, `checked_schemas: 19`, `errors: []`.
- `SddIA/target/release/sddia-qa gate-entity-no-anemia --json --if-touched` → `exit_code: 0`, `ok: true`, `scanned: 0` (rango git vacío), `violation_count: 0`.
- `SddIA/target/release/sddia-qa gate-allowlist-ratchet --json` → `exit_code: 0`, `ok: true`, `violations: []`.
- `SddIA/target/release/sddia-qa audit-eda-coverage --scan --json` → `exit_code: 0`, `indexed_entities: 184`, `orphan_count: 0`.
- `SddIA/target/release/sddia-qa verify-diff-digest --json` → `exit_code: 0`, `ok: true`, `checked: []` (`merge_base == head_sha == 31e1dd60...`).
- `SddIA/target/release/sddia-qa gate-evolution --json --range` → `exit_code: 0`, `EVOL_OK` (`sin material` por estar sin commitear).
- `SddIA/target/release/sddia-qa run-cargo-test --json -- -p sddia-core` → `exit_code: 0`, **44 passed; 0 failed**.
- `SddIA/target/release/sddia-qa run-cargo-test --json -- -p sw-cycle-persist` → `exit_code: 0`, **56 passed; 0 failed; 1 ignored**.
- `SddIA/target/release/sddia-qa run-cargo-test --json -- -p sw-cycle-persist-capsule` → `exit_code: 0`, **6 passed; 0 failed**.
- `SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut354_ac3_p7_line_budget` → `exit_code: 0`, **1 passed; 0 failed** (`P7_EXECUTE_PROCESS_LINE_BUDGET_OLA0 = 109_000` intacto).
- `SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process` → `exit_code: 0`, **1433 lib + 39 integración (incluidos 3/3 `tests/repo_artifact_fs.rs` y 26/26 `apto_coherence`); 0 failed; 1 ignored**.
