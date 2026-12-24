---
feature_name: aut-339-sddia-aduana-di-migration
created: "2026-12-24"
process: refactorization
purpose: "Spec técnica — migrar Cerbero RBAC R2, capability DI, execution_guard y peaje Raw_Execution_Finished a sddia-aduana (AUT-339; Motor Ola 1 2/4)"
base: main
branch_name: refactor/aut-339-sddia-aduana-di-migration
persist_ref: docs/refactors/aut-339-sddia-aduana-di-migration
tracker_ref: AUT-339
pbi_ref: AUT-339
document_id: PBI-CORE-MOTOR-OLA1-ADUANA-CERBERO-DI-PEAJE
refinement_execution_id: "42fe1cf3-6cc4-4883-afb6-6e648736fa56"
scope: "sddia-aduana DI/Cerbero/guard/peaje, invoke_capability, execute-process reexport, LEGACY_SKIP, sddia-io intacto"
agent: dedalo
phase: diseno-refactor
status: design-ready
norm_ref: features-documentation-pattern
related_refs: ["AUT-338", "KA-TOR-01", "AUT-163", "AUT-169"]
project_slug: core
execution_id: "9d9e5f15-1b14-4b18-9bd8-38057eab7081"
---
# Especificación técnica — aut-339-sddia-aduana-di-migration (`AUT-339`)

Decisiones bloqueadas: laudos `L-*` de `clarify.md`. Esta spec fija el cómo: deps del crate, corpus de traslado, mecanismos `L-RESIDUAL`, fachada `invoke_capability`, reexport, sincronización `LEGACY_SKIP_PENDING_DI` y oráculos. El alcance permanece el de Mayeuta. Baseline HEAD de diseño: crate `SddIA/engine/sddia-aduana` **presente** (AUT-338); módulos DI/Cerbero, `execution_guard`, peaje y fachada **ausentes** en el crate destino.

## 0. Inventario de evidencia (HEAD diseño)

| Hecho | Evidencia |
|-------|-----------|
| Crate destino | `SddIA/engine/sddia-aduana/{Cargo.toml,src/lib.rs}`; `src/` = `core/{env,env_parse,paths,repo}`, `engine/{capsule_digest,capsule_paths,capsules}`, `envelope`. `Cargo.toml` sin `execute-process`, sin `sddia-process-guard`, sin `sddia-io` |
| Workspace | `members` incluye `engine/*`; `default-members` incluye `engine/sddia-aduana` |
| `execute-process` | path-dep `sddia-aduana`, `sddia-io`, `sddia-process-guard`. Shims AUT-338: `core/{env,paths}` y `engine/{capsule_digest,capsule_paths}` = `pub use sddia_aduana::...`; `capsules.rs` reexporta spawn/parse |
| DI/Cerbero origen | `pub mod` locales: `cerbero_di_rbac.rs`, `cerbero_di_envelope.rs`, `capability_di_resolver.rs`, `capability_di_gate.rs`, `capability_di_output_validator.rs`. Skip productivo `SDDIA_LAB_SKIP_CAPABILITY_DI` |
| Reactor | `capability_di_reactor.rs` permanece; consume resolver/gate/Cerbero + `ProcessDef` + EDA |
| Guard | `execution_guard/{mod,composition,hooks,child_registry,tests,aut233_vaccines}` + `adapters/{clock,event_sink,heartbeat_store,proc_tree,workspace_digest,mod}`. `hooks::run_with_live_watchdog` llama `crate::engine::process_signals::request_cooperative_cancel`. `event_sink` llama `sddia_eda_catalog::stamp_published_event` + `eda_port::publish_ecst` |
| Peaje | `thermodynamic.rs` emite `Raw_Execution_Finished` y `Process_Execution_Completed`; lee `SDDIA_LAB_SKIP_PBI_ARCHIVE` / `SDDIA_LAB_SKIP_DELIVERY_CLOSE`. Acopla `fractal`, `telemetry_receipt`, `phase_terminal`, `llm_interaction_audit`. `execution_telemetry_peaje.rs` consume DTOs `sddia_io`, `llm_interaction_audit::resolve_tracker_ref`, `tracker_pbi_meta`, `telemetry_execution_ledger` |
| Residuales DI | `parse_frontmatter` (`core::parser`); `workspace::load_paths_config` (ya reexport de `sddia_aduana::core::paths`); `eda_bus_topology::publish_dead_letter_via_port` → `eda_port`; `fractal_bus::load_radamanto_config` (solo Cúmulo + FS); `core::resolver::{ProcessDef,load_process_def}`; `jsonschema`; tests `eda_port` |
| Gate env | `LEGACY_SKIP_PENDING_DI` L13–L17 = cinco módulos DI bajo `execute-process/.../engine/`; L28 = `thermodynamic.rs`. Scan recorre `SddIA/engine` |
| Fachada | `invoke_capability` **ausente**. Despacho alto nivel (`invoke_tool*`, `invoke_action`, Cerbero kind, F5, git-manager) vive en `execute-process/.../capsules.rs` |
| `SddIA/nfts` | `fs_list` → `No such file or directory` |
| Git (git-manager) | `?? docs/refactors/aut-339-sddia-aduana-di-migration/` + `?? docs/audits/AUT-339.md` |
| Consumidor QA | `sddia-qa` depende de `execute-process` por path; no declara `sddia-aduana` |

