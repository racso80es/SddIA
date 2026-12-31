---
feature_name: aut-366
created: "2026-12-31"
updated: "2026-12-31"
process: feature
purpose: Estabilización Mayeuta — AUT-366 refine-item emite telemetría al ledger diario y execution-status proyecta verdict/open_questions/brief del workspace refine-item
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/aut-366
persist_ref: docs/features/aut-366
pbi_ref: AUT-366
tracker_ref: AUT-366
execution_id: "94ebb9e8-3a8b-4f0e-83f5-b1fd7429c90f"
refinement_execution_id: "ceaaf32d-88a0-432c-be00-99c3dc1e63c5"
norm_ref: features-documentation-pattern
value_class: OBSERVABILIDAD
effort_est: S
mayeuta_verdict: ok
laudo: aut-366-refine-item-telemetry-and-status-projection-additive
open_decisions: 0
depends_on:
  - AUT-336
---

# Clarificación — aut-366

Transcript Mayeuta (2026-12-31). Fase **Estabilización de Requisitos** del proceso `feature`.
Semilla refinada: **AUT-366** `[KAIZEN] refine-item: emitir telemetría al ledger diario y proyectar brief/verdict/open_questions en execution-status` (`refine-item` `ceaaf32d-88a0-432c-be00-99c3dc1e63c5`, verdict `refined`, `open_questions: []`).
Provider Linear: sin copia bajo `docs/todos/`. Canal leído: `.SddIA/state/tracker-outbound/AUT-366.jsonl` (solo operaciones, sin cuerpo); cuerpo canónico: `.SddIA/workspaces/refine-item/ceaaf32d-88a0-432c-be00-99c3dc1e63c5/item.refined.md`.
Anclaje: workspace-init recreó `feat/aut-366` desde `main` actualizado con `origin/main` (evidencia `phase_reports.json` del workspace `94ebb9e8…`).
Esta parada: `clarify.md` + `objectives.md`; diseño Dedalo después.

---

## D0 — Apertura formal

| Pregunta | Decisión |
|----------|----------|
| Proceso | `feature` |
| `feature_name` | `aut-366` |
| Rama | `feat/aut-366` |
| `persist_ref` | `docs/features/aut-366` |
| Tracker | **AUT-366** (Linear), `type: kaizen`, `project_slug: core` |
| `execution_id` | `94ebb9e8-3a8b-4f0e-83f5-b1fd7429c90f` |
| Refine previo | `ceaaf32d-88a0-432c-be00-99c3dc1e63c5` — DoR cerrado |
| Dependencias | **AUT-336** (proyección aditiva `verdict`/`blocked_phase`/`blocking_findings`, ya en `main`) |
| Stop planning | esta parada: `clarify.md` + `objectives.md` |

**Peaje:** un `persist_ref`, un PR.

---

## D1 — Estado actual (Filtro A, no narrativa)

