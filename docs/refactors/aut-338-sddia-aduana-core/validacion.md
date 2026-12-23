---
feature_name: aut-338-sddia-aduana-core
created: "2026-12-23"
updated: "2026-12-23T21:45:00Z"
process: refactorization
phase: Verificación
agent: argos
agents: argos
branch: refactor/aut-338-sddia-aduana-core
branch_name: refactor/aut-338-sddia-aduana-core
persist_ref: docs/refactors/aut-338-sddia-aduana-core
tracker_provider: linear
tracker_ref: AUT-338
pbi_ref: AUT-338
document_id: PBI-CORE-MOTOR-OLA1-SDDIA-ADUANA-CORE
execution_id: "0923ca58-715a-464d-a9df-ec8505ec743f"
norm_ref: features-documentation-pattern
global: NO_APTO
verdict: fail
approval_status: no_apto
delivery_state: blocked-ac1
pbi_archived: false
git_manager_invoked: true
git_evidence_source: evidence-bridge-session-prosthesis_subprocess+handoff-machine+mcp-git-status
formal_execute_process: true
formal_evidence_detail: "handoff machine prosthesis_subprocess @ 2026-12-23T21:33:49Z; verify-process-integrity: OK; session TECH=APTO GIT=APTO"
git_evidence_digest: "0fea8f4d5d17735d30bb6e62e18f40c2"
checks:
  global: NO_APTO
  branch: APTO
  git_changes: APTO
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC-1: NO_APTO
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
  DOC_ORACLE_RED_FILE: APTO
  KA_TOR_01: APTO
oracle_evidence:
  oracle_red_log: docs/refactors/aut-338-sddia-aduana-core/oracle-red.log
  oracle_green_log: docs/refactors/aut-338-sddia-aduana-core/oracle-green.log
  sddia_aduana_lib: "13 passed; exit 0"
  sddia_qa_lib: "162 passed; exit 0"
  execute_process_lib: "1408 passed; 4 failed; 1 ignored; exit 101"
  gate_no_env_bypass: "ok: true; violation_count: 0; scanned_files: 381"
  verify_compiled_capsules: "success: true; binary_count: 41; crate_count: 41; missing_count: 0; stale_count: 0"
  envelope_serializes_exit_code_field: passed
git_changes:
  branch: refactor/aut-338-sddia-aduana-core
  base: main
  source: mcp-git-manager-status
  head_sha_fs: e0a4b62d9be685e6e54682d2eddca7f4a3f49ef6
  base_sha_fs: e0a4b62d9be685e6e54682d2eddca7f4a3f49ef6
  paths:
  - SddIA/Cargo.lock
  - SddIA/Cargo.toml
  - SddIA/engine/execute-process/Cargo.toml
  - SddIA/engine/execute-process/src/core/env.rs
  - SddIA/engine/execute-process/src/core/env_parse.rs
  - SddIA/engine/execute-process/src/core/paths.rs
  - SddIA/engine/execute-process/src/core/repo.rs
  - SddIA/engine/execute-process/src/engine/capsule_digest.rs
  - SddIA/engine/execute-process/src/engine/capsule_paths.rs
  - SddIA/engine/execute-process/src/engine/capsules.rs
  - SddIA/engine/execute-process/src/envelope.rs
  - SddIA/engine/sddia-aduana/
  - docs/audits/AUT-338.md
  - docs/refactors/aut-338-sddia-aduana-core/
blocking_findings:
- "AC-1 K-LIB-GREEN: sddia-qa run-cargo-test --json -- -p execute-process --lib → exit 101; 1408 passed; 4 failed; 1 ignored. Fallos: engine::handlers::aiua_stimulus::tests::{lab_mock_empty_memories_yields_duration_and_thought_id, lab_mock_overlay_delegar_habito_does_not_join_ingest, lab_mock_overlay_intent_dispatches_domain_without_tqm, lab_rate_limited_primary_falls_back_to_gemini}. Mensaje: memory provider config: capability_di.bindings ausente en Cúmulo. El oráculo PBI exige los tres --lib en verde."
non_blocking_findings:
- "Ola 0 oracle-red.log registró 2 fallos distintos en execute-process --lib (evolution_write_before_digest_auto_seal_tests). En Argos esos 6 tests del filtro pasan (exit 0). No sustituyen el rojo actual de AC-1."
- "Los 4 tests aiua escriben un Cúmulo de fixture sin capability_di.bindings y solo se ejecutan si existen ELF debug (lancedb-memory-adapter, llm-router, antigravity-cli-executor) bajo SddIA/target/debug. Esos binarios están presentes. handlers/aiua_stimulus.rs y memory_provider_resolve.rs no figuran en el porcelain de esta entrega."
- "verify-compiled-capsules se invocó sin poder inyectar SDDIA_ALLOW_STALE_RUNTIME=0 (run_check no expone env). El JSON devolvió success: true y stale_count: 0."
- "Rama y main apuntan al mismo SHA e0a4b62d…; la entrega sigue en worktree (sin commit de forja). git_changes copia porcelain git-manager de esta sesión."
- "Correlato evolution AUT-338 ausente en esta fase; corresponde a DCC si el gate lo exige."
---

