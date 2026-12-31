---
feature_name: aut-375
created: "2026-12-31"
process: refactorization
purpose: Estabilización de alcance — extracción mecánica de 4 bloques #[cfg(test)] inline (2941 LOC, 78 tests) de execute-process/src hacia execute-process/tests para recuperar colchón P7 sin tocar el techo 109_000 (AUT-375)
branch_name: refactor/aut-375
persist_ref: docs/refactors/aut-375
tracker_ref: AUT-375
pbi_ref: AUT-375
refinement_execution_id: "6435f3bf-37c5-4be4-8ba3-b82a0c51b8f9"
status: clarificado
mayeuta_verdict: ok
phase: mayeuta-stabilization
agents: mayeuta
norm_ref: features-documentation-pattern
related_refs: ["AUT-354", "AUT-371", "AUT-372", "AUT-373", "KA-TOR-01"]
project_slug: core
open_decisions: 0
execution_id: "309f81e9-b890-4005-b8a9-9704cb18807e"
---
# Clarificación — aut-375

Transcript Mayeuta (2026-12-31). Fase **Estabilización de alcance** del proceso `refactorization`.

Semilla de orquestación: extracción mecánica pura (sin cambios de comportamiento) de 4 bloques `#[cfg(test)]` inline (2941 LOC, 78 tests) desde `SddIA/engine/execute-process/src/` hacia `SddIA/engine/execute-process/tests/` (excluido por `walkdir_rs` L74), para bajar `execute-process` de 108967/109000 LOC a ~106026/109000 LOC (<= 106100, reducción >= 1500), manteniendo intacto `P7_EXECUTE_PROCESS_LINE_BUDGET_OLA0 = 109_000`.

No hubo diálogo interactivo con el Vértice en esta fase. La estabilización consume la semilla, el PBI refinado y evidencia de código leída en vivo vía MCP. El refine-item previo cerró `open_questions: []`.

## D0 — Evidencia viva (baseline de estabilización)