| Hecho | Evidencia |
|-------|-----------|
| `run_process` despacha `refine-item` con `return handlers::refine_item::run(repo, process_inputs)` (retorno directo, igual que otros handlers dedicados) | `SddIA/engine/execute-process/src/engine/mod.rs` L293–L295 |
| El peaje de telemetría existe como módulo compartido `build_peaje_execution_telemetry(repo, event_id, process, state, inputs, …)` → `ProcessExecutionTelemetryDto` (incl. `llm_usage`) | `SddIA/engine/execute-process/src/engine/execution_telemetry_peaje.rs` (reexport de `sddia_aduana::engine::execution_telemetry_peaje`); módulos `thermodynamic`, `telemetry_execution_ledger` en `engine/mod.rs` |
| La ejecución de refinamiento de AUT-366 (`ceaaf32d…`, 2026-12-31) **no** figura en el ledger diario | `fs_list .SddIA/telemetry/executions/2026-12-31` (34 entradas, ninguna `ceaaf32d…`) |
| La semilla reporta `NOT_FOUND` de `sddia-qa telemetry-execution` para `529c8ea7-b739-4de5-92a8-b68d1ddd4c60` | `item.refined.md` (Fricción). No reinvocado aquí: `sddia-qa` no está en el PATH de `run_check` del MCP |
| Índice: 21 ejecuciones `refine-item` (16 `completed`, 3 `blocked`, 2 `failed`), todas con `workspace_path` relativo | `.SddIA/state/active-executions.json` |
| `529c8ea7…` y `ceaaf32d…` están `completed` | mismo índice |
| Workspace `refine-item` persiste `verdict.json` = `{verdict, open_questions}` **sin** campo `schema`; `brief.json` = `{item_ref, item_type, labels, tracker_ref, updated_at}`; `execution_report.json` con `phases[]` | `.SddIA/workspaces/refine-item/{529c8ea7…,ceaaf32d…}/` |
| `execution-status` solo proyecta diagnóstico si `status` ∈ {`blocked`,`failed`} (L-WHEN de AUT-336) | `SddIA/tools/sddia-qa/src/execution_status.rs` `project_execution_diagnostics` L216–L219 |
| `load_review_verdict` exige `schema == "sddia.agent.review-verdict"` y `blocking_findings` array; el `verdict.json` de refine-item nunca cumple | `execution_status.rs` L181–L201 |
| Consecuencia: para refine-item `completed`, `verdict` = `null`; `open_questions` y `brief` no existen en el payload | `success_payload` L308–L345 |
| DA-2 vigente: `sanitize_value` / `sanitize_owned` + guarda `json_has_absolute_host_paths` | `execution_status.rs` |
| `refine-pbi` / `refine-hu` despachan a `refine_item::process_renamed` (stubs de renombrado) | `engine/mod.rs` L275–L291 |

---

## D2 — Fisuras / tentaciones (triadas)

| ID | Tentación | Clasificación | Resolución |
|----|-----------|---------------|------------|
| L-01 | Relajar L-WHEN de AUT-336 globalmente (proyectar `verdict` en `completed` para todos los procesos) | *Ruptura de contrato vigente* | **L-WHEN-RI** — excepción acotada a `process_name: refine-item`; resto de procesos intactos. |
| L-02 | Añadir `schema` a `verdict.json` de refine-item para que lo acepte `load_review_verdict` | *Contrabando de contrato (ReviewVerdictDto es de PPR)* | **L-SOURCE-RI** — lector propio para la forma `{verdict, open_questions}`; ReviewVerdictDto sin cambios. |
| L-03 | Crear un handler o proceso nuevo para emitir telemetría de refine-item | *Acreción* (la semilla lo veta) | **L-PEAJE** — reutilizar el peaje/ledger existente. |
| L-04 | Volcar `brief.json` completo, `item.md`, `transcript.md` o `agent_stream.ndjson` | *DA-2 / ruido* | **L-MIN** — whitelist mínima de `brief`. |
| L-05 | Backfill retroactivo del ledger para las 21 ejecuciones históricas | *Alcance* | **L-SCOPE** — fuera; métrica sobre ejecuciones cerradas tras el despliegue. |
| L-06 | Extender también a `refine-pbi` / `refine-hu` | *Alcance (stubs de renombrado)* | **L-SCOPE** — fuera. |
| L-07 | Que un fallo de emisión de telemetría convierta un refine exitoso en fallido (o al revés, que se silencie) | *Política nueva no pedida* | **L-PARITY** — misma semántica de fallo que el peaje aplica hoy a los procesos que ya lo emiten. |
| L-08 | Materializar semilla Kaizen en `docs/todos/` | *Provider Linear / jurisdicción KM* | **L-TRACKER** — canal AUT-366; KM solo `agent:cumulo` / `Kaizen_Alert_Required`. |
| L-09 | Fijar conteo mágico de binarios | *Oráculo frágil* | **L-CAPSULE**. |

---

## D3 — Decisiones estabilizadas

