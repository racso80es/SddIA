---
feature_name: aut-375
created: "2026-12-31"
process: refactorization
purpose: Especificación de conformidad (as-built) de la extracción mecánica de 4 bloques #[cfg(test)] (2941 LOC, 78 tests) de execute-process/src hacia execute-process/tests, ya materializada en el HEAD de refactor/aut-375 (AUT-375)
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
design_mode: as-built-conformance
norm_ref: features-documentation-pattern
project_slug: core
related_refs: ["AUT-354", "AUT-371", "AUT-372", "AUT-373", "KA-TOR-01"]
inputs: ["objectives.md", "clarify.md", "oracle-green.log"]
---

# Especificación — aut-375

Dedalo, fase **Diseño de refactor**. Consume `objectives.md` y `clarify.md` (laudos L-*). Toda la evidencia se leyó en vivo vía MCP `sddia-workspace-server` (`fs_read`, `fs_list`, `git_status`).

## 0. Hallazgo que reorienta el diseño

La extracción **ya está materializada y commiteada** en el HEAD de `refactor/aut-375`: `git_status` devuelve árbol limpio, y `src/` y `tests/` ya tienen la forma final (§1). La rama se recreó desde `main` actualizado (`workspace_init`), así que el corte llegó por la base.

Este `spec.md` sustituye a la versión anterior de esta misma ejecución, que ordenaba cortar rangos de línea que ya no existen y crear `tests/lab_support/mod.rs`, que la implementación no usa. Aplicar ese diseño sobre el HEAD actual sería destructivo o no haría nada. El diseño pasa a ser de **conformidad**: fija qué forma *as-built* se acepta frente a los laudos y qué oráculos debe cerrar Argos. Tekton no edita código salvo que un oráculo falle (§5).

No verificado en esta fase: el SHA de HEAD ni el commit que introdujo el corte, porque el MCP solo expone `status`. `oracle-green.log` (pase previo) cita `4bfd284d` como HEAD pre-commit.

## 1. Evidencia as-built (verificada en vivo)

| # | Hecho | Fuente |
|---|-------|--------|
| A1 | `src/forges/factory.rs` = 2497 líneas (base 4032, −1535); 0 `#[cfg(test)]`, 0 `include!` | `fs_read` |
| A2 | `src/engine/telemetry_reactive.rs` = 458 líneas (base 1174, −716); 0 `#[cfg(test)]`, 0 `include!` | `fs_read` |
| A3 | `src/engine/enrich_fracture_pbi_kaizen.rs` = 416 líneas (base 1107, −691); 0 `#[cfg(test)]`, 0 `include!` | `fs_read` |
| A4 | Aperturas: `factory.rs` L97-L98 `#[doc(hidden)]` + `pub fn resolve_meta_contract_path(`; L157-L158 `#[doc(hidden)]` + `pub fn update_meta_contract_artifact(`; `telemetry_reactive.rs` L366-L367 `#[doc(hidden)]` + `pub fn resolve_friction_cluster_config(`. 0 aperturas en `enrich_fracture_pbi_kaizen.rs` | `fs_read` |
| A5 | `tests/forges_factory.rs` (1542 LOC): 37 `#[test]`, 37 nombres únicos; F-B en `mod aut131_forge_rollback_tests` (L1099); F-A aplanado a la raíz | `fs_read` |
| A6 | `tests/telemetry_reactive.rs` (724 LOC): 13 `#[test]`, 13 únicos, aplanado | `fs_read` |
| A7 | `tests/enrich_fracture_pbi_kaizen.rs` (693 LOC): 28 `#[test]`, 28 únicos, aplanado | `fs_read` |
| A8 | En los 3 binarios: 0 `#[ignore]`, 0 `allow(`, 0 `crate::`. Solo queda un `super::` (dentro de `mod aut131_forge_rollback_tests`) | `fs_read` |
| A9 | Soporte de lab en `tests/common/mod.rs` (313 → 341 LOC, solo adición al final, L313-L341): `parallel_mock_scope()`, `fs_lab_tempdir()`, `list_ecsts_by_event_type()`. `#![allow(dead_code)]` preexistente en L3. No existe `tests/lab_support/` | `fs_read`, `fs_list` |
| A10 | Consumo de `common`: `forges_factory` y `telemetry_reactive` usan `BackendGuard` + `parallel_mock_scope`; `enrich_fracture_pbi_kaizen` usa `fs_lab_tempdir` + `list_ecsts_by_event_type` | `fs_read` |
| A11 | `Cargo.toml` sin `[[test]]`, sin `autotests = false`, dev-deps = `tempfile`, `sddia-daemon-runtime` (sin cambios frente a `clarify.md`) | `fs_read` |
| A12 | Proyección P7: 108,967 − 1,535 − 716 − 691 = **106,025 / 109,000** (incluye las +3 líneas `#[doc(hidden)]`). Coincide con `oracle-green.log` | aritmética sobre A1-A3 |

