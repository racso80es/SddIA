---
feature_name: aut-370-productores-v2-epoch-aware
created: "2026-12-31"
updated: "2026-12-31"
process: feature
phase: Diseño de Blueprint
agent: dedalo
branch_name: feat/aut-370-productores-v2-epoch-aware
persist_ref: docs/features/aut-370-productores-v2-epoch-aware
pbi_ref: AUT-370
tracker_ref: AUT-370
execution_id: "6624254c-e539-42f2-82bf-7c50d699ca8c"
spec_ref: docs/features/aut-370-productores-v2-epoch-aware/spec.md
status: ready_for_execution
---

# Plan — AUT-370 (PBI-4b)

Blueprint de ejecución para Tekton (Tiempo 2/2). Diseño normativo completo en `spec.md`.
Abreviaturas:
- `EP = SddIA/engine/execute-process/src/engine`
- `SWCP = SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src`

## Fases y tareas (T0–T4)

| Fase | Tarea | Ficheros objetivo | Salida verificable | Estado |
|------|-------|-------------------|--------------------|--------|
| **T0** | Línea base y validación previa: `git_status` vía `skill:git-manager`, verificar `aut354_ac3_p7_line_budget` (`108.965 / 109.000`, `35` LOC libres), confirmar que ningún validador de inputs rechaza `cycle_schema` y limpiar `_agent_handoff.md` antes del primer commit. | — | Línea base anotada en `implementation.md` | done |
| **T1** | Dominio SE v2 puro en `sw-cycle-persist` (0 deps nuevas): crear `SWCP/ops/criteria.rs` (parser `std` puro sin `regex`, `extract_criteria`, `render_objectives_v2_narrative`) y `SWCP/ops/epoch_io.rs` (`ExpedienteCensus`, `GenesisSchema`, `resolve_genesis_schema_from`, `census`, `write_pair`, `read_payload`, `slot_json_exists`, `materialize_objectives_epoch_aware`, DTO puente `VerdictProjectionInput`, `validacion_payload_from_verdict`, `write_validacion_v2`, `execution_oracles_state`, `archive_validacion_gate_v2`) + reexports en `SWCP/ops/mod.rs` y tests `--lib` (`criteria_*`, `optin_precedence_*`, `verdict_mapping_table`, `census_*`). | `SWCP/ops/criteria.rs`, `SWCP/ops/epoch_io.rs`, `SWCP/ops/mod.rs` | `cargo test --manifest-path SddIA/Cargo.toml -p sw-cycle-persist --lib` verde (`RUSTFLAGS="-Dwarnings"`) | done |
| **T2** | Cableado quirúrgico P7 (`<= +35` LOC netos, objetivo `<= +20`) en los 4 productores de `execute-process/src/engine/` + suite de integración en `SddIA/engine/execute-process/tests/aut370_epoch_producers.rs` (excluido de P7): (a) `EP/cycle_persist/mod.rs` reexports; (b) `EP/workspace_init.rs` (WZ-E1-01: opt-in génesis v2, reentrada v2 sin mutar `.md`, v1 intacto); (c) `EP/ppr_review_verdict.rs` (WZ-E1-02: `V2Strict` vía `VerdictProjectionInput` + narrativa Imprenta sin tocar `sddia-io`, `V1ReadOnly` intacto); (d) `EP/lifecycle_phase_action.rs` + `EP/phase_capsules.rs` (WZ-E1-05: `execution.json`/`validacion.json` y `ValidacionPayloadV2.pbi_archived` en `V2Strict`, fail-closed en `Mixed`). | `EP/cycle_persist/mod.rs`, `EP/workspace_init.rs`, `EP/ppr_review_verdict.rs`, `EP/lifecycle_phase_action.rs`, `EP/phase_capsules.rs`, `SddIA/engine/execute-process/tests/aut370_epoch_producers.rs` | Tests `aut370_epoch_producers` (`genesis_*`, `reentry_*`, `ppr_v1_*`, `ppr_v2_*`, `ppr_mixed_*`, `lifecycle_v2_*`, `archive_v2_*`, `archive_mixed_*`) + `aut354_ac3_p7_line_budget` verdes | done |
| **T3** | Compilación selectiva `-p` (sin `--workspace`) y sellado de cápsulas en ambos perfiles (`release` y `debug`) para el blast radius exacto de `sw-cycle-persist`. | Binarios bajo `SddIA/target/{release,debug}/` | 4 binarios compilados y sellados en `release` y `debug` | done |
| **T4** | Oráculos de cierre y trazabilidad: `sddia-qa run-cargo-test` (`RUSTFLAGS="-Dwarnings"`, `timeout -k 5s 60s`), `sddia-qa verify-contracts-parity --json`, `sddia-qa verify-compiled-capsules --json` (invariante `KA-TOR-01`), auditoría Barrera P7 (`0` cambios en `sddia-core`, `0 B` en `sddia-io`, `0` cambios en `Cargo.toml`, `0` abs host DA-2) y registro observacional P.X `AUT-367` (`useful_hit_rate`). | `implementation.md`, `oracle-green.log` | Todos los oráculos en verde; `KA-TOR-01` OK | done |

