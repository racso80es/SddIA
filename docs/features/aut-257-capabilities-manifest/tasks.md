---
feature_name: aut-257-capabilities-manifest
created: "2026-12-15"
process: feature
phase: design
branch_name: feat/aut-257-capabilities-manifest
persist_ref: docs/features/aut-257-capabilities-manifest
tracker_ref: AUT-257
document_id: PBI-CORE-CAPABILITIES-MANIFEST
execution_id: "d3ec62ee-fbf0-41cf-bcd3-ba2b5ccbdabc"
effort_est: M
value_class: CAPACIDAD
agent: dedalo
status: ready-for-execution
norm_ref: features-documentation-pattern
resume: true
---

# Tareas — AUT-257: Manifiesto Declarativo de Capacidades v1

Lista operativa alineada 1:1 con los slugs de `plan.md:phases` (`ola0_red_oracles_manifest`, `module_capabilities_manifest_wire`, `verify_tools_index_json`, `tempdir_lib_vaccines_da2`, `release_gates_doc_close`).

Relevo Tekton: `resume: true`, mismo `execution_id`, `feature_name: aut-257-capabilities-manifest`.

## Fase `ola0_red_oracles_manifest`

- [x] **T0.1** Baseline hermético vía `skill:git-manager` (status) en rama `feat/aut-257-capabilities-manifest`.
- [x] **T0.2** Capturar `oracle-red.log`: `<sddia-qa> capabilities-manifest --json` → comando desconocido; ausencia de `SddIA/tools/sddia-qa/src/capabilities_manifest.rs`; `verify-tools-index --json` pre-PBI (sin shape JSON); `cargo test -p sddia-qa --lib aut257_` ausente/rojo (`KZ-PRM-01`).

## Fase `module_capabilities_manifest_wire`

- [x] **T1.1** Crear `SddIA/tools/sddia-qa/src/capabilities_manifest.rs` con `run` / `collect_manifest`: JSON `schema_version: "1.0.0"`, `compiled_capsules` desde `SddIA/core/cumulo.paths.json`, `qa_commands`, `contracts`, `dynamic_asset` NFT-ready (`DOMAIN_BLIND`).
- [x] **T1.2** Identidades `uuid`/`slug`/`version`/`origin` (`core`\|`dynamic_asset`) / `mode` (`sync`\|`async`); `elf_rel` relativo sin duplicar prefijo `SddIA/`; 0 abs host (DA-2); 0 mutaciones.
- [x] **T1.3** Export `pub mod capabilities_manifest` en `SddIA/tools/sddia-qa/src/lib.rs`; registrar en `main.rs` (`usage()` + `match cmd`).

## Fase `verify_tools_index_json`

- [x] **T2.1** Extender `SddIA/tools/sddia-qa/src/verify_tools_index.rs`: `collect_report` + `run(repo, json_out)` con payload `success`, `definitions_count`, `index_count`, `findings_count`, `findings` (paths relativos/tokens).
- [x] **T2.2** Con `--json`: JSON puro por stdout, 0 contaminación stderr; sin flag: texto plano retrocompatible (`OK` / `FAILED`).
- [x] **T2.3** Export `pub mod verify_tools_index` en `lib.rs`; actualizar despacho `main.rs` y línea `usage()` `verify-tools-index [--json]`.

## Fase `tempdir_lib_vaccines_da2`

- [x] **T3.1** Vacunas `--lib` TempDir: `aut257_manifest_v1_deterministic`, `aut257_dynamic_asset_extensible`, `aut257_elf_rel_no_duplicate_sddia_prefix`.
- [x] **T3.2** Vacunas VTI: `aut257_verify_tools_index_json_ok`, `aut257_verify_tools_index_json_mismatch`.
- [x] **T3.3** `aut257_json_has_no_absolute_host_paths`; compat `gate-eda-unit-no-real-backend` (0 literales store en `#[cfg(test)]`); nombres fixture ≤128 B.

## Fase `release_gates_doc_close`

- [x] **T4.1** `cargo build --release -p sddia-qa`; `SDDIA_ALLOW_STALE_RUNTIME=0 <release> capabilities-manifest --json` y `verify-tools-index --json` con evidencia real.
- [x] **T4.2** Verificación final DA-2 + `DOMAIN_BLIND`; materializar `implementation.md` / `execution.md` (cerrar los 5 slugs de fase); Argos `validacion.md` (sin inventar APTO).
- [x] **T4.3** Commits vía `skill:git-manager`; **0** semillas bajo `docs/todos/`; **0** rutas absolutas de host en artefactos de fase.