## 2. Laudos de diseño sobre la forma as-built

### S-CUT — conforme

Los 4 bloques y sus separadores ya no están en `src/` (A1-A3); los deltas (−2,942 en total) cuadran con los rangos de `clarify.md` más una línea en blanco por bloque.

### S-VIS — conforme

Exactamente las 3 aperturas de **L-VIS**, en forma canónica `#[doc(hidden)]` + `pub fn` (A4). Cualquier otra apertura en `src/` es NO CONFORME.

### S-LAB — se acepta `tests/common/mod.rs` (sustituye a `tests/lab_support/`)

**L-LAB** permitía la réplica "en `tests/common/` o módulo equivalente", y **L-OOS** admite añadir soporte a `tests/common/mod.rs` para **L-LAB**. La forma as-built es una adición pura al final del fichero y reutiliza `install_backend(.., LabBackend::Mock)`, que da:

- serialización por el mutex `PARALLEL_LAB` del binario;
- `clear_port()` al adquirir;
- `InMemoryEventManagerMock` instalado mientras viva el guard.

`#![allow(dead_code)]` es preexistente (L3), así que no se añade ningún `allow` nuevo.

**Desviación aceptada, a vigilar (R1):** `BackendGuard` no implementa `Drop`. Al soltarlo libera el mutex pero no llama a `clear_port()`, a diferencia de `ParallelLabGuard`. Dentro de cada binario no tiene efecto observable mientras todo test que use el puerto adquiera antes un guard, porque `install_backend` limpia al adquirir. Si Argos observa flakiness o fuga de estado entre tests, la corrección se hace solo en `tests/common/mod.rs` (añadir `Drop` con `clear_port()`), nunca en `src/`.

### S-SHAPE — se acepta el aplanado de `mod tests`

F-A, T y E quedan en la raíz de su binario y F-B conserva `mod aut131_forge_rollback_tests`. Los nombres de función se preservan, que es lo que exige **L-PRESERVE** / CA-3. Cambian los ids de `--list`:

| Origen (lib) | Destino |
|---|---|
| `forges::factory::tests::X` | `X` en el binario `forges_factory` |
| `forges::factory::aut131_forge_rollback_tests::X` | `aut131_forge_rollback_tests::X` en `forges_factory` |
| `engine::telemetry_reactive::tests::X` | `X` en `telemetry_reactive` |
| `engine::enrich_fracture_pbi_kaizen::tests::X` | `X` en `enrich_fracture_pbi_kaizen` |

### S-PATH — se sustituye el diff byte a byte por equivalencia de cuerpo

Los cuerpos usan wrappers locales (`forge_lab_scope()`, `port_harness()`) sobre `common::parallel_mock_scope()`, rutas `execute_process::…` y la importación glob `execute_process::forges::factory::*`. Eso no es byte-idéntico al original. Por eso el oráculo O5 de la versión anterior se reemplaza por el O5 de §4, que compara cuerpos de test normalizados. Las únicas diferencias admitidas son:

- rutas `crate::` y `super::super::` a `execute_process::`;
- llamadas a helpers `test_lab` / `EventManagerTestHarness` a `common::*` o a un wrapper local que solo delega en `common::*`;
- la reindentación por el aplanado.

Aserciones, fixtures y literales deben coincidir.

## 3. Zonas congeladas (L-NOCHANGE)

0 cambios frente a la base pre-corte en: `src/lib.rs`, `src/engine/mod.rs`, `src/forges/mod.rs`, `src/engine/eda_port.rs`, `src/engine/handlers/`, `src/engine/aut354_oracles.rs`, `Cargo.toml`, `SddIA/sddia-core/`, `SddIA/sddia-io/`.

`tests/common/mod.rs` solo admite la adición de S-LAB (L313-L341). Fuera de `tests/`, el único fichero de `src/` tocado es cada uno de los 3 de A1-A3.

