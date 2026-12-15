---
feature_name: aut-254-runtime-concurrency-status
created: "2026-12-15"
process: feature
purpose: Estabilizar contrato JSON de solo lectura runtime-concurrency-status en sddia-qa (sustituye BYPASS_PROVISIONAL_IDE F1)
branch_name: feat/aut-254-runtime-concurrency-status
persist_ref: docs/features/aut-254-runtime-concurrency-status
document_id: PBI-CORE-RUNTIME-CONCURRENCY-STATUS
tracker_ref: AUT-254
execution_id: "96980ffd-bdd1-479f-bf94-c8e9051bb59d"
agent: mayeuta
---

# Clarificación — AUT-254

## Fricción

- Familia F1 (`CONTRABANDO_SUSTRATO`) usa `[BYPASS_PROVISIONAL_IDE]` (~25–30 % de bypasses Ciclo 2026-12-G, Guardrail de Densidad de Prompt) para inspeccionar concurrencia mutante, binarios bajo `SddIA/target/debug/`, `.git/index.lock` y `.SddIA/state/active-executions.json` desde shell.
- Falta un subcomando determinista de solo lectura en `sddia-qa` que unifique esa consulta en un contrato JSON `DOMAIN_BLIND` sin leer sustrato interno ad hoc.

## Decisiones estabilizadas

| ID | Laudo |
|----|-------|
| L-CMD | Subcomando canónico: `runtime-concurrency-status --json` en `sddia-qa`, con filtro opcional `--execution-id <ID>`. Invocación APTO: `SDDIA_ALLOW_STALE_RUNTIME=0 <sddia_qa_release> runtime-concurrency-status --json`. |
| L-MOD | Módulo nuevo `SddIA/tools/sddia-qa/src/runtime_concurrency_status.rs`; export en `lib.rs`; registro en `main.rs` (`usage()` L43–L81 y `match cmd` L213–L322). |
| L-JSON | Contrato JSON fijo: `success` (bool), `mutating_active` (array), `debug_target_active` (array), `benign_daemons` (array), `git_index_lock` (bool), `active_executions` (objeto resumen / detalle), `safe_to_mutate` (bool). |
| L-RO | Estrictamente solo lectura: 0 mutaciones de disco, Git ni registro de ejecuciones. |
| L-DA2 | 0 rutas absolutas de host en la salida JSON (DA-2); tokens/basenames/relativos al repo; sanitizar campos heredados del índice si aportan paths. |
| L-BLIND | Diseño `DOMAIN_BLIND`: agnóstico de cliente/IDE/Kalma2; sin hardcodear recuentos de binarios ni rutas absolutas de host en código ni tests. |
| L-REG | Reutilizar el esquema de `.SddIA/state/active-executions.json` de `execution_registry.rs` (`ACTIVE_EXECUTIONS_REL` L7, `lookup_active_execution` L194). Índice ausente → tratar como vacío (`version`/`executions` vacíos), sin error fatal. |
| L-EID | Sin `--execution-id`: `active_executions` es resumen (`count` + ids u homólogo sin paths absolutos). Con `--execution-id <ID>`: detalle = entrada de `lookup_active_execution` o `null` si no existe. |
| L-PID | Excluir explícitamente el propio PID y PPID al inspeccionar procesos. |
| L-TOK | Clasificación por token exacto de basename de `argv[0]` y/o valor exacto de `--process` (mutantes vs benignos); sin coincidencias parciales ni globs. |
| L-DBG | `debug_target_active`: procesos cuyo ejecutable resuelve bajo el árbol relativo `SddIA/target/debug/` (reportar token/relativo, nunca abs host). |
| L-LOCK | `git_index_lock == true` iff existe `.git/index.lock` bajo el repo raíz. |
| L-SAFE | `safe_to_mutate == true` iff `mutating_active` está vacío **y** `git_index_lock == false`. `debug_target_active` y `benign_daemons` son informativos (no bloquean el booleano). |
| L-TEST | Tests unitarios `--lib` en `TempDir`: índice ausente/vacío, lookup por `execution_id`, detección de `.git/index.lock`, clasificación de tokens exactos (mutantes vs benignos) y ausencia de rutas absolutas de host en el JSON emitido. |
| L-DEP | `depends_on: []`. |
| L-ANCHOR | Evidencia locked: `SddIA/core/cumulo.paths.json`, `execution_registry.rs`, `sddia-qa` main/módulo, SHA `48602be3`. |

## Fuera de alcance

- Matar, señalizar o reordenar procesos; cualquier mutación de `.SddIA/state/` o Git.
- Sustitución completa del Guardrail de Densidad de Prompt fuera de la familia F1/`BYPASS_PROVISIONAL_IDE`.
- Hardcodes de conteos de binarios o rutas absolutas de host en producción o tests.
- Semillas Kaizen bajo `docs/todos/` (jurisdicción Cumulo / `Kaizen_Alert_Required`).

## AC (resumen)

| ID | Criterio |
|----|----------|
| CA-1 | `SDDIA_ALLOW_STALE_RUNTIME=0 <sddia_qa_release> runtime-concurrency-status --json` → JSON válido con `success: true` y campos del contrato; 0 rutas absolutas (DA-2). |
| CA-2 | Con `--execution-id <ID>` → entrada correspondiente del índice o `null`; 0 mutaciones de disco. |
| CA-3 | Tests `--lib` en `TempDir` cubren índice ausente/vacío, lookup, `index.lock`, tokens exactos y DA-2 en JSON. |
| CA-4 | Diseño `DOMAIN_BLIND` (sin referencias a clientes concretos ni acoplamiento a Kalma2/IDE). |

## Evidencia locked (sin erosión)

`.SddIA/state/active-executions.json` · `SddIA/core/cumulo.paths.json` · `SddIA/engine/execute-process/src/engine/execution_registry.rs` · `SddIA/target/debug` · `SddIA/tools/sddia-qa/src/main.rs` · `SddIA/tools/sddia-qa/src/runtime_concurrency_status.rs` · L7 · L43 · L81 · L194 · L213 · L322 · `48602be3` · `ACTIVE_EXECUTIONS_REL` · `CONTRABANDO_SUSTRATO` · `DOMAIN_BLIND` · `TempDir` · `active_executions` · `benign_daemons` · `debug_target_active` · `execution_id` · `git_index_lock` · `lookup_active_execution` · `mutating_active` · `null` · `runtime-concurrency-status` · `safe_to_mutate` · `sddia-qa`
