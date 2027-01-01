---
feature_name: aut-375
created: 2027-01-01
process: refactorization
purpose: Validación independiente Argos (KZ-PRM-06) sobre AUT-375 extracción Vía A de 78 tests inline en execute-process
branch_name: refactor/aut-375
persist_ref: docs/refactors/aut-375
tracker_ref: AUT-375
pbi_ref: AUT-375
refinement_execution_id: 6435f3bf-37c5-4be4-8ba3-b82a0c51b8f9
execution_id: 309f81e9-b890-4005-b8a9-9704cb18807e
phase: verificacion
agents: argos
norm_ref: features-documentation-pattern
project_slug: core
global: APTO
validated_code_commit: 85e03108
validated_docs_commit: '41333245'
baseline_commit: 4bfd284d
ac_matrix:
  AC-1: APTO
  AC-2: APTO
  AC-3: APTO
  AC-4: APTO
  AC-5: APTO
  AC-6: APTO
  AC-7: APTO
oracle_evidence:
  O1: PASS — RUSTFLAGS=-Dwarnings cargo test -p execute-process (78 integración + 1355 lib + aut354_ac3_p7_line_budget ok, oracle-green.log @ 85e03108/41333245)
  O2: PASS — walkdir_rs = 106025 / 109000 LOC (reducción 2942 LOC vs 108967 en 4bfd284d; cumple <= 106100 y >= 1500)
  O3: PASS — cargo test -- --list rc_o3=0 (0 prefijos inline antiguos en lib; 37+13+28=78 en 3 binarios de integración)
  O4: 'PASS — git diff 4bfd284d..85e03108 solo 3 ficheros src y 3 aperturas #[doc(hidden)] pub fn (oracle-green.log)'
  O5: PASS — equivalencia normalizada 78/78 cuerpos de test vs 4bfd284d (rc_o5=0, S-PATH common)
  O6: 'PASS — rc_o6=0 (0 #[ignore], 0 allow nuevos, 0 rutas host DA-2, 0 credenciales; raw strings 7/0/2)'
  O7: PASS — verify-compiled-capsules KA-TOR-01 (binary_count == crate_count 43/43, stale_count 0, missing_count 0, release+debug)
  O8: PASS — zonas congeladas intactas (0 cambios en sddia-core, sddia-io, lib.rs, mod.rs, Cargo.toml, engine/handlers y techo 109_000)
checks:
- id: P7_LINE_BUDGET_ORACLE
  name: P7_LINE_BUDGET_ORACLE
  result: PASS
- id: REGRESSION_SUITE_INTEGRATION_AND_LIB
  name: REGRESSION_SUITE_INTEGRATION_AND_LIB
  result: PASS
- id: COVERAGE_INVENTORY_78_TESTS
  name: COVERAGE_INVENTORY_78_TESTS
  result: PASS
- id: FROZEN_ZONES_AND_ZERO_BLOAT_P7
  name: FROZEN_ZONES_AND_ZERO_BLOAT_P7
  result: PASS
- id: KA_TOR_01_COMPILED_CAPSULES_PARITY
  name: KA_TOR_01_COMPILED_CAPSULES_PARITY
  result: PASS
- id: HYGIENE_DA2_AND_DOC_CLOSURE
  name: HYGIENE_DA2_AND_DOC_CLOSURE
  result: PASS
non_blocking_findings:
- 'S-LAB: extensión acotada en tests/common/mod.rs (L313-L341) aceptada en spec.md §2 con #![allow(dead_code)] preexistente en L3'
- 'EXEC 309f81e9-b890-4005-b8a9-9704cb18807e: bloqueo previo en Ejecución headless (AUT-166 en sandbox MCP y desvío a feat/plumb-cid disparado por kalma2.rs:511 + tracker_stamp.rs:1443), validado independientemente en host sobre 41333245; Bug de aislamiento pendiente tras cierre de AUT-375'
- 'Telemetría refine-item: llm_usage.source=unavailable (incidencia conocida Buffer §3.4)'
validated_base_sha: 4bfd284d1bbfda7ebc042658517d404c2929cf95
validated_head_sha: d62ef263014cb43271931d6c86a4853fbc6ff897
validated_tree_sha: 47a17c018d08a504e1f2657ed8a3fe673df8a263
diff_digest: sha256:4fc12f5eb64c15070df1b070999664f3a8e3cf3abca0dd3a1e21ce79bbf50834
---

