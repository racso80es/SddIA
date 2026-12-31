---
feature_name: aut-375
created: "2026-12-31"
process: refactorization
purpose: Especificación de la extracción mecánica de 4 bloques #[cfg(test)] (2941 LOC, 78 tests) de execute-process/src hacia execute-process/tests para recuperar colchón P7 sin tocar el techo 109_000 (AUT-375)
branch_name: refactor/aut-375
persist_ref: docs/refactors/aut-375
tracker_ref: AUT-375
pbi_ref: AUT-375
refinement_execution_id: "6435f3bf-37c5-4be4-8ba3-b82a0c51b8f9"
execution_id: "309f81e9-b890-4005-b8a9-9704cb18807e"
status: especificado
phase: diseno-refactor
agents: dedalo
dedalo_verdict: ok
norm_ref: features-documentation-pattern
project_slug: core
related_refs: ["AUT-354", "AUT-371", "AUT-372", "AUT-373", "KA-TOR-01"]
inputs: ["objectives.md", "clarify.md"]
---

# Especificación — aut-375

Dedalo, fase **Diseño de refactor**. Consume `objectives.md` y `clarify.md` (laudos L-*). Toda la evidencia de esta fase se leyó en vivo vía MCP `sddia-workspace-server` (`fs_read`, `fs_list`, `git_status`) sobre la rama `refactor/aut-375` (`status`: solo `?? docs/audits/AUT-375.md`, `?? docs/refactors/aut-375/`; `src/` y `tests/` limpios).

## 1. Evidencia verificada en esta fase

| # | Hecho | Fuente |
|---|-------|--------|
| V1 | Rangos y totales: F-A `factory.rs` L2497-L3586 (1090 LOC, 24 `#[test]`), F-B L3588-L4032 (445, 13), T `telemetry_reactive.rs` L459-L1174 (716, 13), E `enrich_fracture_pbi_kaizen.rs` L418-L1107 (690, 28). **2941 LOC / 78 tests**. 0 `#[ignore]`, 0 `should_panic` | recuento mecánico sobre `fs_read` |
| V2 | Separadores: L2496, L3587, L458 y L417 son líneas en blanco; las líneas previas (L2495, L457, L416) cierran con `}`. Los tres ficheros terminan en `}\n` en el último bloque | idem |
| V3 | Privados del padre usados por los bloques: F-A ninguno; F-B `resolve_meta_contract_path` (L97) y `update_meta_contract_artifact` (L156); T `resolve_friction_cluster_config` (L366); E ninguno. Ningún `pub(crate)` implicado | idem |
| V4 | Todas las rutas `crate::` usadas son `pub` en módulos `pub`: `core::repo::find_repo_root`, `core::resolver::{resolve_event_contract, resolve_process_path}`, `core::fracture_pbi::{fracture_trace_hash, slugify_process_name, display_filename_fix}`, `core::fracture_signatures::shared_default_catalog`, `forges::common::{parse_frontmatter, resolve_lifecycle_operation, canon_json_sorted, sha256_phases_integrity}`, `engine::ecst_validation::{validate_ecst_instance, EventClassSchema}`, `engine::verify_process_integrity::verify`, `engine::eda_bus_topology::ensure_event_bus_topology`, `engine::eda_port::{install_port, clear_port, with_event_port}` | `core/mod.rs`, `forges/mod.rs`, `engine/mod.rs`, ficheros fuente |
| V5 | API solo-test realmente consumida: F-A `test_lab::ParallelLabGuard::acquire()` (L2503-L2504, L3436, L3513); T `EventManagerTestHarness::new()` y `Drop` (L472-L473; no usa `mock()`, `port()` ni `set_faults()`); E `test_lab::fs_lab_tempdir()` (L831, L1002) y `test_lab::list_ecsts_by_event_type(repo, event_type)` (L823) | idem |
| V6 | Rutas no-`crate::` dependientes de ubicación: `use super::parse_frontmatter;` (F-A L2813, dentro de fn); `super::super::eda_bus_topology::ensure_event_bus_topology` (T L847); `env!("CARGO_MANIFEST_DIR")` (F-A L3383), que resuelve al mismo manifiesto desde `tests/` | idem |
| V7 | Sin huérfanos al borrar: ningún import ni privado del padre queda sin uso en build de lib (`AnomalyStorePort` en T es trait consumido por métodos; su estado no cambia) | recuento mecánico |
| V8 | `tests/common/mod.rs` usa `#![allow(dead_code)]` y replica `PARALLEL_LAB` con `OnceLock<Mutex<()>>`. Precedente para soporte de lab bajo `tests/` | `tests/common/mod.rs` L3, L36-L43 |
| V9 | `Cargo.toml` sin `[[test]]` ni `autotests = false`: Cargo descubre `tests/*.rs` como binarios y no compila `tests/<dir>/mod.rs` como binario propio | `Cargo.toml` |
| V10 | Oráculo P7: `P7_EXECUTE_PROCESS_LINE_BUDGET_OLA0 = 109_000` (L6), `aut354_ac3_p7_line_budget` (L55-L68), `walkdir_rs` salta directorios `tests` (L74) | `src/engine/aut354_oracles.rs` |