## 4. Oráculos de cierre (para Argos; L-ORACLE, L-QA, L-KA-TOR)

| ID | Oráculo | Criterio |
|---|---|---|
| O1 | `RUSTFLAGS="-Dwarnings" cargo test --manifest-path SddIA/Cargo.toml -p execute-process` | verde (lib y todos los binarios de `tests/`), incluido `engine::aut354_oracles::aut354_ac3_p7_line_budget` |
| O2 | Conteo `walkdir_rs` (script `python3` en `/tmp/`: `.rs` + `Cargo.toml` bajo `SddIA/engine/execute-process/`, saltando directorios `tests`, suma de `splitlines()`) | `<= 106,100`; esperado 106,025 |
| O3 | Inventario `cargo test -p execute-process -- --list` | 0 ids con prefijo `forges::factory::tests::`, `forges::factory::aut131_forge_rollback_tests::`, `engine::telemetry_reactive::tests::` o `engine::enrich_fracture_pbi_kaizen::tests::` en el binario lib; 37 + 13 + 28 = 78 en los 3 binarios (A5-A7) |
| O4 | Diff de `src/` frente a la base pre-corte, vía `skill:git-manager` | solo los 3 ficheros de A1-A3; solo borrados de los 4 bloques y separadores, más 3 `+#[doc(hidden)]` y 3 `fn` a `pub fn` |
| O5 | Equivalencia de cuerpos: script `python3` en `/tmp/` que extrae cada `fn` de test del bloque original (base pre-corte vía git-manager) y de su copia en `tests/`, normaliza indentación y las sustituciones de S-PATH y compara | 78/78 equivalentes; 0 diferencias en aserciones, fixtures o literales |
| O6 | Búsqueda de prohibidos en los 3 binarios, en el tramo añadido a `tests/common/mod.rs` y en los docs de `persist_ref` | 0 `#[ignore]`, 0 `allow(` nuevos, 0 rutas absolutas de host, 0 `.SddIA/` en código nuevo fuera de fixtures de test preexistentes |
| O7 | `verify-compiled-capsules --json` (KA-TOR-01) | `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0` |
| O8 | Zonas congeladas de §3 | 0 cambios |

`oracle-green.log` (pase previo) declara O1, O2, O7 y parte de O8 en verde: 78/78 integración, 1355 lib, P7 106,025, KA-TOR 43/43. Es evidencia **previa** y no se re-ejecutó en esta fase; Argos debe re-medir. O3, O4 y O5 no constan como ejecutados.

Sobre O6: los fixtures de E escriben `.SddIA/projects/lab.md` dentro de un tempdir. Es un literal de fixture trasladado del original, no una fuga, y no cuenta como violación de L-HYGIENE.

## 5. Riesgos

| ID | Riesgo | Mitigación |
|---|---|---|
| R1 | `BackendGuard` sin `Drop` deja el mock instalado tras soltar el guard | Ver S-LAB; si aparece, se corrige solo en `tests/common/mod.rs` |
| R2 | Glob `use execute_process::forges::factory::*` amplía el espacio de nombres del binario y puede ocultar colisiones | `-Dwarnings` + O1; si colisiona, se sustituye por imports explícitos sin tocar cuerpos |
| R3 | Base pre-corte no identificada por SHA en esta fase | Argos la fija vía git-manager (log del fichero `src/forges/factory.rs`) antes de O4 y O5 |
| R4 | Algún test perdió el guard de lab al reescribirse | O5 lo detecta como diferencia no admitida |

## 6. Fuera de alcance

`AUT-371`, `AUT-372`, `AUT-373`; otros bloques `#[cfg(test)]` de `execute-process`; cambios en `walkdir_rs` o en el techo `P7_EXECUTE_PROCESS_LINE_BUDGET_OLA0 = 109_000`; nuevas deps o dev-deps; binarios o crates nuevos.

## 7. Veredicto

**ok**: el diseño queda cerrado como conformidad as-built. Los hechos estructurales (A1-A12) cumplen CA-1 (proyección), CA-2, CA-3 (recuento y nombres) y CA-5 en lo observable por lectura. CA-4, CA-6 y la conformidad completa de CA-3 y CA-5 dependen de O1-O8, que debe re-ejecutar Argos. Plan en `plan.md`.
