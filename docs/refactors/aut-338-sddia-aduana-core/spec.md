---
feature_name: aut-338-sddia-aduana-core
created: "2026-12-23"
process: refactorization
purpose: "Spec técnica — extraer núcleo puro de Aduana a crate lib SddIA/engine/sddia-aduana (AUT-338; Motor Ola 1 1/4)"
base: main
branch_name: refactor/aut-338-sddia-aduana-core
persist_ref: docs/refactors/aut-338-sddia-aduana-core
tracker_ref: AUT-338
pbi_ref: AUT-338
document_id: PBI-CORE-MOTOR-OLA1-SDDIA-ADUANA-CORE
execution_id: "0923ca58-715a-464d-a9df-ec8505ec743f"
refinement_execution_id: "ecc372d4-50db-4a84-be08-9168cdb545a0"
scope: "sddia-aduana, execute-process reexport, sddia-qa compat, sddia-io intacto"
agent: dedalo
phase: diseno-refactor
status: design-ready
norm_ref: features-documentation-pattern
related_refs: ["AUT-335", "AUT-336", "AUT-337", "MAN-36", "KA-TOR-01"]
project_slug: core
---

# Especificación técnica — aut-338-sddia-aduana-core (`AUT-338`)

Decisiones bloqueadas: laudos `L-*` de `clarify.md`. Esta spec fija el cómo: crate lib, corpus de traslado, mecanismos `L-RESIDUAL`, partición de `capsules.rs`, reexport y oráculos. El alcance permanece el de Mayeuta. Baseline HEAD de diseño: crate `SddIA/engine/sddia-aduana` **ausente** (`fs_list` → `No such file or directory`).

## 0. Inventario de evidencia (HEAD diseño)

| Hecho | Evidencia |
|-------|-----------|
| Crate destino | `SddIA/engine/sddia-aduana` ausente; `SddIA/engine/` = `execute-process`, `sddia-process-guard`, `sddia-telemetry-rollup` |
| Workspace Cargo | `members` ya incluye `"engine/*"`; `default-members` de motor = `engine/execute-process`, `engine/sddia-process-guard`, `engine/sddia-telemetry-rollup` |
| `execute-process` | Lib + bin; `description`: «Aduana Universal de Ejecución»; deps de dominio/satélite + `sddia-io`; `lib.rs` exporta `core`, `engine`, `envelope`, `forges` |
| `lib.rs` superficie | Reexports vigentes: `find_repo_root`, `apply_deterministic_process_defaults`, `load_process_def` / `normalize_request` / `validate_process_inputs`, `emit` / `OrchestratorEnvelope`, `run_process`, `materialize_by_inputs` |
| MAN-36 | `core/env.rs` + `core/env_parse.rs`; `main.rs` llama `load_hierarchical_env`; QA `sanitized_config` llama `load_hierarchical_env_merged` |
| Cúmulo | `core/paths.rs::load_paths_config` lee `SddIA/core/cumulo.paths.json` + overlay `.SddIA/local.paths.json` |
| KA-TOR-01 | `engine/capsule_digest.rs` (digest/sha256/hex/regex); `engine/capsule_paths.rs` (`SCAN_ROOTS`, testigo `.sha256`, `resolve_capsule_native_checked`); gate QA importa `execute_process::engine::capsule_paths::load_compiled_capsule_roots` |
| Residual paths | `capsule_paths.rs` usa `super::workspace::load_paths_config`; `workspace.rs` es `pub use crate::core::paths::load_paths_config` |
| Residual parser | `capsule_paths.rs` usa `crate::core::parser::parse_frontmatter` solo en `genome_source_sha256` |
| Residual test | tests `capsule_paths` usan `crate::engine::eda_port::test_lab::ParallelLabGuard` |
| Envelope | `envelope.rs`: `OrchestratorEnvelope` + `emit`; test `envelope_serializes_exit_code_field` |
| `capsules.rs` | primitivas `invoke_capsule_subprocess` / `parse_capsule_stdout`; fachada Cerbero `invoke_capsule_json` / `invoke_tool_capsule_json`; F5 `file_tracker_adapter::dispatch`; Cerbero DI; gates tracker; `invoke_git_manager*`; `sddia_io::outbound_lab` solo en `invoke_tool_for_process` |
| Consumidor QA | `sddia-qa` depende de `execute-process` por path. Imports observados de núcleo: `core::{repo,parser,paths,env,resolver}`, `engine::capsule_paths::load_compiled_capsule_roots`, `engine::capsules::invoke_tool_capsule_json`, más módulos que **no** viajan (`done_gate`, `execution_registry`, `eda_coverage`, `memory_provider_resolve`, `accept_pr_remote_ci`, `forges`, …) |
| `gate_no_env_bypass` | Recorre `SddIA/engine`; lista `LEGACY_SKIP_PENDING_DI` **sin** entradas de los módulos L-MOVE |
| KA-TOR discover | `discover_crates` / `discover_binary_crates` exige `src/main.rs`; crate lib no incrementa `crate_count` |
| Seal inverso | `capsule_seal::expand_seal_targets_with_inverse_path_deps` recorre `collect_path_dep_dirs`; tras path-dep `sddia-aduana`, un cambio en el crate nuevo expande `execute-process` y `sddia-qa` |
| Git (git-manager) | `?? docs/refactors/aut-338-sddia-aduana-core/` + `?? docs/audits/AUT-338.md` |