## 2. Artefactos objetivo

| Ruta (relativa a `SddIA/engine/execute-process/`) | Acción | Cuenta P7 |
|---|---|---|
| `src/forges/factory.rs` | borrar L2496-L4032; abrir 2 fns | sí (−1537 +2) |
| `src/engine/telemetry_reactive.rs` | borrar L458-L1174; abrir 1 fn | sí (−717 +1) |
| `src/engine/enrich_fracture_pbi_kaizen.rs` | borrar L417-L1107 | sí (−691) |
| `tests/lab_support/mod.rs` | **nuevo** — réplica mínima de lab (S-LAB) | no |
| `tests/forges_factory.rs` | **nuevo** — F-A + F-B | no |
| `tests/telemetry_reactive.rs` | **nuevo** — T | no |
| `tests/enrich_fracture_pbi_kaizen.rs` | **nuevo** — E | no |

Ningún otro fichero cambia. En particular: `src/lib.rs`, `src/engine/mod.rs`, `src/forges/mod.rs`, `src/engine/eda_port.rs`, `src/engine/handlers/`, `src/engine/aut354_oracles.rs`, `tests/common/mod.rs`, `Cargo.toml`, `SddIA/sddia-core/`, `SddIA/sddia-io/`.

## 3. Decisiones de diseño

### S-CUT — Corte en `src/`

- Se borran los 4 bloques **más** la línea en blanco que los separa del código productivo (L2496, L3587, L458, L417), para que cada fichero termine en `}\n` tras la última fn productiva.
- Nada más en `src/` cambia salvo S-VIS. Código productivo byte-idéntico (L-MECH).

### S-VIS — Aperturas (exactamente 3)

Forma canónica, una línea nueva por fn, firma y cuerpo idénticos:

```rust
#[doc(hidden)]
pub fn resolve_meta_contract_path(
```

| Fichero | fn | Línea base |
|---|---|---|
| `src/forges/factory.rs` | `resolve_meta_contract_path` | L97 |
| `src/forges/factory.rs` | `update_meta_contract_artifact` | L156 |
| `src/engine/telemetry_reactive.rs` | `resolve_friction_cluster_config` | L366 |

Tipos expuestos: `Path`, `PathBuf`, `Value`, `Option<&str>`, `Result<Value, String>` y `sddia_telemetry_rollup::types::friction_cluster::FrictionClusterConfig` (público, dep normal). No dispara `private_interfaces`. 0 aperturas en `enrich_fracture_pbi_kaizen.rs`.

### S-LAB — Soporte de laboratorio: `tests/lab_support/mod.rs`

Se elige **módulo dedicado** y no `tests/common/mod.rs`:

- `tests/common/mod.rs` arrastra `sddia_event_manager_host`, `sddia_eda_catalog`, `uuid` y lógica de matriz I/O ajena a estos tests; incluirlo en 3 binarios nuevos amplía superficie sin necesidad.
- Deja `tests/common/mod.rs` intacto (L-OOS).
- Cargo no lo trata como binario (V9).

Contenido: réplica **mínima** de lo consumido (V5), solo con APIs `pub` del crate y `tempfile` (dev-dep). Semántica idéntica a `eda_port.rs` L321-L377 y L523-L689:

```rust
//! Laboratorio EDA para tests de integración: réplica de los helpers `#[cfg(test)]` de `eda_port`.

#![allow(dead_code)]

use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

use execute_process::engine::eda_port;
use sddia_core::ports::event_manager::{InMemoryEventManagerMock, ListEventsRequest};
use serde_json::Value;

static PARALLEL_LAB: OnceLock<Mutex<()>> = OnceLock::new();

fn parallel_lab_mutex() -> MutexGuard<'static, ()> {
    PARALLEL_LAB
        .get_or_init(|| Mutex::new(()))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