| ID | Decisión |
|----|----------|
| **L-MISSION** | (a) Toda ejecución cerrada de `refine-item` deja registro en el ledger diario de telemetría; (b) `sddia-qa execution-status --json --execution-id <ID>` proyecta `verdict`, `open_questions` y metadatos mínimos de `brief` para ejecuciones `refine-item` con workspace materializado. |
| **L-PEAJE** | La emisión reutiliza el peaje existente (`build_peaje_execution_telemetry` / ledger `telemetry_execution_ledger`), con al menos `execution_id`, `tracker_ref`, `status`, `duration_ms` y `llm_usage` cuando haya evidencia de adaptador (AUT-346: sin evidencia → omitir `model`/`provider`). Sin handler ni proceso nuevo. Dedalo decide el punto de enganche (envolver la rama L293–L295 o dentro de `handlers::refine_item::run`). |
| **L-CLOSED** | Se emite para todo cierre terminal de refine-item: `completed`, `blocked` y `failed`. |
| **L-PARITY** | La semántica ante fallo de emisión es la misma que ya aplica el peaje a los demás procesos; no se introduce política nueva. El envelope de `refine-item` (campos y códigos) no cambia salvo lo que esa paridad implique. |
| **L-WHEN-RI** | Para `entry.process_name == "refine-item"` la proyección aplica en **cualquier** estado con workspace legible. Para el resto de procesos, L-WHEN de AUT-336 se mantiene sin cambios. |
| **L-SOURCE-RI** | Fuente: `verdict.json` (forma `{verdict: string, open_questions: string[]}`) y `brief.json` bajo el `workspace_path` relativo de la entrada. Detección por `process_name` del índice, no por inspección de forma. ReviewVerdictDto y `load_review_verdict` quedan intactos. |
| **L-VERDICT-RI** | `verdict` = string no vacío de `verdict.json`; si falta o es inválido → `null`. |
| **L-OQ** | Nueva clave `open_questions`: array de strings sanitizados desde `verdict.json`. Centinela `null` cuando no aplica (otro proceso, sin workspace o `verdict.json` inválido). `[]` es un valor válido (refine sin preguntas). |
| **L-BRIEF** | Nueva clave `brief`: objeto con whitelist `item_ref`, `item_type`, `tracker_ref` (strings sanitizados; los ausentes se omiten). Centinela `null` cuando no aplica. |
| **L-FINDINGS-RI** | `blocked_phase` / `blocking_findings` para refine-item siguen la regla de AUT-336: con `blocked`/`failed` se derivan de las fases; en `completed` → `null` / `[]`. |
| **L-KEYS** | El JSON de éxito incluye siempre `open_questions` y `brief` (con centinela) además de las claves vigentes. |
| **L-ADD** | Proyección aditiva: `entry`, `lifecycle`, `verdict`, `blocked_phase`, `blocking_findings`, `death_reason` conservan su semántica para procesos distintos de refine-item. Regresión `aut290_*`, `aut330_*`, `aut336_*`, `aut345_*` intacta. |
| **L-SCHEMA** | Dedalo decide si `$id` / `schema_version` sube de versión; el manifiesto `io_contracts` de `execution-status` debe coincidir con el `$id` emitido. |
| **L-RO** | `execution-status` sigue siendo solo lectura. |
| **L-DA2** | 0 rutas absolutas de host en la salida; strings proyectados sanitizados con la guarda vigente. |
| **L-MIN** | No volcar `brief.json` completo (`labels`, `updated_at` fuera), ni `item.md`, `item.refined.md`, `transcript.md`, `agent_stream.ndjson`, `refine_output.json`. |
| **L-TEST** | `--lib` con `RUSTFLAGS="-Dwarnings"`: `execute-process` (refine-item emite registro en el ledger en TempDir para `completed` y `failed`); `sddia-qa` (refine-item `completed` con workspace → `verdict`/`open_questions`/`brief`; sin workspace → centinelas; `verdict.json` inválido → centinelas; proceso no refine-item `completed` → sin cambios; DA-2). |
| **L-CAPSULE** | `verify-compiled-capsules`: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; sin número mágico. Barrera P7 verde. |
| **L-SCOPE** | Fuera: backfill histórico del ledger; `refine-pbi` / `refine-hu`; cambios a ReviewVerdictDto; `runtime-proofs-status`; mutar índice o workspaces; semillas en `docs/todos/`. |
| **L-TRACKER** | Canal AUT-366; sin fichero nuevo en `docs/todos/`. |
| **L-GIT** | Git solo vía `skill:git-manager`. |
| **L-STOP** | Esta invocación cierra estabilización; handoff a Dedalo. |