## 1. Principio rector

```text
sddia-aduana     →  núcleo AUT-338 + Cerbero R2 + capability DI (salvo reactor) + execution_guard + peaje + invoke_capability
execute-process  →  orquestador + reactor + F5/tracker/git-manager + batch + reexport 1:1 + instalación de puertos EDA/orquestación
sddia-qa         →  sigue importando execute_process::*; cero dependencia obligatoria a sddia-aduana
sddia-io         →  árbol intacto
```

Grafo de crates permitido:

```text
sddia-qa → execute-process → sddia-aduana
sddia-aduana → sddia-process-guard
sddia-aduana → sddia-io
sddia-aduana → execute-process     ← PROHIBIDO
sddia-aduana → sddia-core          ← PROHIBIDO (L-DEPS)
sddia-aduana → sddia-eda-catalog   ← PROHIBIDO (L-DEPS)
```

## 2. Manifiesto `sddia-aduana` (L-DEPS / L-IO / L-NOBIN)

- Conservar `[lib] name = "sddia_aduana"`. **Sin** `src/main.rs`, **sin** `[[bin]]`.
- Añadir path-deps autorizadas y crates de infraestructura ya usados por los módulos movidos:

| Crate | Uso |
|-------|-----|
| `sddia-process-guard = { path = "../sddia-process-guard" }` | composition/hooks/adapters |
| `sddia-io = { path = "../../sddia-io" }` | DTOs guard/peaje; **sin** diff en `SddIA/sddia-io/` |
| `chrono`, `uuid` | DI, Cerbero, peaje, sink |
| `jsonschema` (`default-features = false`) | envelope + output_validator |
| `serde` / `serde_json` / `serde_yaml` / `regex` / `sha2` / `hex` | ya presentes; `hex`/`sha2` también digest de workspace |

`[dev-dependencies]`: `tempfile` (ya presente).

**Prohibido** en `sddia-aduana/Cargo.toml`: `execute-process`, `sddia-core`, `sddia-eda-catalog`, `sddia-event-manager-host`, `sw-cycle-persist`, `file-tracker-adapter`, `user-preference-core`, `sddia-core-memory`, `sw-memory-projector`, `repo-retention-purger`.

`execute-process/Cargo.toml` conserva sus path-deps actuales (incluida `sddia-aduana`). `sddia-qa/Cargo.toml` **no** cambia.