pub struct ParallelLabGuard {
    _lock: MutexGuard<'static, ()>,
}

impl ParallelLabGuard {
    pub fn acquire() -> Self {
        let lock = parallel_lab_mutex();
        eda_port::clear_port();
        Self { _lock: lock }
    }
}

impl Drop for ParallelLabGuard {
    fn drop(&mut self) {
        eda_port::clear_port();
    }
}

pub struct EventManagerTestHarness {
    _mock: Arc<InMemoryEventManagerMock>,
    _lab: ParallelLabGuard,
}

impl EventManagerTestHarness {
    pub fn new() -> Self {
        let _lab = ParallelLabGuard::acquire();
        let mock = Arc::new(InMemoryEventManagerMock::new());
        eda_port::install_port(mock.clone());
        Self { _mock: mock, _lab }
    }
}

impl Drop for EventManagerTestHarness {
    fn drop(&mut self) {
        eda_port::clear_port();
    }
}

pub struct FilesystemEdaGuard {
    _scope: ParallelLabGuard,
}

pub fn filesystem_eda() -> FilesystemEdaGuard {
    let scope = ParallelLabGuard::acquire();
    eda_port::install_port(Arc::new(InMemoryEventManagerMock::new()));
    FilesystemEdaGuard { _scope: scope }
}

pub fn fs_lab_tempdir() -> (FilesystemEdaGuard, tempfile::TempDir) {
    (filesystem_eda(), tempfile::tempdir().expect("tempdir"))
}

pub fn list_ecsts_by_event_type(repo: &Path, event_type: &str) -> Vec<Value> {
    eda_port::with_event_port(repo, "lab_list_events_by_type", |port| {
        port.list_events(ListEventsRequest {
            family: None,
            event_type: Some(event_type.to_string()),
            state: None,
            limit: Some(10_000),
            cursor: None,
        })
        .map(|r| r.events.into_iter().map(|e| e.ecst).collect())
        .map_err(|e| e.to_string())
    })
    .unwrap_or_default()
}
```

Notas vinculantes:

- `#![allow(dead_code)]` es necesario: cada binario usa un subconjunto distinto del módulo y, bajo `-Dwarnings`, el resto daría `dead_code`. Mismo patrón que `tests/common/mod.rs` (V8). El `allow` vive solo en `tests/lab_support/`; **prohibido** añadir `allow` en `src/` o en los 3 ficheros de test.
- Orden de `Drop` del harness: primero `clear_port()` del harness y después el del `ParallelLabGuard` (campo), con el mutex aún tomado. Es el mismo orden que el original.
- Serialización: el mutex es por binario de integración. Antes los tests compartían mutex con todo el binario unitario de la lib; ahora Cargo ejecuta los binarios de forma secuencial, así que la concurrencia efectiva solo baja.
- Si Tekton encuentra que la API real difiere (p. ej. `ListEventsRequest` con campos nuevos), copia la forma vigente de `eda_port.rs` sin tocar `eda_port.rs`.

### S-SHAPE — Forma de cada fichero de test

Se preservan los módulos envoltorio originales (`mod tests`, `mod aut131_forge_rollback_tests`) dentro de cada binario. Así:

- `use super::*;` se conserva literal y resuelve contra los imports de la raíz del binario.
- Los ids de `cargo test -- --list` mantienen el sufijo original: `forges::factory::tests::X` pasa a `tests::X` en el binario `forges_factory`, y así con todos.
- El diff de los cuerpos se reduce a las reescrituras de S-PATH.

Plantilla (raíz de cada binario):

```rust
//! Tests de integración extraídos de `src/<origen>` (AUT-375).

mod lab_support;

<imports raíz S-ROOT>

<bloque(s) copiado(s) desde `#[cfg(test)]` hasta `}` final, con S-PATH aplicado>
```

El atributo `#[cfg(test)]` de cada bloque se conserva tal cual (es un no-op en binarios de test). Así el traslado se puede verificar con un diff byte a byte.

### S-ROOT — Imports de raíz por binario

Regla: en la raíz se importa exactamente lo que el bloque obtenía vía `use super::*` (nombres del padre usados en el cuerpo), **menos** lo que el propio bloque ya importa explícitamente a nivel de módulo (si no, `unused_imports` bajo `-Dwarnings`). Lista derivada mecánicamente (V3, V4):

**`tests/forges_factory.rs`** (raíz compartida por F-A y F-B):

