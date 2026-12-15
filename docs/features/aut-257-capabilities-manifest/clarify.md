---
feature_name: aut-257-capabilities-manifest
created: "2026-12-15"
process: feature
purpose: Estabilizar Manifiesto Declarativo de Capacidades v1 (capabilities-manifest --json) y verify-tools-index --json en sddia-qa (sustituye BYPASS_PROVISIONAL_IDE F5)
branch_name: feat/aut-257-capabilities-manifest
persist_ref: docs/features/aut-257-capabilities-manifest
document_id: PBI-CORE-CAPABILITIES-MANIFEST
tracker_ref: AUT-257
execution_id: "d3ec62ee-fbf0-41cf-bcd3-ba2b5ccbdabc"
agent: mayeuta
---

# Clarificación — AUT-257

## Fricción

- Familia F5 (`PEGAMENTO_COGNITIVO`) usa `[BYPASS_PROVISIONAL_IDE]` (~10 % de bypasses Ciclo 2026-12-G, Guardrail de Densidad de Prompt) para inventariar capacidades Core, cápsulas compiladas, comandos QA y contratos leyendo el árbol a mano.
- Falta el Manifiesto Declarativo de Capacidades v1 (Semilla Estructural §8.1.4) como subcomando determinista de solo lectura en `sddia-qa`, con ranura extensible `dynamic_asset` NFT-ready sin acoplar proveedor/red DLT.
- `verify-tools-index` solo emite texto plano; los agentes necesitan `--json` estructurado (éxito, conteos, hallazgos) sin contaminar `stderr` cuando el flag está activo.

## Decisiones estabilizadas

| ID | Laudo |
|----|-------|
| L-CMD | Subcomando canónico nuevo: `capabilities-manifest --json` en `sddia-qa`. Invocación APTO: `SDDIA_ALLOW_STALE_RUNTIME=0 <sddia_qa_release> capabilities-manifest --json`. Sin `--json` → usage/error no-cero (contrato JSON-puro; no hay modo texto). |
| L-VTI | Extender `verify-tools-index` para aceptar `--json` (despacho `main.rs` L214). Sin flag: salida texto plano retrocompatible (`verify-tools-index: OK` / `FAILED` + líneas). Con `--json`: **JSON puro por `stdout`**, `0` contaminación de `stderr` (hallazgos van en el JSON). Invocación: `SDDIA_ALLOW_STALE_RUNTIME=0 <sddia_qa_release> verify-tools-index --json`. |
| L-MOD | Módulo nuevo `SddIA/tools/sddia-qa/src/capabilities_manifest.rs`; registro en `main.rs` (`usage()` L43–L81 y `match cmd` L213–L322). Extender `SddIA/tools/sddia-qa/src/verify_tools_index.rs` (firma `run` con flag/args JSON). |
| L-LIB | Exportar `pub mod capabilities_manifest` y `pub mod verify_tools_index` en `SddIA/tools/sddia-qa/src/lib.rs` para vacunas `--lib` en `TempDir` (mismo patrón que `repo_baseline_status` / `runtime_*_status`). `main.rs` despacha vía `sddia_qa::…` o reexport equivalente. |
| L-PATHS | Derivar topología **dinámicamente** desde `SddIA/core/cumulo.paths.json`: `compiled_capsules` (L97–L101: `native_root`, `wasm_root`, `profiles`), `directories` (tools/process/contracts/…), `contracts`, catálogo real de cápsulas/procesos. **Prohibido** hardcodear recuentos de binarios o rutas absolutas de host (DA-2). |
| L-JSON | Contrato JSON v1 fijo (`schema_version: "1.0.0"`, `DOMAIN_BLIND`, 0 rutas absolutas de host): `schema_version`, `compiled_capsules` (resuelto dinámicamente), `qa_commands`, `contracts`, sección `dynamic_asset` NFT-ready. |
| L-ID | Identidad por capacidad/cápsula: `uuid`, `slug`, `version`, `origin` ∈ {`core`, `dynamic_asset`} (NFT-ready). Modo: `sync` \| `async`. Rutas ELF **relativas** al repo **sin duplicar** el prefijo `SddIA/` ya presente en `cumulo.paths.json`. Contratos I/O referenciados por token/relativo, nunca abs host. |
| L-DA | Descriptor estructurado `dynamic_asset`: ranura extensible NFT-ready, `DOMAIN_BLIND`, agnóstica de cliente y de red DLT/proveedor; schema abierto a campos futuros sin romper `schema_version` 1.0.0 (forward-compatible). |
| L-VTI-J | Payload `verify-tools-index --json`: al menos `success` (bool), conteos (`definitions_count` / `index_count` / `findings_count` u homólogos estables) y `findings` (array de strings o objetos `{scope,kind,path_or_name}` con paths relativos/tokens, nunca abs host). Exit code: `0` si `success`, `1` si hallazgos (paridad con texto). |
| L-RO | Estrictamente solo lectura: **0** mutaciones en Git ni disco. |
| L-DA2 | **0** rutas absolutas de host en JSON emitido ni en artefactos de diseño (DA-2); solo tokens/basenames/relativos. |
| L-BLIND | Diseño `DOMAIN_BLIND`: agnóstico de cliente; sin acoplar proveedor NFT/DLT ni hardcodear inventarios. |
| L-TEST | Tests unitarios `--lib` en `TempDir`: (1) emisión determinista manifiesto v1; (2) esquema `dynamic_asset` extensible; (3) `verify-tools-index --json` caso válido y con desajuste; (4) **0** fugas de rutas absolutas de host (DA-2). Compatibles con `gate-eda-unit-no-real-backend` (evitar literales de store en `#[cfg(test)]`). Nombres de ficheros de fixture `<= 128` B (`ecryptfs`). |
| L-DEDALO | Cierre de diseño (fase posterior, `stop_after: design`): `plan.md` con `phases` estructuradas + `tasks.md` listo para relevo Tekton (`resume: true`, mismo `execution_id`, `feature_name: aut-257-capabilities-manifest`); **0** rutas abs host en esos artefactos. |
| L-DEP | `depends_on: []`. |
| L-ANCHOR | Evidencia locked: `SddIA/core/cumulo.paths.json`, `capabilities_manifest.rs`, `main.rs`, `verify_tools_index.rs`, L1 · L15 · L43 · L81 · L213 · L214 · L322, SHA `48602be3`, `DOMAIN_BLIND`, `PEGAMENTO_COGNITIVO`. |