# Validación — aut-375 (Argos)

Verificación independiente emitida por **Argos** bajo **KZ-PRM-06** sobre la rama `refactor/aut-375` (`85e03108` código Vía A + `41333245` evidencia documental y oráculos `O1`–`O8`, base `main @ 4bfd284d`).

## Veredicto Global

**APTO** — Los 7 criterios de aceptación (`CA-1`..`CA-7` / `AC-1`..`AC-7`) y los 8 oráculos (`O1`–`O8`) se cumplen íntegramente con evidencia verificable en `docs/refactors/aut-375/oracle-green.log` y contraste directo sobre el diff `4bfd284d..85e03108`.

## Matriz de Criterios de Aceptación

| ID | Criterio | Evidencia verificada | Estado |
|----|----------|----------------------|--------|
| AC-1 | Reducción P7 `walkdir_rs <= 106,100 / 109,000` y `aut354_ac3_p7_line_budget` verde | `106,025 / 109,000` LOC (`-2,942` LOC vs `108,967` en `4bfd284d`), test `aut354_ac3_p7_line_budget` ok (`oracle-green.log`) | **APTO** |
| AC-2 | Techo `P7_EXECUTE_PROCESS_LINE_BUDGET_OLA0 = 109_000` y `walkdir_rs` intactos | `SddIA/engine/execute-process/src/engine/aut354_oracles.rs` L6 sin cambios en `4bfd284d..85e03108` | **APTO** |
| AC-3 | 78 tests trasladados con mismo nombre, 0 eliminados, 0 `#[ignore]` nuevos | `forges_factory` (37) + `telemetry_reactive` (13) + `enrich_fracture_pbi_kaizen` (28) = `78`; 0 inline en `--lib` (`O3`, `O5`, `O6`) | **APTO** |
| AC-4 | `RUSTFLAGS="-Dwarnings" cargo test --manifest-path SddIA/Cargo.toml -p execute-process` verde | `rc_int=0` (78 passed), `rc_lib=0` (1355 passed, 0 failed) en `oracle-green.log` (`O1`) | **APTO** |
| AC-5 | Cero engorde P7 y zonas congeladas intactas | Solo 3 ficheros `src/` tocados con 3 `#[doc(hidden)] pub fn` (`resolve_meta_contract_path`, `update_meta_contract_artifact`, `resolve_friction_cluster_config`); 0 cambios en `sddia-core/`, `sddia-io/`, `src/lib.rs`, `mod.rs`, `Cargo.toml`, `engine/handlers/` (`O4`, `O8`) | **APTO** |
| AC-6 | Paridad KA-TOR-01 por invariante (`release+debug`) | `verify-compiled-capsules --json`: `binary_count == crate_count` (`43 == 43`), `stale_count: 0`, `missing_count: 0`, `success: true` (`O7`) | **APTO** |
| AC-7 | Higiene DA-2, cero fugas y temporales purgados | 0 rutas absolutas de host, 0 credenciales, 0 fugas de almacenamiento interno, 0 `tests/aut375/` ni `include!` (`O6`) | **APTO** |

## Hallazgos no bloqueantes

1. **S-LAB (`tests/common/mod.rs` L313-L341)**: soporte de laboratorio aceptado en `spec.md` §2 reutilizando `#![allow(dead_code)]` preexistente en L3.
2. **Bloqueo previo en Ejecución headless (`EXEC 309f81e9-b890-4005-b8a9-9704cb18807e`)**: `AUT-166` en sandbox MCP y desvío de checkout a `feat/plumb-cid` disparado por `kalma2.rs:511` + `tracker_stamp.rs:1443`; rama restaurada limpiamente a `41333245` y validada independientemente en host. Bug de aislamiento pendiente de abrir y resolver tras el cierre de `AUT-375`.
3. **Telemetría LLM en `refine-item`**: `llm_usage.source=unavailable` (incidencia conocida Buffer §3.4).