| Hecho | Evidencia |
|-------|-----------|
| Tracker | **AUT-375**; `tracker-outbound` registra refine-item (18:49Z) y refactorization (18:52Z) del 2026-12-31 |
| PBI refinado | refine-item `6435f3bf-37c5-4be4-8ba3-b82a0c51b8f9`: `refinement: refined`, `refined_by: mayeuta`, `verdict: refined`, `open_questions: []`, `type: kaizen` |
| Semilla persistida | `objectives.md` inicial llegó truncada (misión cortada en «P7_EXECUTE_PROCESS_LINE_BUDGET_OLA0 =»). Se reescribe en esta fase |
| Git (git-manager nativo) | `workspace-init` recreó `refactor/aut-375` desde `main` actualizado (rama previa eliminada «era 4bfd284d»). `status` = `?? docs/refactors/aut-375/`. El SHA de HEAD no se re-leyó en esta fase: el MCP solo expone `status`. Se toma `4bfd284d` del PBI como baseline |
| Oráculo P7 | `src/engine/aut354_oracles.rs`: `P7_EXECUTE_PROCESS_LINE_BUDGET_OLA0 = 109_000` (L6); `aut354_ac3_p7_line_budget` (L55-L68) suma `lines().count()` de `walkdir_rs` (L70-L92): todos los `.rs` y `Cargo.toml` del crate, saltando directorios llamados `tests` (L74) |
| LOC base | `108,967 / 109,000` según PBI. No se recontaron los 181 ficheros en esta fase; lo verifica el oráculo en ejecución |
| Bloque F-A | `src/forges/factory.rs` L2497-L3586 (`#[cfg(test)] mod tests`): **1090 LOC, 24 tests** |
| Bloque F-B | `src/forges/factory.rs` L3588-L4032 (`#[cfg(test)] mod aut131_forge_rollback_tests`, regresiones AUT-131): **445 LOC, 13 tests**. Termina en EOF (fichero = 4032 líneas) |
| Bloque T | `src/engine/telemetry_reactive.rs` L459-L1174 (`#[cfg(test)] mod tests`): **716 LOC, 13 tests**. Termina en EOF |
| Bloque E | `src/engine/enrich_fracture_pbi_kaizen.rs` L418-L1107 (`#[cfg(test)] mod tests`): **690 LOC, 28 tests**. Termina en EOF |
| Totales | 1090 + 445 + 716 + 690 = **2941 LOC**; 24 + 13 + 13 + 28 = **78 tests**. Coincide con semilla y PBI |
| Privados usados por tests | F-A: ninguno. F-B: `resolve_meta_contract_path` (L97) y `update_meta_contract_artifact` (L156), ambos `fn` privados. T: `resolve_friction_cluster_config` (L366, privado). E: ninguno |
| Tipo de retorno | `resolve_friction_cluster_config` devuelve `FrictionClusterConfig`, re-export público de `sddia_telemetry_rollup` (dep normal). Abrir la fn no dispara `private_interfaces` |
| Rutas `crate::` usadas | `core::repo::find_repo_root`, `forges::common::{parse_frontmatter, canon_json_sorted, sha256_phases_integrity}`, `engine::verify_process_integrity::verify`, `core::fracture_pbi::{fracture_trace_hash, slugify_process_name, display_filename_fix}`, `engine::ecst_validation::{validate_ecst_instance, EventClassSchema}`, `engine::eda_bus_topology::ensure_event_bus_topology` (vía `super::super`). Todas `pub` en módulos `pub` |
| **Helpers solo-test** | F-A usa `eda_port::test_lab::ParallelLabGuard`; T usa `eda_port::EventManagerTestHarness`; E usa `eda_port::test_lab::{fs_lab_tempdir, list_ecsts_by_event_type}`. En `src/engine/eda_port.rs` los tres están bajo `#[cfg(test)]` (L321 `test_harness`, L481-L482 re-export, L523-L524 `test_lab`) y `test_lab` usa `tempfile` (solo `[dev-dependencies]`). **No son visibles desde `tests/`** |
| Dependencias de esos helpers | Solo APIs `pub`: `eda_port::{install_port, clear_port, with_event_port}` y `sddia_core::ports::event_manager::{InMemoryEventManagerMock, FaultInjection, ListEventsRequest}`. `tempfile` está disponible para `tests/` como dev-dep |
| Precedente | `tests/common/mod.rs` (313 LOC) ya replica su propio `PARALLEL_LAB` (`OnceLock<Mutex<()>>`) y usa `execute_process::engine::eda_port` desde el exterior |
| `tests/` actual | `aut370_epoch_producers.rs`, `dlt_telemetry.rs`, `eda_store_io_matrix_fractal.rs`, `eda_store_io_matrix_pending.rs`, `event_store_writers.rs`, `instance_creator.rs`, `memory_evolution_ingest.rs`, `phase_invocation_stdio.rs`, `repo_artifact_fs.rs`, `common/`, `fixtures/`. Sin colisión con `forges_factory.rs`, `telemetry_reactive.rs`, `enrich_fracture_pbi_kaizen.rs` |
| `lib.rs` | Ya expone `pub mod core; engine; envelope; forges`. `engine/mod.rs` expone `pub mod telemetry_reactive` (L77) y `pub mod enrich_fracture_pbi_kaizen` (L67). `forges/mod.rs` expone `pub mod factory; common` |
| `Cargo.toml` | Deps y dev-deps (`tempfile`, `sddia-daemon-runtime`) suficientes. `sddia-core`, `sddia-io`, `sddia-telemetry-rollup`, `serde_json`, `sha2`, `uuid` ya son deps normales |

## D1 — Matriz semilla × laudo