## 1. Principio rector

```text
sddia-aduana     →  núcleo puro (env MAN-36, Cúmulo/paths, KA-TOR digest/resolución, envelope, spawn+parse JSON)
execute-process  →  orquestador + F5/Cerbero/tracker/git-manager + reexport 1:1 de la superficie pública actual
sddia-qa         →  sigue importando execute_process::*; cero dependencia obligatoria a sddia-aduana
sddia-io         →  árbol intacto
```

Grafo de crates permitido:

```text
sddia-qa → execute-process → sddia-aduana
sddia-aduana → execute-process   ← PROHIBIDO
```

`sddia-io` permanece opcional en el crate nuevo. Hoy las primitivas de spawn/parse **no** importan `sddia_io`; el único `use sddia_io` de `capsules.rs` vive en `invoke_tool_for_process`, que permanece en `execute-process`.

## 2. Crate `SddIA/engine/sddia-aduana` (L-CRATE / L-NOBIN)

### 2.1 Manifiesto

- Ruta: `SddIA/engine/sddia-aduana/`.
- `[package] name = "sddia-aduana"`, `edition = "2021"`, `version = "0.1.0"`.
- `[lib] name = "sddia_aduana"`, `path = "src/lib.rs"`.
- **Sin** `src/main.rs`, **sin** `[[bin]]`.
- Miembro del workspace vía `"engine/*"` (ya declarado). Añadir `"engine/sddia-aduana"` a `default-members` de `SddIA/Cargo.toml`.

### 2.2 Dependencias permitidas

Solo crates de infraestructura ya usados por los módulos movidos:

| Crate | Uso |
|-------|-----|
| `serde` / `serde_json` | envelope, paths, parse JSON de cápsula |
| `serde_yaml` | helper de frontmatter del genoma (D-FM) |
| `regex` | `env_parse` + `capsule_digest` |
| `sha2` / `hex` | digest KA-TOR |
| `sddia-io` | **opcional**; solo si Tekton demuestra un `use sddia_io` en un módulo movido. Consumir el crate **sin** diff en `SddIA/sddia-io/` |

`[dev-dependencies]`: `tempfile` (tests movidos).

### 2.3 Dependencias prohibidas (AC-2)

`execute-process`, `sw-cycle-persist`, `file-tracker-adapter`, `user-preference-core`, `sddia-core-memory`, `sw-memory-projector`, `repo-retention-purger`, y cualquier otro crate de dominio/satélite hoy declarado por `execute-process`.

### 2.4 Superficie `src/lib.rs` del crate nuevo

