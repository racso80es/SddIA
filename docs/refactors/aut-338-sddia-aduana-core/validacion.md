---
feature_name: aut-338-sddia-aduana-core
created: 2026-12-24
updated: 2026-12-24T06:53:32Z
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
norm_ref: features-documentation-pattern
global: APTO
verdict: ok
approval_status: apto
delivery_state: verified
pbi_archived: false
git_manager_invoked: true
git_evidence_source: evidence-bridge-session-prosthesis_subprocess+handoff-machine+mcp-git-status
formal_execute_process: true
formal_evidence_detail: 'handoff machine prosthesis_subprocess @ 2026-12-24T06:53:32Z; verify-process-integrity: OK; session TECH=APTO GIT=APTO'
git_evidence_digest: f79f1504ca85464ef871997aa351c0f0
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
  DOC_ORACLE_RED_FILE: APTO
  KA_TOR_01: APTO
oracle_evidence:
  oracle_red_log: docs/refactors/aut-338-sddia-aduana-core/oracle-red.log
  oracle_green_log: docs/refactors/aut-338-sddia-aduana-core/oracle-green.log
  sddia_aduana_lib: 13 passed; exit 0
  execute_process_lib: 1412 passed; 0 failed; 1 ignored; exit 0
  sddia_qa_lib: 162 passed; exit 0
  gate_no_env_bypass: 'ok: true; violation_count: 0; scanned_files: 381'
  verify_compiled_capsules: 'success: true; binary_count: 41; crate_count: 41; missing_count: 0; stale_count: 0'
  envelope_serializes_exit_code_field: passed
git_changes:
  branch: refactor/aut-338-sddia-aduana-core
  base: main
  source: mcp-git-manager-status+repo-baseline-status+evolution-correlato
  head_sha: dbde9b114bbab5e0ab5242c37792bac9e2b074d9
  base_sha: 237c0fb04dbb6624ebd42ad69d4f9ec0ecee0737
  porcelain_paths:
  - docs/refactors/aut-338-sddia-aduana-core/clarify.md
  - docs/refactors/aut-338-sddia-aduana-core/execution.md
  - docs/refactors/aut-338-sddia-aduana-core/implementation.md
  - docs/refactors/aut-338-sddia-aduana-core/objectives.md
  - docs/refactors/aut-338-sddia-aduana-core/oracle-green.log
  - docs/refactors/aut-338-sddia-aduana-core/plan.md
  - docs/refactors/aut-338-sddia-aduana-core/spec.md
  - docs/refactors/aut-338-sddia-aduana-core/validacion.md
  - docs/refactors/aut-338-sddia-aduana-core/_agent_handoff.md
  delivery_paths:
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
  - SddIA/evolution/425e2d28-c56c-4cb2-afc0-7490d4291817.md
  - docs/audits/AUT-338.md
  - docs/refactors/aut-338-sddia-aduana-core/
blocking_findings: []
non_blocking_findings:
- 'verify-compiled-capsules se invocó sin poder inyectar SDDIA_ALLOW_STALE_RUNTIME=0 (run_check no expone env). El JSON devolvió success: true, stale_count: 0 y binary_count == crate_count == 41.'
- Ola 0 oracle-red.log registró 2 fallos en execute-process --lib (evolution_write_before_digest_auto_seal_tests). En esta sesión Argos la suite --lib cierra 1412 passed, 0 failed, exit 0.
- La auditoría Argos previa (2026-12-23) marcó AC-1 NO_APTO por 4 tests aiua_stimulus (capability_di.bindings). En esta sesión esos fallos no se reproducen; el oráculo PBI de los tres --lib está en verde.
- execution.md de Tekton aún cita 2 fallos locales de execute-process; la evidencia viva de esta verificación los sustituye.
- git-manager diff_name_only no está expuesto en MCP/run_check; AC-2 sddia-io se acredita con porcelain vacío de ese árbol, correlato evolution sin paths sddia-io y lectura viva de SddIA/sddia-io.
execution_id: 7c70629d-dc78-4ae0-93f0-db7d4c15f57f
validated_base_sha: 237c0fb04dbb6624ebd42ad69d4f9ec0ecee0737
validated_head_sha: cf3b4da440d1183e545ebc909fb0f3eb08da2f21
validated_tree_sha: a5f0e6d5cf866ff53cbefc596611e8d3e534cdc0
diff_digest: sha256:7ff60b95430ef77834a761ef645f8a4cf3e2ebc24b97832c647b7609cd061ca3
---

# Validación — aut-338-sddia-aduana-core (`AUT-338`)

Argos / Verificación. Evidence Bridge `prosthesis_subprocess` @ `2026-12-24T06:53:32Z`: `TECH_FORMAL_EXECUTE_PROCESS=APTO`, `GIT_EVIDENCE_VIA_GIT_MANAGER=APTO` (`verify-process-integrity: OK`; digest `f79f1504ca85464ef871997aa351c0f0`). **Global: APTO**.

