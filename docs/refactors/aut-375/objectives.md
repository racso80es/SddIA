---
feature_name: aut-375
created: "2026-12-31"
process: refactorization
purpose: Recuperar colchón P7 en execute-process extrayendo 4 bloques #[cfg(test)] inline (2941 LOC, 78 tests) hacia execute-process/tests sin tocar el techo 109_000 (AUT-375)
branch_name: refactor/aut-375
persist_ref: docs/refactors/aut-375
tracker_ref: AUT-375
pbi_ref: AUT-375
refinement_execution_id: "6435f3bf-37c5-4be4-8ba3-b82a0c51b8f9"
execution_id: "309f81e9-b890-4005-b8a9-9704cb18807e"
status: estabilizado
phase: mayeuta-stabilization
agents: mayeuta
norm_ref: features-documentation-pattern
project_slug: core
related_refs: ["AUT-354", "AUT-371", "AUT-372", "AUT-373", "KA-TOR-01"]
---

# Objetivos — aut-375

## Misión

Extracción mecánica pura (sin cambios de comportamiento) de 4 bloques `#[cfg(test)]` inline (2941 LOC, 78 tests) desde `SddIA/engine/execute-process/src/` hacia `SddIA/engine/execute-process/tests/` (excluido por `walkdir_rs` L74), para reducir `execute-process` de 108,967 / 109,000 LOC a ~106,026 / 109,000 LOC (<= 106,100, reducción >= 1,500), manteniendo intacto `P7_EXECUTE_PROCESS_LINE_BUDGET_OLA0 = 109_000`.

## Fricción

Con 33 LOC de margen, el presupuesto P7 bloquea AUT-371, AUT-372 y AUT-373 en `execute-process`. Gran parte del volumen medido son suites de test inline, no código productivo.

## Alcance

| Bloque | Origen | LOC | Tests | Destino |
|--------|--------|-----|-------|---------|
| F-A | `src/forges/factory.rs` L2497-L3586 | 1090 | 24 | `tests/forges_factory.rs` |
| F-B | `src/forges/factory.rs` L3588-L4032 | 445 | 13 | `tests/forges_factory.rs` |
| T | `src/engine/telemetry_reactive.rs` L459-L1174 | 716 | 13 | `tests/telemetry_reactive.rs` |
| E | `src/engine/enrich_fracture_pbi_kaizen.rs` L418-L1107 | 690 | 28 | `tests/enrich_fracture_pbi_kaizen.rs` |
| **Total** | | **2941** | **78** | |

Aperturas de visibilidad permitidas (solo estas, como `#[doc(hidden)] pub fn`): `resolve_meta_contract_path` y `update_meta_contract_artifact` en `src/forges/factory.rs`; `resolve_friction_cluster_config` en `src/engine/telemetry_reactive.rs`.

Soporte de laboratorio (`ParallelLabGuard`, `EventManagerTestHarness`, `fs_lab_tempdir`, `list_ecsts_by_event_type`) replicado bajo `tests/` con APIs `pub`, porque los originales son `#[cfg(test)]` del lib.

## Criterios de aceptación

- **CA-1 (LOC):** conteo `walkdir_rs` post-corte `<= 106,100 / 109,000`, con `aut354_ac3_p7_line_budget` en verde.
- **CA-2 (techo):** `P7_EXECUTE_PROCESS_LINE_BUDGET_OLA0 = 109_000` y `walkdir_rs` sin cambios.
- **CA-3 (cobertura):** 78 tests trasladados con el mismo nombre; 0 eliminados; 0 `#[ignore]` nuevos; ausentes de `src/` y presentes en los 3 binarios de `tests/`.
- **CA-4 (regresión):** `RUSTFLAGS="-Dwarnings" cargo test --manifest-path SddIA/Cargo.toml -p execute-process` en verde.
- **CA-5 (cero engorde):** diff de `src/` limitado a borrar los 4 bloques y a las 3 aperturas; 0 cambios en `src/lib.rs`, `src/engine/mod.rs`, `src/forges/mod.rs`, `src/engine/eda_port.rs`, `src/engine/handlers/`, `SddIA/sddia-core/`; 0 B en `SddIA/sddia-io/`; 0 deps o dev-deps nuevas en `Cargo.toml`.
- **CA-6 (KA-TOR-01):** `verify-compiled-capsules --json` mantiene `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`.
- **CA-7 (higiene):** cero rutas absolutas de host, cero fugas `.SddIA/`, cero `gh`, cero `source .dev/.env`, cero `git stash`; temporales solo en `/tmp/`, validados con `python3` y purgados.

## Fuera de alcance

AUT-371, AUT-372, AUT-373; otros bloques `#[cfg(test)]` de `execute-process`; cambios en el oráculo P7.

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
- Laudos detallados en `clarify.md` (L-SCOPE, L-META, L-VIS, L-LAB, L-QA, L-ORACLE).