| Afirmación (semilla / PBI) | Laudo |
|---------------------------|-------|
| «4 bloques» (semilla) vs «3 ficheros» (PBI) | **L-SCOPE** |
| 2941 LOC / 78 tests | **L-SCOPE** / **L-PRESERVE** |
| Meta `<= 106100` (semilla) vs `<= 107500` (PBI) | **L-META** |
| `P7_EXECUTE_PROCESS_LINE_BUDGET_OLA0 = 109_000` intacto | **L-P7-CONST** |
| Destino `tests/` excluido por `walkdir_rs` L74 | **L-DEST** |
| Visibilidad mínima (3 fns `#[doc(hidden)] pub`) | **L-VIS** |
| 0 aperturas en `enrich_fracture_pbi_kaizen.rs` | **L-VIS** |
| Extracción mecánica sin cambio de comportamiento | **L-MECH** / **L-LAB** / **L-IMPORTS** |
| Checklist P7 Cero Engorde | **L-NOCHANGE** |
| Higiene (DA-2, `.SddIA/`, gh, `.env`, stash, `/tmp`) | **L-HYGIENE** |
| Verificación | **L-QA** / **L-ORACLE** |

## D2 — Laudos de estabilización (cerrados)

| ID | Decisión |
|----|----------|
| **L-BASE** | Rama `refactor/aut-375` recreada desde `main` actualizado; baseline del PBI `4bfd284d`, `108,967 / 109,000` LOC. Los 4 rangos y los totales por fichero se verificaron en vivo y coinciden con el PBI. |
| **L-SCOPE** | El alcance son exactamente 4 bloques en 3 ficheros: F-A (`factory.rs` L2497-L3586), F-B (`factory.rs` L3588-L4032), T (`telemetry_reactive.rs` L459-L1174), E (`enrich_fracture_pbi_kaizen.rs` L418-L1107). Los «4 bloques» de la semilla y los «3 ficheros» del PBI son la misma cosa. Ningún otro bloque `#[cfg(test)]` de `execute-process` entra en este PBI. |
| **L-DEST** | Destinos: F-A + F-B → `tests/forges_factory.rs`; T → `tests/telemetry_reactive.rs`; E → `tests/enrich_fracture_pbi_kaizen.rs`. Cualquier soporte compartido vive también bajo `tests/`. |
| **L-META** | Rige la meta más estricta, la de la semilla: `execute-process <= 106,100 / 109,000` LOC tras el corte (reducción >= 2,867). Satisface por construcción las metas del PBI (`>= 1,500` y `<= 107,500`). Proyección: 108,967 − 2,941 + 3 líneas `#[doc(hidden)]` ≈ 106,029. Si el resultado real supera 106,100, el corte no cierra. |
| **L-P7-CONST** | `P7_EXECUTE_PROCESS_LINE_BUDGET_OLA0` sigue en `109_000`. `walkdir_rs` y `aut354_ac3_p7_line_budget` no cambian. |
| **L-VIS** | Únicas aperturas permitidas: `resolve_meta_contract_path` y `update_meta_contract_artifact` en `src/forges/factory.rs`, y `resolve_friction_cluster_config` en `src/engine/telemetry_reactive.rs`, como `#[doc(hidden)] pub fn`. Cuerpo y firma idénticos. 0 aperturas en `enrich_fracture_pbi_kaizen.rs` ni en ningún otro fichero de `src/`. |
| **L-MECH** | Los cuerpos de los 78 tests se trasladan sin cambio de lógica, aserciones ni fixtures. Solo se permiten reescrituras de rutas (**L-IMPORTS**) y la sustitución de helpers solo-test (**L-LAB**). El código productivo de `src/` queda byte-idéntico salvo el borrado de los 4 bloques y las 3 aperturas de **L-VIS**. |
| **L-IMPORTS** | `use super::*` se sustituye por imports explícitos desde `execute_process::…` y desde los crates externos que el módulo padre importaba (p. ej. `sddia_telemetry_rollup`, `sddia_io`, `serde_json`). `crate::` pasa a `execute_process::`. `super::super::eda_bus_topology::…` pasa a `execute_process::engine::eda_bus_topology::…`. |
| **L-LAB** | `ParallelLabGuard`, `EventManagerTestHarness`, `fs_lab_tempdir` y `list_ecsts_by_event_type` son `#[cfg(test)]` del lib y no llegan a `tests/`. Se resuelven con réplica bajo `tests/` (en `tests/common/` o módulo de soporte equivalente), construida solo con APIs `pub` (`eda_port::{install_port, clear_port, with_event_port}`, `InMemoryEventManagerMock`) y `tempfile` dev-dep, siguiendo el precedente `PARALLEL_LAB` de `tests/common/mod.rs`. Semántica exigida: serialización por mutex del binario de test, `clear_port` al adquirir y al soltar, mock instalado mientras viva el guard. **Prohibido**: quitar `#[cfg(test)]` de `eda_port.rs`, mover `tempfile` a `[dependencies]` o tocar `eda_port.rs`. Dedalo concreta la ubicación en `spec.md`. |
| **L-PRESERVE** | 78 tests trasladados con el mismo nombre de función; 0 eliminados, 0 `#[ignore]` nuevos, 0 tests nuevos de producto. Los tests de `eda_port.rs` y demás `#[cfg(test)]` no afectados siguen en su sitio. |
| **L-NOCHANGE** | 0 cambios en `SddIA/sddia-core/`; 0 B en `SddIA/sddia-io/`; 0 cambios en `src/lib.rs`, `src/engine/mod.rs` y `src/forges/mod.rs`; 0 dependencias nuevas en `execute-process/Cargo.toml` (ni deps ni dev-deps); 0 lógica nueva en `src/engine/handlers/`. |
| **L-OOS** | Fuera de alcance: `AUT-371`, `AUT-372`, `AUT-373` (este corte solo les devuelve margen); otros bloques `#[cfg(test)]` de `execute-process`; cambios en `walkdir_rs`; cualquier refactor de `tests/common/mod.rs` más allá de añadir soporte para **L-LAB**. |
| **L-HYGIENE** | Cero rutas absolutas de host (DA-2) en código y docs; cero fugas `.SddIA/` en artefactos versionados; cero `gh`; cero `source .dev/.env`; cero `git stash`. Temporales solo en `/tmp/`, validados con `python3` y purgados. |
| **L-QA** | Oráculo de regresión: `RUSTFLAGS="-Dwarnings" cargo test --manifest-path SddIA/Cargo.toml -p execute-process` (lib + tests de integración) en verde. Debe incluir explícitamente `aut354_ac3_p7_line_budget` en verde. `-Dwarnings` obliga a que los nuevos ficheros de `tests/` no dejen `dead_code` ni imports sin uso. |
| **L-ORACLE** | El cierre exige evidencia mecánica, no lectura manual: (a) conteo `walkdir_rs` post-corte `<= 106,100`; (b) recuento de los 78 nombres de test antes/después (`cargo test -p execute-process -- --list`), con los mismos nombres presentes en los tres binarios nuevos de `tests/` y ausentes de `src/`; (c) diff de `src/` limitado a los borrados de **L-SCOPE** más las 3 aperturas de **L-VIS**. Dedalo declara la forma concreta en `spec.md`. |
| **L-KA-TOR** | `verify-compiled-capsules --json` (KA-TOR-01) mantiene su invariante (`binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`). Blast: `execute-process` y consumidores por path (`sddia-qa`). |
| **L-NOBIN** | Sin binarios ni crates nuevos. |
| **L-GIT** | Git solo vía `skill:git-manager` / evidencia nativa. |
| **L-TRACKER** | Provider Linear **AUT-375**: sin ficheros nuevos bajo `docs/todos/`. KM/TODOs solo vía `agent:cumulo` o `Kaizen_Alert_Required`. |
| **L-DOC-NORM** | Artefactos de fase con frontmatter `features-documentation-pattern`; un `.md` por acción. |