PBI leído: `PBI-CORE-MOTOR-OLA1-SDDIA-ADUANA-CORE` (refine `ecc372d4-50db-4a84-be08-9168cdb545a0`). Semilla: extraer núcleo puro de Aduana a crate lib `SddIA/engine/sddia-aduana`, reexports y compatibilidad `sddia-qa`; `sddia-io` intacto.

## Criterios de aceptación

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-1 `K-LIB-GREEN` | APTO | Live `sddia-qa run-cargo-test --json`: `sddia-aduana --lib` 13 passed exit 0; `execute-process --lib` 1412 passed, 0 failed, 1 ignored, exit 0; `sddia-qa --lib` 162 passed exit 0. |
| AC-2 `K-DEPS-IO` | APTO | `SddIA/engine/sddia-aduana/Cargo.toml` solo serde/serde_json/serde_yaml/regex/sha2/hex + tempfile dev. `Cargo.lock` paquete `sddia-aduana` con las mismas deps. Porcelain y correlato evolution sin `SddIA/sddia-io/`. |
| AC-3 `K-NO-ENV-BYPASS` | APTO | Live `gate-no-env-bypass --json`: `ok: true`, `violation_count: 0`, `scanned_files: 381`. `LEGACY_SKIP_PENDING_DI` sin filas `sddia-aduana`. |
| AC-4 `K-KA-TOR-01` | APTO | Live `verify-compiled-capsules --json`: `success: true`, `binary_count == crate_count == 41`, `missing_count: 0`, `stale_count: 0`. Crate lib sin `src/main.rs`. |
| AC-5 `K-CLI-DA2` | APTO | Test `envelope_serializes_exit_code_field` verde en crate nuevo. JSON de gates con paths relativos (`SddIA/target/...`). |
| AC-6 `K-REEXPORT` | APTO | `sddia-qa --lib` 162 passed; `sddia-qa/Cargo.toml` sigue `execute-process` por path; shims `pub use sddia_aduana::…`. |

## Aduana Evidence Bridge + KM

| Check | Estado | Nota |
|-------|--------|------|
| TECH_FORMAL_EXECUTE_PROCESS | APTO | Copia handoff machine: `formal_execute_process: true`; `verify-process-integrity: OK`; source `prosthesis_subprocess`. |
| GIT_EVIDENCE_VIA_GIT_MANAGER | APTO | Copia bridge; `git_manager_invoked: true`; digest `f79f1504…`. Porcelain MCP `git_status` + `repo-baseline-status --json`. |
| RBAC_AUTHORING_KM_POLICY | APTO | `docs/todos/pending/` vacío; sin ficheros AUT-338 bajo `docs/todos/**`; Argos no escribe KM. |
| branch | APTO | `.git/HEAD` → `refs/heads/refactor/aut-338-sddia-aduana-core`; HEAD `dbde9b11…` ≠ main `237c0fb0…`. |
| git_changes | APTO | Worktree sucio solo en persist_ref. Forja materializada: crate nuevo, shims orquestador, lock/workspace, correlato evolution. `sddia-io` y `sddia-qa` ausentes del porcelain. |

## Auditoría estructural (path-assert)

- Crate `SddIA/engine/sddia-aduana` presente; `src/main.rs` ausente; `lib.rs` exporta `core`/`engine`/`envelope`.
- Corpus L-MOVE materializado; shims en `execute-process` para env/env_parse/paths/repo/digest/capsule_paths/envelope.
- D-SPLIT: `sddia-aduana::engine::capsules` contiene spawn/parse/wasmtime; `execute-process` retiene F5/Cerbero/tracker/`invoke_git_manager*`.
- D-PATHS: `capsule_paths` usa `crate::core::paths::load_paths_config`; `workspace.rs` permanece con `pub use crate::core::paths::load_paths_config`.
- D-FM: helper local `parse_frontmatter` en `capsule_paths.rs`.
- D-LAB: tests de anclaje serializados con `CapsuleAnchorEnvGuard` (sin `eda_port`).
- `SddIA/Cargo.toml` `default-members` incluye `engine/sddia-aduana`; `execute-process` declara path-dep `sddia-aduana`.
- Módulos movidos del crate nuevo no importan `execute_process`.

## Coherencia documental

Cascada presente: `objectives.md`, `clarify.md`, `spec.md`, `plan.md`, `implementation.md`, `execution.md`, `oracle-red.log`, `oracle-green.log`, `validacion.md`. Frontmatter YAML en la cascada. `tracker.provider: linear` → `pbi_archived: false`. Correlato evolution `425e2d28-c56c-4cb2-afc0-7490d4291817` cubre el material SddIA de la extracción.

## Veredicto

**ok** — AC-1..AC-6, KA-TOR-01, reexport QA y aduana Evidence Bridge (TECH/GIT/KM/branch/git_changes) están APTO. Entrega apta para cierre documental / DCC.