**Orden y dependencias:** `T0 → T1 → T2 → T3 → T4`.

## Presupuesto LOC P7 (`aut354_ac3_p7_line_budget`, techo `109_000`)

Línea base medida en `main @ 65472d38`: `180` `.rs` en `SddIA/engine/execute-process/src/` (`108.924` LOC) + `SddIA/engine/execute-process/Cargo.toml` (`41` LOC) = **`108.965 / 109.000` LOC** -> **`35` LOC libres reales**.

| Fichero en ámbito `walkdir_rs` (`execute-process`) | LOC base | Delta objetivo | Delta máx | Margen restante |
|---|---:|---:|---:|---:|
| `SddIA/engine/execute-process/Cargo.toml` | `41` | `0` | `0` | — |
| `EP/cycle_persist/mod.rs` | `34` | `+3` | `+4` | — |
| `EP/workspace_init.rs` | `2727` | `+6` | `+14` | — |
| `EP/ppr_review_verdict.rs` | `235` | `+6` | `+10` | — |
| `EP/lifecycle_phase_action.rs` | `829` | `+3` | `+4` | — |
| `EP/phase_capsules.rs` | `4227` | `+2` | `+3` | — |
| **Subtotal `execute-process` (`walkdir_rs`)** | **`108.965`** | **`+20` (`108.985`)** | **`+35` (`109.000`)** | **`15` obj / `0` mín** |

- **Regla de descarga P7:** Toda lógica de dominio/extracción/proyección reside en `sw-cycle-persist` y todos los tests de integración de `execute-process` residen en `SddIA/engine/execute-process/tests/aut370_epoch_producers.rs` (excluido por `walkdir_rs` en `aut354_oracles.rs:74`). Prohibido subir `P7_EXECUTE_PROCESS_LINE_BUDGET_OLA0`.

## Plan de compilación, tests y sellado (`KA-TOR-01`)

Diferenciación estricta **paquete Cargo (`-p`)** vs **slug F5 (`--seal-capsules`)**:

| Rol | Crate / Paquete Cargo (`-p`) | Slug F5 (`--seal-capsules`) | Binario ELF (`release` / `debug`) |
|---|---|---|---|
| Librería dominio SE | `sw-cycle-persist` | *(lib, sin binario)* | — |
| Cápsula persistencia | `sw-cycle-persist-capsule` | `sw-cycle-persist` | `SddIA/target/{release,debug}/sw-cycle-persist` |
| Motor procesos | `execute-process` | `execute-process` | `SddIA/target/{release,debug}/execute-process` |
| QA / Aduanas | `sddia-qa` | `sddia-qa` | `SddIA/target/{release,debug}/sddia-qa` |
| Artefactos | `sddia-artifacts` | `sddia-artifacts` | `SddIA/target/{release,debug}/sddia-artifacts` |