## 3. Corpus de traslado (L-MOVE-DI / L-GUARD / L-PEAJE)

Mover **físicamente** contenido + tests `#[cfg(test)]` colocalizados, con los ajustes de §4:

| Origen `execute-process/src/engine/` | Destino `sddia-aduana/src/engine/` |
|--------------------------------------|------------------------------------|
| `cerbero_di_rbac.rs` | `cerbero_di_rbac.rs` |
| `cerbero_di_envelope.rs` | `cerbero_di_envelope.rs` |
| `capability_di_resolver.rs` | `capability_di_resolver.rs` |
| `capability_di_gate.rs` | `capability_di_gate.rs` |
| `capability_di_output_validator.rs` | `capability_di_output_validator.rs` |
| `execution_guard/**` | `execution_guard/**` |
| `thermodynamic.rs` | `thermodynamic.rs` |
| `execution_telemetry_peaje.rs` | `execution_telemetry_peaje.rs` |

Alta en destino (no son corpus nombrado; cierran L-RESIDUAL / L-FACADE):

- `core/frontmatter.rs` (D-FM)
- `engine/ports.rs` (D-PORTS)
- `engine/radamanto_cfg.rs` (D-RAD)
- `engine/cancel_flag.rs` (D-CANCEL)
- `engine/invoke_capability.rs` (D-FACADE)

`engine/mod.rs` del crate nuevo declara los módulos movidos + `ports`, `radamanto_cfg`, `cancel_flag`, `invoke_capability`. `lib.rs` reexporta `pub use engine::invoke_capability::{invoke_capability, CapabilityKind, InvokeCapabilityRequest, InvokeCapabilityResult}`.

Tras el movimiento, cada origen en `execute-process` pasa a shim `pub use sddia_aduana::engine::<mod>::*;` (o `pub mod execution_guard { pub use sddia_aduana::engine::execution_guard::*; }` más submódulos si algún call-site exige ruta `execution_guard::hooks`). La ruta pública `execute_process::engine::cerbero_di_rbac` (y análogas) permanece.

**Permanecen implementados en `execute-process`:** `capability_di_reactor.rs`, `radamanto_batch_core.rs`, `telemetry_compliance_core.rs`, `eda_bus_topology.rs`, `eda_port.rs`, `fractal.rs`, `fractal_bus.rs`, `phase_terminal.rs`, `telemetry_receipt.rs`, `llm_interaction_audit.rs`, `tracker_pbi_meta.rs`, `telemetry_execution_ledger.rs`, `process_signals.rs` (salvo delegación D-CANCEL), `capsules.rs` (F5/Cerbero kind/git-manager), `invoke_git_manager*`.

## 4. Mecanismos L-RESIDUAL (cierre Dedalo)

### 4.1 D-FM — `parse_frontmatter`

`core/parser.rs` **no** viaja. Promover el helper privado ya existente en `sddia-aduana/src/engine/capsule_paths.rs` a `core/frontmatter.rs` con el **mismo contrato**:

```text
fn parse_frontmatter(md_path) -> Result<HashMap<String, serde_yaml::Value>, String>
```

1. `read_to_string`.
2. `split("---")`; si `parts.len() < 3` → `Ok(HashMap::new())`.
3. `serde_yaml::from_str(parts[1].trim())` → error YAML como `Err`.
4. Si no es `Mapping` → `Ok(HashMap::new())`; si mapping, solo claves `as_str()`.

`capsule_paths` y los cinco módulos DI usan `crate::core::frontmatter::parse_frontmatter`. Prohibido importar `execute_process::core::parser`.

### 4.2 D-PATHS — `load_paths_config`

Sustituir `super::workspace::load_paths_config` por `crate::core::paths::load_paths_config` (ya en el crate). `execute-process/.../workspace.rs` conserva `pub use crate::core::paths::load_paths_config`.