# Validación — aut-338-sddia-aduana-core (`AUT-338`)

Argos / Verificación. Evidence Bridge `prosthesis_subprocess` @ `2026-12-23T21:33:49Z`: `TECH_FORMAL_EXECUTE_PROCESS=APTO`, `GIT_EVIDENCE_VIA_GIT_MANAGER=APTO` (`verify-process-integrity: OK`; digest `0fea8f4d5d17735d30bb6e62e18f40c2`). **Global: NO_APTO** por AC-1.

## Criterios de aceptación

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-1 `K-LIB-GREEN` | **NO_APTO** | Live: `sddia-aduana --lib` 13 passed exit 0; `sddia-qa --lib` 162 passed exit 0; `execute-process --lib` **exit 101**, 1408 passed, 4 failed, 1 ignored. |
| AC-2 `K-DEPS-IO` | APTO | `SddIA/engine/sddia-aduana/Cargo.toml` solo serde/serde_json/serde_yaml/regex/sha2/hex + tempfile dev; porcelain sin `SddIA/sddia-io/`. |
| AC-3 `K-NO-ENV-BYPASS` | APTO | Live `gate-no-env-bypass --json`: `ok: true`, `violation_count: 0`, `scanned_files: 381`. `LEGACY_SKIP_PENDING_DI` sin filas nuevas de `sddia-aduana`. |
| AC-4 `K-KA-TOR-01` | APTO | Live `verify-compiled-capsules --json`: `success: true`, `binary_count == crate_count == 41`, `missing_count: 0`, `stale_count: 0`. Crate lib sin `src/main.rs`. |
| AC-5 `K-CLI-DA2` | APTO | Test `envelope_serializes_exit_code_field` verde en crate nuevo; JSON de gates con paths relativos (`SddIA/target/...`). |
| AC-6 `K-REEXPORT` | APTO | `sddia-qa --lib` 162 passed; `sddia-qa/Cargo.toml` sigue `execute-process` por path; shims `pub use sddia_aduana::…`. |

## Aduana Evidence Bridge + KM

| Check | Estado | Nota |
|-------|--------|------|
| TECH_FORMAL_EXECUTE_PROCESS | APTO | Copia handoff machine: `formal_execute_process: true`; `verify-process-integrity: OK` |
| GIT_EVIDENCE_VIA_GIT_MANAGER | APTO | Copia bridge; `git_manager_invoked: true`; digest `0fea8f4d…`. Porcelain MCP `git_status` de esta sesión. |
| RBAC_AUTHORING_KM_POLICY | APTO | `docs/todos/pending/` vacío; sin ficheros AUT-338 bajo `docs/todos/**`; Argos no escribe KM. |
| branch | APTO | `.git/HEAD` → `refs/heads/refactor/aut-338-sddia-aduana-core` |
| git_changes | APTO | Porcelain alineado al corpus: crate nuevo, shims orquestador, lock/workspace, persist_ref. `sddia-io` y `sddia-qa` ausentes del diff. |

## Auditoría estructural (path-assert)

- Crate `SddIA/engine/sddia-aduana` presente; `src/main.rs` ausente; `lib.rs` exporta `core`/`engine`/`envelope`.
- Corpus L-MOVE materializado; shims en `execute-process` para env/paths/repo/digest/paths/envelope.
- D-SPLIT: `sddia-aduana::engine::capsules` contiene spawn/parse/wasmtime; `execute-process` retiene F5/Cerbero/tracker/`invoke_git_manager*`.
- D-PATHS: `capsule_paths` usa `crate::core::paths::load_paths_config`; `workspace.rs` permanece con `pub use crate::core::paths::load_paths_config`.
- D-FM: helper local `parse_frontmatter` en `capsule_paths.rs`.
- `SddIA/Cargo.toml` `default-members` incluye `engine/sddia-aduana`; `execute-process` declara path-dep `sddia-aduana`.

## Coherencia documental

Cascada presente: `objectives.md`, `clarify.md`, `spec.md`, `plan.md`, `implementation.md`, `execution.md`, `oracle-red.log`, `oracle-green.log`, `validacion.md`. Frontmatter YAML en la cascada. `tracker.provider: linear` → `pbi_archived: false`.

Tekton dejó `validacion.md` en `PENDIENTE_ARGOS` / AC-1 `PARCIAL`. Esa cifra no era el oráculo vivo de esta sesión Argos.

## Veredicto

**fail** — AC-1 no cumple el oráculo de los tres `--lib` en verde. El resto de AC, KA-TOR-01, reexport QA y aduana Evidence Bridge (TECH/GIT/KM/branch/git_changes) están APTO. No apto para DCC hasta cerrar AC-1.