```rust
pub mod core;
pub mod engine;
pub mod envelope;

pub use core::repo::find_repo_root;
pub use envelope::{emit, OrchestratorEnvelope};
```

`core/mod.rs` del crate nuevo: `env`, `env_parse`, `paths`, `repo` (y el helper D-FM si se materializa como módulo).

`engine/mod.rs` del crate nuevo: `capsule_digest`, `capsule_paths`, `capsules` (solo núcleo D-SPLIT).

## 3. Corpus de traslado (L-MOVE)

Mover **físicamente** (contenido + tests `#[cfg(test)]` colocalizados, con los ajustes D-LAB / D-FM / D-PATHS):

| Origen `execute-process/src/` | Destino `sddia-aduana/src/` |
|-------------------------------|-----------------------------|
| `core/env.rs` | `core/env.rs` |
| `core/env_parse.rs` | `core/env_parse.rs` |
| `core/paths.rs` | `core/paths.rs` |
| `core/repo.rs` | `core/repo.rs` |
| `engine/capsule_digest.rs` | `engine/capsule_digest.rs` |
| `engine/capsule_paths.rs` | `engine/capsule_paths.rs` |
| `envelope.rs` | `envelope.rs` |
| núcleo de `engine/capsules.rs` (D-SPLIT) | `engine/capsules.rs` |

Tras el movimiento, los orígenes en `execute-process` pasan a ser **shims de reexport** (`pub use sddia_aduana::...`) o se sustituyen por `pub use` en el `mod.rs` padre. La ruta pública `execute_process::core::env`, `execute_process::engine::capsule_paths`, `execute_process::envelope` permanece.

## 4. Mecanismos L-RESIDUAL (cierre Dedalo)

### 4.1 D-PATHS — `load_paths_config`

`capsule_paths.rs` deja de llamar `super::workspace::load_paths_config` y llama `crate::core::paths::load_paths_config` (el módulo `paths` viaja con el crate).

`execute-process/src/engine/workspace.rs` **permanece** y conserva:

```rust
pub use crate::core::paths::load_paths_config;
```

`core::paths` en `execute-process` es reexport de `sddia_aduana::core::paths`. Cero dependencia inversa.

### 4.2 D-FM — `parse_frontmatter`

`core/parser.rs` **no** entra al corpus L-MOVE (QA y el binario importan `execute_process::core::parser`).

Mecanismo: helper **privado o `pub(crate)`** dentro de `sddia-aduana` (p. ej. `engine/capsule_paths.rs` o `core/frontmatter.rs`) que replica **el mismo contrato** que `parse_frontmatter`:

```text
fn(...) -> Result<HashMap<String, serde_yaml::Value>, String>
```

1. Leer el `.md` (`read_to_string`).
2. `split("---")`; si `parts.len() < 3` → `Ok(HashMap::new())`.
3. `serde_yaml::from_str(parts[1].trim())` → error de YAML se propaga como `Err` (paridad con `e.to_string()`).
4. Si el valor **no** es `Mapping` → `Ok(HashMap::new())`; si es mapping, solo claves `as_str()`.

`genome_source_sha256` usa ese helper. El digest de anclaje KA-TOR-01 debe coincidir con el parser actual (mismo recorte YAML). Prohibido que `sddia-aduana` importe `execute_process::core::parser`.

### 4.3 D-LAB — `ParallelLabGuard`

Los tests movidos de `capsule_paths` (`legacy_returns_first_profile_file`, `anchored_rejects_without_witness`) **no** pueden referenciar `crate::engine::eda_port`. Serializar con el mutex ya existente `capsule_anchor_process_lock` / `CapsuleAnchorEnvGuard`. Prohibido mover `eda_port`.

### 4.4 D-SPLIT — partición de `capsules.rs`

**Viaja a `sddia-aduana::engine::capsules`:**