```rust
use execute_process::core::resolver::{resolve_event_contract, resolve_process_path};
use execute_process::forges::common::{parse_frontmatter, resolve_lifecycle_operation};
use execute_process::forges::factory::{
    materialize_by_inputs, resolve_meta_contract_path, run_action_forge, run_agent_forge,
    run_event_forge, run_norm_forge, run_process_forge, run_skill_forge, run_suite_forge,
    run_tool_forge, update_meta_contract_artifact,
};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
```

`std::fs` va en la raíz porque F-B lo usa vía glob; F-A conserva su `use std::fs;` propio. `parse_frontmatter` va en la raíz porque F-A L2813 (`use super::parse_frontmatter;`) lo resuelve desde `super` = raíz del binario.

**`tests/telemetry_reactive.rs`**:

```rust
use execute_process::engine::telemetry_reactive::{
    emit_session_closed_event, evaluate_telemetry_friction_cluster,
    materialize_telemetry_item_card, materialize_telemetry_session_rollup,
    observe_kaizen_friction_cluster, resolve_friction_cluster_config,
};
use sddia_io::FrictionCodeDto;
use sddia_telemetry_rollup::adapters::friction_dedupe_fs::FsFrictionClusterDedupe;
use serde_json::{json, Value};
use std::fs;
use std::path::Path;
use uuid::Uuid;
```

`PathBuf` no va en la raíz: el bloque ya lo importa (L463).

**`tests/enrich_fracture_pbi_kaizen.rs`**:

```rust
use execute_process::core::fracture_signatures::shared_default_catalog;
use execute_process::engine::enrich_fracture_pbi_kaizen::{
    analyze_fracture_kaizen, analyze_fracture_kaizen_with_options, run,
    upsert_fracture_kaizen_section,
};
use serde_json::{json, Value};
use std::path::Path;
```

`std::fs` no va en la raíz: el bloque ya lo importa (L421).

El árbitro final es `rustc` con `-Dwarnings`. Si un nombre de estas listas resulta no usado (falso positivo del recuento textual, p. ej. en un literal), se **quita de la raíz**. Si falta uno, se **añade a la raíz**. Nunca se toca el cuerpo del test para cuadrar imports ni se añade `#[allow(unused_imports)]`.

### S-PATH — Reescrituras permitidas en los cuerpos (cerradas)

Se aplican en este orden. Ninguna otra edición de cuerpo está permitida.

| # | Patrón original | Sustituto | Ocurrencias |
|---|---|---|---|
| P1 | `crate::engine::eda_port::test_lab::` | `crate::lab_support::` | F-A L2503, L2504, L3436, L3513; E L823, L831, L1002 |
| P2 | `crate::engine::eda_port::EventManagerTestHarness` | `crate::lab_support::EventManagerTestHarness` | T L472, L473 |
| P3 | `super::super::eda_bus_topology::` | `execute_process::engine::eda_bus_topology::` | T L847 |
| P4 | `crate::` (resto) | `execute_process::` | F-A L2500, L2814 y usos inline; F-B; T L462; E (`core::fracture_pbi::*`, `engine::ecst_validation::*`) |

Se mantiene sin cambios: `use super::*;`, `use super::parse_frontmatter;` (F-A L2813), `env!("CARGO_MANIFEST_DIR")` (F-A L3383), `#[cfg(unix)]` / `#[cfg(not(unix))]` (F-A L3156-L3163), `static LINEAR_TOUCHED` (T L470), constantes y fixtures.

Comprobación de cierre de S-PATH: tras aplicar P1-P4, `crate::` solo aparece seguido de `lab_support::`, y `super::super` no aparece, en los 3 binarios.

## 4. Meta P7 (L-META)

| Concepto | LOC |
|---|---|
| Base (PBI, `4bfd284d`) | 108,967 |
| `factory.rs` L2496-L4032 | −1,537 |
| `telemetry_reactive.rs` L458-L1174 | −717 |
| `enrich_fracture_pbi_kaizen.rs` L417-L1107 | −691 |
| 3 × `#[doc(hidden)]` | +3 |
| **Proyección** | **106,025** |

Umbral de cierre `<= 106,100`, margen de 75. Si el conteo real del oráculo difiere de la base del PBI, rige el valor absoluto `<= 106,100`, no la proyección. Techo `109_000` y `walkdir_rs` intactos (L-P7-CONST).

## 5. Oráculos de cierre (L-ORACLE, L-QA, L-KA-TOR)