---

## D4 — Criterios de aceptación (contrato de Done)

| ID | Criterio |
|----|----------|
| **AC-1** | Tras una ejecución cerrada de `refine-item`, `sddia-qa telemetry-execution --execution-id <ID> --json` devuelve `success: true` (0 `NOT_FOUND`), con `execution_id`, `tracker_ref`, `status` y `duration_ms`. |
| **AC-2** | `sddia-qa execution-status --json --execution-id <ID>` sobre un refine-item `completed` con workspace materializado devuelve `verdict` string no nulo, `open_questions` array no nulo y `brief` con `item_ref`/`item_type`/`tracker_ref`. |
| **AC-3** | Para refine-item sin workspace o con `verdict.json` inválido: `verdict`, `open_questions` y `brief` = `null`. |
| **AC-4** | Para procesos distintos de refine-item la salida de `execution-status` no cambia (más `open_questions: null` y `brief: null`); tests `aut290_*`, `aut330_*`, `aut336_*`, `aut345_*` verdes. |
| **AC-5** | 0 rutas absolutas de host en la salida (DA-2). |
| **AC-6** | `--lib` verde con `RUSTFLAGS="-Dwarnings"` en `execute-process` y `sddia-qa`. |
| **AC-7** | Cápsulas: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; Barrera P7 verde. |

---

## D5 — Preguntas abiertas

Ninguna bloqueante. La tensión real detectada (la regla L-WHEN de AUT-336 y el filtro por `schema` de ReviewVerdictDto hacen `verdict: null` para refine-item `completed`) queda resuelta por **L-WHEN-RI** / **L-SOURCE-RI** sin tocar el contrato de AUT-336 para otros procesos. Dedalo fija: punto de enganche del peaje, semántica exacta de **L-PARITY** tras localizar dónde lo aplican hoy los demás procesos, y versión del `$id` (**L-SCHEMA**).

Limitación de evidencia: `sddia-qa` no es invocable vía `run_check` del MCP (no está en el PATH), así que el `NOT_FOUND` de `529c8ea7…` se toma de la semilla y se corrobora solo por ausencia de `ceaaf32d…` en el ledger del día.

---

## D6 — Handoff a Dedalo

Entradas: `item.refined.md` (AUT-366), este `clarify.md`, `objectives.md`, `engine/mod.rs` (L164–L430), `execution_telemetry_peaje.rs`, `telemetry_execution_ledger`, `thermodynamic`, `handlers/refine_item/`, `sddia-qa/src/execution_status.rs`, workspaces `refine-item/529c8ea7…` y `refine-item/ceaaf32d…`, custodia AUT-336 (`docs/features/execution-status-ppr-verdict-blocking-findings`).

Restricciones no relajables: reutilizar el peaje; excepción L-WHEN solo para refine-item; ReviewVerdictDto intacto; whitelist `brief`; centinelas `null`; 0 abs host; solo lectura en `execution-status`; sin KM desde Mayeuta/Tekton/Argos; invariante cápsulas sin número mágico.

Continúa en `spec.md` / `plan.md`.

## Ley aplicada

- `features-documentation-pattern` (un `.md` por fase + frontmatter)
- `CONSTITUTION_CORE` — Triaje C/A/B; Verdad Objetiva
- Proceso `feature`; Git vía `skill:git-manager`
- Tracker Linear: sin materializar PBI en `docs/todos/`