## D3 — Tajos canónicos (qué, no cómo)

| Tajo | Contenido estabilizado |
|------|------------------------|
| **T1** | Soporte de laboratorio bajo `tests/` (**L-LAB**), sin tocar `src/`. |
| **T2** | F-A + F-B → `tests/forges_factory.rs` con las 2 aperturas de `factory.rs` (**L-VIS** / **L-IMPORTS** / **L-MECH**). |
| **T3** | T → `tests/telemetry_reactive.rs` con la apertura de `resolve_friction_cluster_config`. |
| **T4** | E → `tests/enrich_fracture_pbi_kaizen.rs` sin aperturas. |
| **T-close** | **L-QA** + **L-ORACLE** + **L-KA-TOR** + **L-NOCHANGE** + `validacion.md` APTO. |

## D4 — Preguntas abiertas → cerradas

| # | Pregunta | Resolución |
|---|----------|------------|
| 1 | ¿4 bloques o 3 ficheros? | 4 bloques en 3 ficheros; `factory.rs` aporta 2 (**L-SCOPE**). |
| 2 | ¿Qué meta de LOC rige: `<= 106,100` o `<= 107,500`? | La de la semilla, más estricta; incluye la del PBI (**L-META**). |
| 3 | ¿Siguen vigentes los rangos del PBI? | Sí, verificados línea a línea; los tres ficheros terminan en el último bloque (**L-BASE**). |
| 4 | ¿Basta con las 3 aperturas de visibilidad? | Sí para privados: F-A y E no usan privados; F-B usa 2; T usa 1. `FrictionClusterConfig` es tipo público externo (**L-VIS**). |
| 5 | ¿Pueden los tests movidos usar `test_lab` / `EventManagerTestHarness`? | No, son `#[cfg(test)]` del lib. Réplica en `tests/` con APIs `pub` (**L-LAB**). |
| 6 | ¿Se puede des-gatear `test_lab` en `eda_port.rs`? | No: exigiría `tempfile` como dep normal y tocar `src/` fuera de **L-VIS** (**L-LAB** / **L-NOCHANGE**). |
| 7 | ¿El soporte replicado consume presupuesto P7? | No, vive bajo `tests/`, excluido en `walkdir_rs` L74 (**L-DEST**). |
| 8 | ¿Se preserva la serialización entre tests? | Sí, mutex propio del binario de integración con la misma semántica de guard (**L-LAB**). |
| 9 | ¿Hay que tocar `lib.rs` o los `mod.rs`? | No; los módulos implicados ya son `pub` (**L-NOCHANGE**). |
| 10 | ¿Cambian nombres de test? | No (**L-PRESERVE**). |
| 11 | ¿Riesgo con `-Dwarnings` al incluir `tests/common`? | Sí, helpers sin uso darían `dead_code`. Dedalo lo resuelve en `spec.md` sin silenciar warnings de `src/` (**L-QA**). |

## D5 — Bloqueadores

- Ninguno documental.
- Riesgo de forja (requisito cerrado): helpers de laboratorio `#[cfg(test)]` no visibles desde `tests/` (**L-LAB**). Es la única desviación respecto a «extracción mecánica pura»: añade soporte de test bajo `tests/`, sin efecto en `src/` ni en P7.
- Riesgo de forja: warnings bajo `-Dwarnings` en los nuevos binarios de test (**L-QA**).
- Recuento LOC y SHA de HEAD no re-medidos en esta fase; los cierra el oráculo de **L-ORACLE**.

## D6 — Veredicto

**ok** — Alcance estabilizado. Se extraen 4 bloques `#[cfg(test)]` (2941 LOC, 78 tests) de `factory.rs`, `telemetry_reactive.rs` y `enrich_fracture_pbi_kaizen.rs` hacia 3 ficheros de `tests/`, con 3 aperturas `#[doc(hidden)] pub fn` y réplica del soporte de laboratorio bajo `tests/`. Meta `<= 106,100 / 109,000` con techo `109_000` intacto. 0 preguntas bloqueantes. Handoff a Dedalo.