- **Compilación selectiva (sin `--workspace`, `CARGO_TARGET_DIR=SddIA/target`):**
  - `CARGO_TARGET_DIR=SddIA/target cargo build --manifest-path SddIA/Cargo.toml --release -p sw-cycle-persist-capsule -p execute-process -p sddia-qa -p sddia-artifacts`
  - `CARGO_TARGET_DIR=SddIA/target cargo build --manifest-path SddIA/Cargo.toml -p sw-cycle-persist-capsule -p execute-process -p sddia-qa -p sddia-artifacts`
- **Tests (`timeout -k 5s 60s`, `RUSTFLAGS="-Dwarnings"`, `--manifest-path SddIA/Cargo.toml`):**
  - `-p sw-cycle-persist -p execute-process -p sddia-qa --lib` (vía `SddIA/target/release/sddia-qa run-cargo-test --json`)
  - `-p execute-process --test aut370_epoch_producers`
- **Sellado en ambos perfiles (`execute-process --seal-capsules --inputs-file`):**
  - Perfil `release` y `profile: "debug"` con slugs F5: `["sw-cycle-persist", "execute-process", "sddia-qa", "sddia-artifacts"]`.
- **Oráculo final `KA-TOR-01`:** `SddIA/target/release/sddia-qa verify-compiled-capsules --json` exigiendo por invariante `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` (sin conteos hardcodeados).

## Trazabilidad observacional P.X (`AUT-367`)

- **Línea base registrada en frío (Paso 0 y post-diseño, `2026-12-31`):**
  - `sddia-qa memory-store-status --json`: `memory_atoms.lance` = `624` -> `626` filas tras proyección de diseño (`capability_upserted: 2`, `embedding_model: "gemini-embedding-001"`, homogéneo).
  - `sddia-qa telemetry-rollup --date 2026-12-31 --json`: `memory_usage.query_attempts: 5`, `inject_count: 5`, `injection_rate: 1.0`, `useful_hit_rate: 0.0`.
- **Protocolo para Tekton / cierre de `AUT-370`:** Al concluir la ejecución y verificación de `AUT-370`, volver a consultar `sddia-qa telemetry-rollup --date YYYY-MM-DD --json` y `memory-store-status --json` en modo solo lectura para constatar si `useful_hit_rate > 0.0` queda expuesto tras las fases de ejecución/verificación. **PROHIBIDO** purgar átomos de `memory_atoms.lance` durante `AUT-370` (purga diferida tras cerrar la observación de `AUT-367`).

## Restricciones innegociables para Tekton

- `0` cambios en `SddIA/sddia-core/`, `0 B` en `SddIA/sddia-io/` (incl. `imprenta.rs`, `5912 B`), `0` dependencias nuevas en `execute-process/Cargo.toml` y `sw-cycle-persist/Cargo.toml`, `0` handlers nuevos en `execute-process/src/engine/handlers/`.
- Rama v1 de los cuatro productores: código actual preservado sin regresión semántica (default CI = v1).
- Sin mutar variables de entorno en tests (usar `resolve_genesis_schema_from`).
- Sin rutas absolutas de host (DA-2), sin fugas `.SddIA/` en artefactos/payloads nuevos y sin nombres de ficheros de telemetría `> 128` bytes (ecryptfs).
- Git exclusivamente vía `skill:git-manager`; sin escrituras en `docs/todos/`; no crear `oracle-green.log` ni editar `validacion.md` manualmente (`KZ-PRM-06`).

## Criterios de aceptación

AC-1…AC-7 de `clarify.md` (D4), con matriz de pruebas en `spec.md` §5 y oráculos en `spec.md` §6.