### 4.3 D-RAD — `load_radamanto_config`

`cerbero_di_rbac::revoked_path` deja de llamar `fractal_bus`. Helper `engine/radamanto_cfg.rs` replica el bloque de defaults + overlay `cfg["radamanto"]` + merge de `SddIA/agents/radamanto.thresholds.json` con la **misma** semántica que `fractal_bus::load_radamanto_config`. `fractal_bus` **no** viaja.

### 4.4 D-PROCDEF — `ProcessDef` / `load_process_def`

`core/resolver.rs` **no** viaja. En Cerbero:

```rust
pub type ProcessDef = std::collections::HashMap<String, serde_yaml::Value>;
```

`resolve_requester_policies` opera sobre ese alias. `authorize_persist_invoke` obtiene la def vía `ports().load_process_def(repo, name)` (D-PORTS), no vía `crate::core::resolver`. El alias de `execute-process` (`HashMap` idéntico) sigue compilando en el reactor porque el shim reexporta la función y el reactor pasa su `ProcessDef` local (mismo layout).

Si el reexport de tipos choca, el shim `cerbero_di_rbac.rs` de `execute-process` puede reexportar símbolos y el reactor sigue usando `crate::core::resolver::ProcessDef` en sus propias firmas; `resolve_requester_policies` acepta `&ProcessDef` compatible.

### 4.5 D-PORTS — EDA y orquestación que no viajan

`sddia-aduana` **no** declara `sddia-core` ni `sddia-eda-catalog` ni importa `eda_port`. Trait en `engine/ports.rs`:

```rust
pub trait AduanaPorts: Send + Sync {
    fn publish_dead_letter(&self, repo: &Path, event: &Value, reason: &str) -> Result<(), String>;
    fn write_fractal_event(&self, repo: &Path, event: &Value, family_dir: &str) -> Result<Value, String>;
    fn publish_ecst(&self, repo: &Path, bucket: &str, event: &Value) -> Result<(), String>;
    fn stamp_published_event(&self, repo: &Path, event: &mut Value) -> Result<(), String>;
    fn load_process_def(&self, repo: &Path, name: &str) -> Result<(String, ProcessDef, Vec<Value>), String>;
    fn attach_telemetry_receipt(&self, payload: &mut Value, state: &Value);
    fn aggregate_failed_phase(&self, phase_reports: &[Value], state: &Value) -> Option<FailedPhaseSnap>;
    fn resolve_tracker_ref_peaje(&self, repo: &Path, inputs: &Value) -> Option<String>;
    fn persist_execution_telemetry_ledger(&self, repo: &Path, execution_id: &str, dto: &ProcessExecutionTelemetryDto) -> Option<String>;
    fn maybe_record_friction_on_failure(&self, repo: &Path, process_name: &str, inputs: &Value, state: &Value, success: bool, exit_code: i32);
    fn maybe_record_process_peaje(&self, repo: &Path, process_name: &str, inputs: &Value, state: &Value, success: bool, exit_code: i32) -> Value;
}
```

`FailedPhaseSnap { phase_name, code, error }` copia los campos que `thermodynamic` lee hoy de `phase_terminal`.

Registro: `install_ports(Arc<dyn AduanaPorts>)` + `ports() -> Arc<dyn AduanaPorts>` (`OnceLock` / mutex). Si no hay instalación:

- DLQ / fractal / `publish_ecst`: fail-soft (mismo `let _ =` actual) o `telemetry_io_failed` en peaje.
- Tests `--lib` de `sddia-aduana` instalan `TestAduanaPorts` (RAM / TempDir).