- Helpers wasmtime (`wasmtime_candidate_paths`, `wasmtime_executable`, `has_wasmtime`, `inject_wasmtime_sddia_env`). Deben quedar **`pub` o `pub(crate)` reexportados** porque `resolve_capsule` permanece en `execute-process` y hoy llama `has_wasmtime()`.
- `pub fn invoke_capsule_subprocess`.
- `pub fn parse_capsule_stdout`.
- Reexports actuales de resolución: `resolve_capsule_native`, `resolve_capsule_native_checked`, `resolve_capsule_wasm`, `compute_capsule_source_digest`, `write_capsule_witness`, `anchor_enabled`, `CapsuleResolveError` (origen real: `capsule_paths`).
- Tests unitarios de esas primitivas (`parse_capsule_last_line_json`, candidatos wasmtime).

**Permanece en `execute-process/src/engine/capsules.rs`:**

- `validate_capsule_kind_against_ssot` + `cerbero_di_rbac::record_capsule_kind_mismatch` (L-F5-STAY).
- `resolve_capsule` (resolución + chequeo de kind); consume `has_wasmtime` reexportado.
- `invoke_capsule_json` / `invoke_tool_capsule_json` / `invoke_capsule_json_labeled` (Cerbero de kind + fallback WASM→nativo).
- `CapsuleInvokeResult`, `unwrap_tool_body`, `finalize_capsule_body`, `tool_invoke_error_message`.
- `invoke_tool` / `invoke_tool_for_process` (F5 `file-tracker-adapter::dispatch`, Cerbero `sw-cycle-persist`, gates tracker, mock lab Linear vía `sddia_io::outbound_lab`).
- `invoke_git_manager` / `invoke_git_manager_for` (L-GITMGR): cuerpo consume las primitivas reexportadas; semántica intacta.
- `invoke_shell_executor`, `invoke_action`.
- Tests `aut118_resolve_capsule_rejects_kind_mismatch`, `ac_aut328_invoke_denies_seal_before_spawn`, y los de `tool_invoke_error_message` / `finalize_capsule` / `shell_wasm_followup`.

La fachada que permanece **delega** spawn/parse/resolución nativa en `sddia_aduana::engine::capsules` (o en los reexports de `execute_process::engine::capsules`). `sddia-qa` sigue importando `execute_process::engine::capsules::invoke_tool_capsule_json`.

`invoke_capsule_subprocess` en el crate nuevo conserva la firma actual `(repo, kind, path, stdin_payload) -> Result<(stdout, stderr, rc), String>` y el fallback interno «wasm sin wasmtime → nativo» vía `resolve_capsule_native`.

## 5. Reexport en `execute-process` (L-REEXPORT / L-QA-COMPAT / L-ENVELOPE)

`SddIA/engine/execute-process/Cargo.toml` añade:

```toml
sddia-aduana = { path = "../sddia-aduana" }
```

`execute-process/src/lib.rs` conserva **íntegro** el bloque público actual:

```rust
pub mod core;
pub mod engine;
pub mod envelope;
pub mod forges;

pub use core::repo::find_repo_root;
pub use core::defaults::apply_deterministic_process_defaults;
pub use core::resolver::{load_process_def, normalize_request, validate_process_inputs};
pub use envelope::{emit, OrchestratorEnvelope};
pub use engine::run_process;
pub use forges::materialize_by_inputs;
```

Shims mínimos (ejemplo canónico; Tekton puede usar `pub use` en `mod.rs` equivalente):

```rust
// core/mod.rs
pub use sddia_aduana::core::{env, env_parse, paths, repo};
pub mod parser;
pub mod resolver;
// … módulos que no viajan

// engine/mod.rs
pub use sddia_aduana::engine::{capsule_digest, capsule_paths};

// envelope.rs
pub use sddia_aduana::envelope::*;
```

Módulos que QA importa y **no** viajan (`parser`, `resolver`, `done_gate`, `execution_registry`, `eda_coverage`, `actions`, `memory_provider_resolve`, `accept_pr_remote_ci`, …) permanecen implementados en `execute-process` y siguen exportados.

`sddia-qa/Cargo.toml` **no** cambia en este PBI.