| ID | Oráculo | Criterio |
|---|---|---|
| O1 | `RUSTFLAGS="-Dwarnings" cargo test --manifest-path SddIA/Cargo.toml -p execute-process` | verde (lib + todos los binarios de `tests/`), incluido `engine::aut354_oracles::aut354_ac3_p7_line_budget` |
| O2 | Conteo `walkdir_rs` post-corte: script `python3` en `/tmp/` que replica `walkdir_rs` (todos los `.rs` y `Cargo.toml` bajo `SddIA/engine/execute-process/`, saltando directorios llamados `tests`) y suma `len(text.splitlines())`. Antes y después del corte | post `<= 106,100`; delta == −2,942 ± 0 respecto al pre medido |
| O3 | Inventario de tests: `cargo test -p execute-process -- --list` pre y post, normalizado al nombre de fn | (a) los 78 nombres pre con prefijo `forges::factory::tests::`, `forges::factory::aut131_forge_rollback_tests::`, `engine::telemetry_reactive::tests::`, `engine::enrich_fracture_pbi_kaizen::tests::` desaparecen del binario lib; (b) aparecen como `tests::X` / `aut131_forge_rollback_tests::X` en los binarios `forges_factory` (37), `telemetry_reactive` (13) y `enrich_fracture_pbi_kaizen` (28); (c) el resto del inventario no cambia |
| O4 | Diff de `src/` vía `skill:git-manager` | solo los 3 ficheros de §2; solo líneas borradas en los rangos S-CUT, más 3 `+#[doc(hidden)]` y 3 pares `-fn` / `+pub fn` en las líneas de S-VIS |
| O5 | Diff de cuerpos: script `python3` en `/tmp/` que compara cada bloque original (de `git show <base>:…`, vía git-manager) con su copia en `tests/` tras revertir P1-P4 | idéntico byte a byte |
| O6 | `grep` de prohibidos en los ficheros nuevos y en los docs de `persist_ref` | 0 `#[ignore]`, 0 `allow(` fuera de `tests/lab_support/mod.rs` L3, 0 rutas absolutas de host, 0 `.SddIA/` |
| O7 | `verify-compiled-capsules --json` (KA-TOR-01) | `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0` |
| O8 | Zonas congeladas (L-NOCHANGE) | 0 cambios en `src/lib.rs`, `src/engine/mod.rs`, `src/forges/mod.rs`, `src/engine/eda_port.rs`, `src/engine/handlers/`, `src/engine/aut354_oracles.rs`, `tests/common/`, `Cargo.toml`, `SddIA/sddia-core/`, `SddIA/sddia-io/` |

Todos los scripts temporales viven en `/tmp/`, se validan con `python3` y se purgan al terminar (L-HYGIENE).

## 6. Riesgos y mitigación

| Riesgo | Mitigación |
|---|---|
| `unused_imports` o `dead_code` bajo `-Dwarnings` en binarios nuevos | S-ROOT con la regla de exclusión; `#![allow(dead_code)]` solo en `lab_support`; `rustc` arbitra la raíz, nunca el cuerpo |
| Un test dependía de estado compartido con otros unitarios de la lib (mutex `PARALLEL_LAB` común) | Los binarios se ejecutan secuencialmente: la concurrencia efectiva baja. Si aparece flakiness, se escala; no se toca `src/` |
| `use super::*` en raíz de binario sin los nombres necesarios | S-ROOT y fallo de compilación determinista (no silencioso) |
| Nombre `run` de E colisiona con algo en raíz | No hay otro `run` en la raíz del binario E; si `rustc` lo reporta, se usa `enrich_fracture_pbi_kaizen::run` importando el módulo, sin tocar cuerpos (excepción documentada en `validacion.md`) |
| Deriva de la base (`main` avanzó desde `4bfd284d`) | O2 y O3 se miden sobre el HEAD real de `refactor/aut-375`; los rangos se re-verifican antes de cortar (plan T0) |

## 7. Fuera de alcance

`AUT-371`, `AUT-372`, `AUT-373`; otros bloques `#[cfg(test)]` de `execute-process` (p. ej. `eda_port.rs` `test_harness`/`scoped_tests`/`test_lab`, `aut354_oracles.rs`); refactor de `tests/common/mod.rs`; cambios en `walkdir_rs` o en el techo P7; nuevas deps o dev-deps; binarios o crates nuevos (L-NOBIN).

## 8. Veredicto

**ok**: diseño cerrado y trazable a los laudos de `clarify.md`. 3 aperturas, 4 ficheros nuevos bajo `tests/` y proyección de 106,025 / 109,000 LOC. Plan de ejecución en `plan.md`.