`execute-process` implementa `OrchestratorAduanaPorts` delegando en `eda_bus_topology::publish_dead_letter_via_port`, `fractal::write_fractal_event`, `eda_port::publish_ecst`, `sddia_eda_catalog::stamp_published_event`, `core::resolver::load_process_def`, `telemetry_receipt::attach_to_ref_payload`, `phase_terminal::aggregate_execution_terminal`, resolución tracker (`llm_interaction_audit::resolve_tracker_ref` or `tracker_pbi_meta::resolve_tracker_ref_for_lifecycle`), `telemetry_execution_ledger::persist_execution_telemetry`, `llm_interaction_audit::{maybe_record_friction_on_failure, maybe_record_process_peaje}`.

`boot_aduana_ports()` en `execute-process` (`Once`) se llama desde: `main.rs` (arranque), `engine::run_process`, `capsules::{invoke_tool_for_process, invoke_action, invoke_capsule_json*}`, `capability_di_reactor` (inicio de cadena), y wrappers de `thermodynamic::run` / `execution_guard::hooks::maybe_start_session` si el shim no es `pub use` puro. Objetivo: ningún camino productivo de DI/guard/peaje corre con puertos sin instalar.

Sustituciones en módulos movidos:

- `publish_dead_letter_via_port` → `ports().publish_dead_letter`
- `fractal::{load_fractal_dirs, write_fractal_event}` → `load_fractal_dirs` se replica como helper Cúmulo local (JSON `eda_fractal`, defaults `telemetry|orchestration|domain|progress`); `write_fractal_event` → puerto
- `telemetry_receipt` / `phase_terminal` / ledger / audit LLM → puerto
- `EdaGuardEventSink::emit_fractured` → `stamp_published_event` + `publish_ecst` vía puerto

### 4.6 D-CANCEL — `process_signals`

`process_signals.rs` **no** viaja (handlers POSIX + `libc`). Extraer el átomo de cancelación a `sddia-aduana/src/engine/cancel_flag.rs`:

- `request_cooperative_cancel()` / `process_interrupted()` / `#[cfg(test)]` reset

`execution_guard/hooks.rs` llama `crate::engine::cancel_flag::request_cooperative_cancel`. `execute-process/.../process_signals.rs` delega `process_interrupted`, `request_cooperative_cancel` y helpers de test al flag del crate. Handlers `SIGINT`/`SIGTERM` permanecen en `process_signals` y escriben el mismo átomo (API `pub` de set/store en `cancel_flag`).

### 4.7 D-LAB — harness `eda_port`

Tests movidos **no** referencian `crate::engine::eda_port` ni `sddia_core`.

| Test origen | Destino |
|-------------|---------|
| DI/Cerbero TempDir + Cúmulo | viajan; DLQ vía `TestAduanaPorts` |
| `ac_r8_dlq_written` | viaja; aserción sobre doble de puertos |
| `thermodynamic` `emit_initialized_pec` / `feature_toll_*` | viajan con TempDir + doble fractal; dejan de usar `eda_port::test_lab` |
| `execution_guard/tests.rs` (fakes) | viajan |
| `aut233_event_1_eda_sink_publishes_process_fractured` | **permanece** en `execute-process` (necesita `EventManagerTestHarness` / `sddia_core`) |
| `aut233_cancel_1_*` | viaja; observa `cancel_flag` |
| resolver/gate `find_repo_root` real | viajan; `crate::core::repo::find_repo_root` ya está en aduana |

`include_str!` de `di.binding.schema.json`: desde `sddia-aduana/src/engine/` la profundidad a `SddIA/library/...` es la misma que desde `execute-process/src/engine/`; conservar la ruta relativa actual.

### 4.8 D-SKIP — bypass de laboratorio

Los `env_skip()` de `SDDIA_LAB_SKIP_CAPABILITY_DI` y las lecturas `SDDIA_LAB_SKIP_PBI_ARCHIVE` / `SDDIA_LAB_SKIP_DELIVERY_CLOSE` **viajan con los ficheros**. El skip no desaparece por DI en este corte. L-GATE se cierra reescribiendo rutas, no retirando filas.

## 5. Fachada `invoke_capability` (L-FACADE)