`execute-process/src/main.rs` puede seguir usando `execute_process::core::env`, `execute_process::envelope`, `execute_process::engine::capsules::{invoke_action, invoke_tool_capsule_json}`.

Call-sites internos de `execute-process` (`capsule_seal`, `actions`, `workspace`, …) siguen compilando contra `crate::engine::capsule_paths` / `crate::core::paths` gracias al reexport.

## 6. Permanencias (L-F5-STAY / L-GITMGR / L-IO / L-KATOR)

- Despacho F5, Cerbero y gates de tracker: `execute-process`.
- `invoke_git_manager*`: diff vacío de comportamiento; el cuerpo puede actualizar imports internos hacia las primitivas reexportadas.
- Gate `verify-compiled-capsules`: permanece en `sddia-qa`; `discover_crates` sigue exigiendo `src/main.rs`.
- `capsule_seal`: permanece. El mapeo `paths_to_capsule_names` cubre `SddIA/engine/execute-process/`; el cierre inverso de path-deps cubre `SddIA/engine/sddia-aduana/` una vez `execute-process` declare esa path-dep. No ampliar el mapper salvo que AC-4 falle.
- `sddia-io`: `git diff -- SddIA/sddia-io/` vacío.
- Cero binarios nuevos.

## 7. Gate `gate_no_env_bypass` (L-ENV-GATE)

- El scan ya recorre `SddIA/engine`, así que `sddia-aduana/src/` entra solo.
- Cero lecturas productivas de `SDDIA_LAB_SKIP_*` en el crate nuevo.
- Prohibido añadir filas a `LEGACY_SKIP_PENDING_DI`.
- `SDDIA_LAB_MOCK_OUTBOUND` y `SDDIA_CAPSULE_ANCHOR` **no** son `SDDIA_LAB_SKIP_*`; pueden permanecer en el núcleo movido con la semántica actual.

## 8. Corpus mutable (cerrado)

**Alta:**

- `SddIA/engine/sddia-aduana/**`
- `SddIA/Cargo.toml` (`default-members`)
- `SddIA/Cargo.lock`

**Mutación de orquestador:**

- `SddIA/engine/execute-process/Cargo.toml`
- `SddIA/engine/execute-process/src/lib.rs` (solo si hace falta alinear reexports; el bloque público actual se conserva íntegro)
- `SddIA/engine/execute-process/src/core/{mod.rs,env.rs,env_parse.rs,paths.rs,repo.rs}`
- `SddIA/engine/execute-process/src/engine/{mod.rs,capsule_digest.rs,capsule_paths.rs,capsules.rs,workspace.rs}` (workspace: solo si el `pub use` de paths debe apuntar al reexport)
- `SddIA/engine/execute-process/src/envelope.rs`
- `SddIA/engine/execute-process/src/main.rs` (imports; contratos CLI intactos)
- Call-sites internos que dejen de resolver tras el shim (ajuste de `use` únicamente)

**Documentación de fase (Tekton/Argos):** bajo `persist_ref`.

**Prohibido mutar:** `SddIA/sddia-io/**`, `SddIA/tools/sddia-qa/**` (salvo que un import deje de compilar; L-QA-COMPAT exige que **no** haga falta), `docs/todos/**`, `invoke_git_manager*` semántica, genoma de cápsulas vía edición manual.

## 9. Oráculos mecánicos (Ola 0 obligatoria)

Captura: `docs/refactors/aut-338-sddia-aduana-core/oracle-red.log` **antes** de mutar código productivo (`KZ-PRM-01`). Canal canónico de tests: binario `sddia-qa run-cargo-test` invocado vía `skill:shell-executor` (Cerbero no abre `cargo` ni git crudo). Git: solo `skill:git-manager`.