## Fuera de alcance

- Mutaciones Git/disco; escritura de cápsulas, índices o contratos.
- Sustitución completa del Guardrail de Densidad de Prompt fuera de la familia F5/`BYPASS_PROVISIONAL_IDE`.
- Acoplamiento a un proveedor NFT, red DLT concreta o cliente IDE/Kalma2.
- Hardcodes de conteos de binarios o rutas absolutas de host en producción o tests.
- Semillas Kaizen bajo `docs/todos/` (jurisdicción Cumulo / `Kaizen_Alert_Required`).
- Edición de `_agent_handoff.md` (gestión automática del runtime).
- Materializar `plan.md`/`tasks.md` en esta fase (relevo Dédalo/`stop_after: design`).

## AC (resumen)

| ID | Criterio |
|----|----------|
| CA-1 | `SDDIA_ALLOW_STALE_RUNTIME=0 <sddia_qa_release> capabilities-manifest --json` → JSON válido con `schema_version`, `compiled_capsules` (dinámico desde `cumulo.paths.json`), `qa_commands`, `contracts` y `dynamic_asset` NFT-ready; **0** rutas absolutas de host (DA-2). |
| CA-2 | `SDDIA_ALLOW_STALE_RUNTIME=0 <sddia_qa_release> verify-tools-index --json` → JSON con `success`, conteos y hallazgos; sin `--json` se preserva texto plano; con `--json`, stdout puro sin contaminación stderr. |
| CA-3 | Tests `--lib` en `TempDir`: manifiesto v1 determinista, `dynamic_asset` extensible, `verify-tools-index --json` válido/desajuste, DA-2; `gate-eda-unit-no-real-backend`; nombres ≤128 B. |
| CA-4 | Diseño `DOMAIN_BLIND` (agnóstico de cliente / proveedor). |
| CA-5 | Identidades con `uuid`/`slug`/`version`/`origin` (`core`\|`dynamic_asset`), `mode` (`sync`\|`async`), rutas ELF relativas sin duplicar `SddIA/`. |

## Evidencia locked (sin erosión)

`SddIA/core/cumulo.paths.json` · `SddIA/tools/sddia-qa/src/capabilities_manifest.rs` · `SddIA/tools/sddia-qa/src/main.rs` · `SddIA/tools/sddia-qa/src/verify_tools_index.rs` · L1 · L15 · L43 · L81 · L213 · L214 · L322 · `48602be3` · `DOMAIN_BLIND` · `PEGAMENTO_COGNITIVO` · `TempDir` · `capabilities-manifest` · `compiled_capsules` · `contracts` · `cumulo.paths.json` · `dynamic_asset` · `qa_commands` · `schema_version` · `sddia-qa` · `success` · `verify-tools-index`