Módulo `sddia-aduana/src/engine/invoke_capability.rs`.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CapabilityKind { Skill, Tool, Action, Nft }

pub struct InvokeCapabilityRequest<'a> {
    pub repo: &'a Path,
    pub kind: CapabilityKind,
    pub name: &'a str,
    pub payload: &'a Value,
    pub process_name: Option<&'a str>,
    pub process_inputs: &'a Value,
    pub requester_policies: &'a [String],
    pub workspace_path: Option<&'a Path>,
    pub execution_id: Option<&'a str>,
    pub prefer_wasm: bool,
}

pub struct InvokeCapabilityResult {
    pub exit_code: i32,
    pub body: Value,
    pub toll: Value,
}

pub fn invoke_capability(req: &InvokeCapabilityRequest) -> Result<InvokeCapabilityResult, String>;
```

También `invoke_capability_with_runtime(..., runtime: &dyn CapsuleRuntime)` para tests. `CapsuleRuntime` abstrae resolve+spawn; el default productivo usa `capsule_paths` + `invoke_capsule_subprocess`.

### 5.1 Pipeline (orden fijo)

1. **`.env`:** `crate::core::env::load_hierarchical_env(repo)`.
2. **Kind / genoma:** Skill → `SddIA/skills/{name}.md`; Tool → `SddIA/tools/{name}.md`; Action → `SddIA/actions/{name}.md`; Nft → `SddIA/nfts/{name}.md` (directorio ausente en HEAD: la rama tipada existe; genoma ausente no aborta si el ELF resuelve).
3. **Cerbero kind:** Skill/Tool reutilizan cruce `skills/index.md` vs `tools/index.md` y `record_capsule_kind_mismatch`. Action/Nft: mismatch solo si existe índice del kind y el nombre figura en otro índice Skill/Tool.
4. **KA-TOR-01:** `resolve_capsule_native_checked`. `StaleHash` → deny fail-closed. WASM según `prefer_wasm` + `has_wasmtime`, misma resolución que `resolve_capsule` actual.
5. **Cerbero RBAC R2:** si `name == "sw-cycle-persist"` (Tool), `authorize_persist_invoke`. Si `requester_policies` no está vacío y el payload trae bindings DI, `validate_di_rbac`. Deny → error con código Cerbero; DLQ vía puertos.
6. **`execution_guard`:** `maybe_start_session` si hay `workspace_path` + `execution_id`; spawn dentro de `run_with_live_watchdog` cuando hay sesión.
7. **Spawn:** runtime default o doble.
8. **Peaje:** `thermodynamic::run` fail-soft con `state` sintético (`execution_id`, `workspace_path`, `phase_reports` de un paso `invoke_capability`). El `toll` vuelve en el resultado. La fachada **no** recorta la emisión `Process_Execution_Completed` del fichero `thermodynamic.rs` (L-PEAJE).

`invoke_git_manager*` **no** pasa por esta fachada en este PBI (L-GITMGR).

`execute-process::invoke_action` conserva `actions::try_run_native` y, si no hay handler nativo, puede delegar en la fachada `CapabilityKind::Action` o seguir el camino actual de cápsula. `invoke_tool_for_process` conserva F5, gates tracker y mock Linear; Cerbero persist sigue llamando `authorize_persist_invoke` reexportado.

### 5.2 Tests `< 1 ms`

Cuatro tests `--lib` (`skill`, `tool`, `action`, `nft`) sobre `TempDir` + `CapsuleRuntime` doble + `TestAduanaPorts`. Cada uno mide `Instant` y asevera `elapsed < 1 ms`. Prohibido spawn ELF real y prohibido `find_repo_root` del host en esos cuatro tests.

## 6. Reexport `execute-process` (L-REEXPORT / L-QA-COMPAT / L-STAY / L-GITMGR)

Shims canónicos (Tekton puede equivalente en `mod.rs`):

```rust
// engine/cerbero_di_rbac.rs  (y análogos DI / peaje)
pub use sddia_aduana::engine::cerbero_di_rbac::*;