| ID | Criterio | Oráculo mecánico | Rojo esperado (Ola 0) |
| :--- | :--- | :--- | :--- |
| AC-1 `K-LIB-GREEN` | Suites `--lib` en verde | `sddia-qa run-cargo-test --json -- -p sddia-aduana --lib` + `-p execute-process --lib` + `-p sddia-qa --lib` | `-p sddia-aduana` falla: package inexistente |
| AC-2 `K-DEPS-IO` | Cero deps prohibidas; `sddia-io` intacto | Lectura de `SddIA/engine/sddia-aduana/Cargo.toml` + `skill:git-manager` `diff_name_only` acotado a `SddIA/sddia-io/` | Manifiesto destino ausente |
| AC-3 `K-NO-ENV-BYPASS` | `0` violaciones | `sddia-qa gate-no-env-bypass --json` → `ok: true`, `violation_count: 0` | Gate puede estar verde en HEAD; el oráculo de no-regresión se re-ejecuta post-extracción. Ola 0 documenta baseline |
| AC-4 `K-KA-TOR-01` | Paridad cápsulas | Tras rebuild+sello de `execute-process` y `sddia-qa`: `SDDIA_ALLOW_STALE_RUNTIME=0` + `sddia-qa verify-compiled-capsules --json` → `success: true`, `binary_count == crate_count`, `missing_count: 0`, `stale_count: 0` | Drift si se toca el orquestador sin reseal. Un lib nuevo **no** incrementa `crate_count` |
| AC-5 `K-CLI-DA2` | `0` DA-2 y contratos CLI/JSON intactos | Tests `--lib` de `envelope` (p. ej. `envelope_serializes_exit_code_field`) + ausencia de rutas absolutas de host en JSON de los gates citados | N/A baseline; rojo si el envelope cambia de forma |
| AC-6 `K-REEXPORT` | Imports actuales de `sddia-qa` compilan | El mismo `sddia-qa run-cargo-test -- -p sddia-qa --lib` de AC-1 | N/A baseline; rojo si un reexport falta |

Oráculo auxiliar de diseño (Ola 0): `fs_list SddIA/engine` no contiene `sddia-aduana`.

## 10. Viabilidad RBAC (ejecutor Tekton)

`target_executor_rbac.allowed_policies` alineado a `agent:tekton`: `ecosystem-evolution`, `filesystem-ops`, `source-control`, `system-operations`, `chaos-engineering`, `tracker-operations`.

Proceso padre `refactorization` declara `ecosystem-evolution`, `filesystem-ops`, `source-control`.

| Cápsula en blueprint | Context / policies | Cruce |
|----------------------|--------------------|-------|
| `agent:tekton` | policies propias | OK |
| `skill:git-manager` | `source-control` | OK (proceso y Tekton) |
| `skill:filesystem-manager` | `filesystem-ops` | OK |
| `skill:shell-executor` | `system-operations` | OK vía Tekton para `cargo` y el binario `sddia-qa`; el proceso padre no declara `system-operations` — la forja delega en `agent:tekton`, no en shell crudo |
| `agent:argos` | fase Verificación | fuera de forja Dedalo; OK en proceso padre |

`sddia-qa` no figura en `SddIA/tools/index.md` como tool catalogada; el blueprint **no** declara `tool:sddia-qa`. Los oráculos se invocan como binario `SddIA/target/{debug,release}/sddia-qa` vía `skill:shell-executor`.

Sin cápsulas fuera de catálogo. Git solo `skill:git-manager`.

## 11. Fuera de alcance

- Tajos Motor Ola 1 2/4, 3/4, 4/4.
- Obligar a `sddia-qa` a depender de `sddia-aduana`.
- Mover `parser`, `resolver`, `workspace` (orquestación), `capsule_seal`, F5, Cerbero, tracker.
- Semillas `docs/todos/` desde Dedalo/Tekton/Argos.

## 12. Criterios de Done de diseño

- [x] `objectives.md` + `clarify.md` consumidos sin reabrir laudos.
- [x] Mecanismos D-PATHS / D-FM / D-LAB / D-SPLIT cerrados.
- [x] Oráculos AC-1..AC-6 con comando ejecutable.
- [x] `plan.md` con Ola 0 + tareas atomizables (1 commit / tarea).