// engine/execution_guard/mod.rs
pub use sddia_aduana::engine::execution_guard::*;
```

`capability_di_reactor.rs` conserva `use super::capability_di_*` / `cerbero_di_*`. `lib.rs` de `execute-process` conserva el bloque público actual. `sddia-qa` sigue importando `execute_process::*`.

Call-sites internos (`executor`, `residual_runner`, `phase_capsules`, `invoke_orchestrator`, …) siguen compilando por shim. Ajuste permitido: solo `use` / `boot_aduana_ports`.

`invoke_git_manager` / `invoke_git_manager_for`: diff de semántica vacío; imports internos pueden apuntar a primitivas ya reexportadas.

## 7. Gate `gate_no_env_bypass` (L-GATE)

Reescribir las 6 entradas; **prohibido añadir** filas; **prohibido** retirarlas mientras el skip viaje:

```text
SddIA/engine/sddia-aduana/src/engine/capability_di_gate.rs
SddIA/engine/sddia-aduana/src/engine/capability_di_output_validator.rs
SddIA/engine/sddia-aduana/src/engine/capability_di_resolver.rs
SddIA/engine/sddia-aduana/src/engine/cerbero_di_envelope.rs
SddIA/engine/sddia-aduana/src/engine/cerbero_di_rbac.rs
SddIA/engine/sddia-aduana/src/engine/thermodynamic.rs
```

Los shims en `execute-process` no deben contener literales `SDDIA_LAB_SKIP_*`. `execution_telemetry_peaje` y `execution_guard` no entran en la lista. Oráculo: `sddia-qa gate-no-env-bypass --json` → `ok: true`, `violation_count: 0`.

`sddia-qa/src/gate_no_env_bypass.rs` es el **único** fichero de `sddia-qa` mutable en este PBI (sincronización LEGACY). Imports de tests QA hacia `execute_process` no cambian.

## 8. Corpus mutable (cerrado)

**Alta / mutación crate:**

- `SddIA/engine/sddia-aduana/**`
- `SddIA/Cargo.lock`

**Orquestador:**

- `SddIA/engine/execute-process/Cargo.toml` solo si hace falta alinear features; path-dep `sddia-aduana` ya existe
- `SddIA/engine/execute-process/src/lib.rs` (`boot_aduana_ports`; bloque público íntegro)
- `SddIA/engine/execute-process/src/main.rs` (boot; CLI intacto)
- shims de los 8 orígenes + `engine/mod.rs` + `process_signals.rs` (delegación D-CANCEL)
- `engine/ports_orchestrator.rs` (o equivalente) con `OrchestratorAduanaPorts`
- call-sites `use` / boot
- test residual `aut233_event_1_*` reubicado bajo `execute-process`

**QA / docs:**

- `SddIA/tools/sddia-qa/src/gate_no_env_bypass.rs` (6 rutas)
- docs bajo `persist_ref`

**Prohibido mutar:** `SddIA/sddia-io/**`, árbol `sddia-process-guard` (salvo que un import deje de compilar; el crate **no** se reescribe), semántica `invoke_git_manager*`, `docs/todos/**`, genoma de cápsulas a mano, `capability_di_reactor` salvo `use`/boot.

## 9. Oráculos mecánicos (Ola 0 obligatoria)

Captura: `docs/refactors/aut-339-sddia-aduana-di-migration/oracle-red.log` **antes** de mutar código productivo (`KZ-PRM-01`). Canal de tests: binario `sddia-qa run-cargo-test` vía `skill:shell-executor`. Git: solo `skill:git-manager`.

| ID | Criterio | Oráculo mecánico | Rojo / baseline Ola 0 |
| :--- | :--- | :--- | :--- |
| AC-1 `K-LIB-GREEN` | tres `--lib` verdes + fachada `< 1 ms` | `sddia-qa run-cargo-test --json -- -p sddia-aduana --lib` + `-p execute-process --lib` + `-p sddia-qa --lib` | `-p sddia-aduana --lib` hoy puede estar verde (crate AUT-338). Rojo de diseño: filtro `invoke_capability` = 0 tests; módulos DI aún en origen |
| AC-2 `K-DEPS-IO` | 0 deps prohibidas; `sddia-io` intacto | lectura `sddia-aduana/Cargo.toml` + `skill:git-manager` diff acotado a `SddIA/sddia-io/` | Manifiesto aún sin `sddia-process-guard` / `sddia-io` |
| AC-3 `K-NO-ENV-BYPASS` | 0 violaciones | `sddia-qa gate-no-env-bypass --json` | Baseline HEAD (lista apunta a execute-process). Tras traslado sin sync → violaciones en rutas nuevas |
| AC-4 `K-KA-TOR-01` | paridad cápsulas | rebuild+sello `execute-process` y `sddia-qa`; `SDDIA_ALLOW_STALE_RUNTIME=0` + `verify-compiled-capsules --json` | crate lib no incrementa `crate_count` |
| AC-5 `K-GITMGR-DA2` | `invoke_git_manager*` operativo; 0 DA-2 | tests `--lib` execute-process que cubren git-manager + JSON de gates sin rutas absolutas de host | Baseline tests actuales |
| AC-6 `K-REEXPORT` | QA + reactor compilan vía reexport | mismos `--lib` AC-1 de `sddia-qa` y `execute-process` | N/A baseline; rojo si falta shim |

Oráculo auxiliar Ola 0: `fs_list SddIA/engine/sddia-aduana/src/engine` = `capsule_digest`, `capsule_paths`, `capsules`, `mod.rs`; `invoke_capability` ausente.

## 10. Viabilidad RBAC (ejecutor Tekton)

`target_executor_rbac.allowed_policies` alineado a `agent:tekton`: `ecosystem-evolution`, `filesystem-ops`, `source-control`, `system-operations`, `chaos-engineering`, `tracker-operations`.

Proceso padre `refactorization` declara `ecosystem-evolution`, `filesystem-ops`, `source-control`.

| Cápsula en blueprint | Context / policies | Cruce |
|----------------------|--------------------|-------|
| `agent:tekton` | policies propias | OK |
| `skill:git-manager` | `source-control` | OK |
| `skill:filesystem-manager` | `filesystem-ops` | OK |
| `skill:shell-executor` | `system-operations` | OK vía Tekton para `sddia-qa` / cargo canónico |
| `agent:argos` | fase Verificación | fuera de forja Dedalo |

El blueprint **no** declara `tool:sddia-qa`. Oráculos = binario `SddIA/target/{debug,release}/sddia-qa` vía `skill:shell-executor`. Git solo `skill:git-manager`.

## 11. Fuera de alcance

- Recrear corpus AUT-338; tajos 3/4 y 4/4.
- Traslado de `capability_di_reactor`, `radamanto_batch_core`, `telemetry_compliance_core`.
- Cambios de contrato `invoke_git_manager*`.
- Diff `SddIA/sddia-io`.
- Obligar a `sddia-qa` a depender de `sddia-aduana`.
- Binario nuevo; `docs/todos/` desde Dedalo/Tekton/Argos.

## 12. Criterios de Done de diseño

- [x] `objectives.md` + `clarify.md` consumidos sin reabrir laudos.
- [x] Mecanismos D-FM / D-PATHS / D-RAD / D-PROCDEF / D-PORTS / D-CANCEL / D-LAB / D-SKIP / D-FACADE cerrados.
- [x] Oráculos AC-1..AC-6 con comando ejecutable.
- [x] `plan.md` con Ola 0 + tareas atomizables.
