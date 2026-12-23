---
feature_name: execution-status-ppr-verdict-blocking-findings
created: "2026-12-23"
updated: "2026-12-23"
process: feature
purpose: Estabilización Mayeuta — PBI-CORE-QA-PPR-BLOCKING-FINDINGS proyectar verdict, blocked_phase y blocking_findings en execution-status sin contrabando de sustrato
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/execution-status-ppr-verdict-blocking-findings
persist_ref: docs/features/execution-status-ppr-verdict-blocking-findings
pbi_ref: AUT-336
document_id: PBI-CORE-QA-PPR-BLOCKING-FINDINGS
execution_id: "11980d40-d770-4e6f-9fe2-7b04f4035b53"
refinement_execution_id: "2c196db6-26f5-4753-8f16-a29b27108877"
norm_ref: features-documentation-pattern
mayeuta_verdict: ok
laudo: execution-status-ppr-verdict-blocking-findings-additive-da2
open_decisions: 0
depends_on:
  - AUT-335
---

# Clarificación — execution-status-ppr-verdict-blocking-findings

Transcript Mayeuta (2026-12-23). Fase **Estabilización de Requisitos** del proceso `feature`.
Semilla refinada: **PBI-CORE-QA-PPR-BLOCKING-FINDINGS** / tracker **AUT-336** (`refine-item` `2c196db6-26f5-4753-8f16-a29b27108877`, verdict `refined`, `open_questions: []`).
Provider Linear: sin copia nueva bajo `docs/todos/`. Canal leído: `.SddIA/state/tracker-outbound/AUT-336.jsonl`.
Baseline DoR semilla: `12a1af3a`. Anclaje vivo: `main` / `origin/main` / HEAD de rama `f43028b047c1b5abcadaba25088c9cd3125da416` (workspace-init recreó `feat/execution-status-ppr-verdict-blocking-findings` desde `main`; hueco reconfirmado en árbol vivo).
Esta parada: `clarify.md` + `objectives.md`; diseño Dedalo después.

---

## D0 — Apertura formal

| Pregunta | Decisión |
|----------|----------|
| Proceso | `feature` |
| `feature_name` | `execution-status-ppr-verdict-blocking-findings` |
| Rama | `feat/execution-status-ppr-verdict-blocking-findings` |
| `persist_ref` | `docs/features/execution-status-ppr-verdict-blocking-findings` |
| `document_id` | `PBI-CORE-QA-PPR-BLOCKING-FINDINGS` |
| Tracker | **AUT-336** (Linear) |
| `execution_id` | `11980d40-d770-4e6f-9fe2-7b04f4035b53` |
| Refine previo | `2c196db6-26f5-4753-8f16-a29b27108877` — DoR feature cerrado |
| Dependencias | **AUT-335** — PPRs `cli-detach` / residual indexados en `active-executions.json` con `workspace_path` y estado `blocked`/`failed`; Argos **APTO** (`docs/fixes/aut-335/validacion.md`); merge observado (tracker `accept-pr` 2026-12-23) |
| Stop planning | esta parada: `clarify.md` + `objectives.md`; diseño Dedalo después |

**Peaje:** un `persist_ref`, un PR.

---

## D1 — Estado actual (Filtro A, no narrativa)

| Hecho | Evidencia |
|-------|-----------|
| `execution-status --json --execution-id <ID>` emite `schema_version`, `success`, `execution_id`, `entry` sanitizado, `lifecycle` y `output_schema.$id` = `sddia.qa.execution-status.output/1.0.0`; **sin** `verdict`, `blocked_phase` ni `blocking_findings` | `SddIA/tools/sddia-qa/src/execution_status.rs` (payload L105–L119); invocación viva MCP `sddia-qa execution-status --json --execution-id 007d8393-a74b-43f0-85e0-ed771efcd3cd` |
| PPR bloqueado vivo indexado: `process_name: pull-request-review`, `status: blocked`, `workspace_path` relativo, `lifecycle.resumable: true` | Índice `.SddIA/state/active-executions.json`; misma invocación viva (stdout JSON, 0 abs host) |
| Workspace de ese PPR: **solo** `execution_report.json`; **sin** `verdict.json` | `fs_list` `.SddIA/workspaces/pull-request-review/007d8393-a74b-43f0-85e0-ed771efcd3cd` |
| Fase bloqueada en el reporte: `phase_name: Pre-check CI remoto`, `status: blocked`, `friction_id: remote_ci_checks_pending`; fases posteriores `skipped` con `reason: remote_ci_precheck_blocked` | `execution_report.json` de ese workspace |
| Cuando F5 corre, `verdict.json` es ReviewVerdictDto (`schema: sddia.agent.review-verdict`) con `verdict` y `blocking_findings` | `SddIA/contracts/sddia.agent.review-verdict.schema.json`; ejemplos `ffe0def6…/verdict.json`, `0071dfff…/verdict.json` |
| PPR también persiste `execution_report.json` con `phases[]` (`phase_name`, `status`) | `ffe0def6-52f5-4813-903c-86d02912bbec/execution_report.json` |
| `runtime-proofs-status` expone `verdict` solo desde `qa-attestation/1.0` (aprobación) | `SddIA/tools/sddia-qa/src/runtime_proofs_status.rs` (`attestation_item` proyecta `verdict` del attestation) |
| DA-2 vigente: `sanitize_value` sobre `entry` + guarda `json_has_absolute_host_paths` sobre el JSON emitido | `execution_status.rs`; `runtime_concurrency_status::sanitize_value` |
| CLI registrado: `usage()` y `match cmd` de `execution-status` | `SddIA/tools/sddia-qa/src/main.rs`; `lib.rs` `pub mod execution_status` |
| Lifecycle `blocked` ya alineado (AUT-330): `resumable: true`, `is_terminal: false`, `cancellable: false` | tests `aut330_*` en `execution_status.rs`; stdout vivo del PPR `007d8393…` |
| Dependencia AUT-335 cerrada | `docs/fixes/aut-335/validacion.md` global **APTO**; canal AUT-335 incluye `accept-pr` |
| Semilla canónica | `.SddIA/workspaces/refine-item/2c196db6-26f5-4753-8f16-a29b27108877/item.refined.md` |

---

## D2 — Fisuras / tentaciones (triadas)

| ID | Tentación | Clasificación | Resolución |
|----|-----------|---------------|------------|
| L-01 | Diagnosticar el PPR leyendo `.SddIA/workspaces/…/detached.log` o el workspace a mano | *CONTRABANDO_SUSTRATO* | **L-PRIM** — una llamada `sddia-qa execution-status --json --execution-id <ID>` basta; el operador no lee sustrato. |
| L-02 | Sustituir el hueco por `runtime-proofs-status` | *Eje distinto / attestation post-aprobación* | **L-PROOFS** — fuera de alcance; `runtime-proofs-status` permanece intacto. |
| L-03 | Leer solo `verdict.json` | *Hueco pre-F5* | **L-SOURCE** — el PPR bloqueado vivo no tiene DTO; la fuente es el reporte estructurado de fases bajo `workspace_path`; el DTO se usa cuando existe. |
| L-04 | Emitir `[]` en `blocking_findings` cuando el reporte trae `friction_id`/`reason` y no hay DTO | *Diagnóstico incompleto vs métrica 100 %* | **L-FINDINGS** — proyectar hallazgos estructurados de la fase bloqueada/fallida; `[]` solo si el campo no aplica o no hay hallazgo. |
| L-05 | Romper consumidores quitando `entry`/`lifecycle` o cambiando flags AUT-330 | *Contrato vigente* | **L-ADD** — proyección aditiva; payload actual intacto. |
| L-06 | Volcar `execution_report` / `body_markdown` / `remote_ci_checks` / rutas absolutas | *DA-2 / contrabando / ruido* | **L-DA2** + **L-MIN** — solo los tres campos pedidos, sanitizados; 0 abs host; 0 volcado del reporte. |
| L-07 | Proyectar también en `running`/`completed` “por simetría” | *Alcance* | **L-WHEN** — proyección de diagnóstico cuando `status` ∈ {`blocked`,`failed`}; en otros estados los tres campos no aplican (`null` / `[]`). |
| L-08 | Materializar PBI en `docs/todos/` | *Provider Linear* | **L-TRACKER** — `pbi_ref: AUT-336`; KM solo `agent:cumulo` / `Kaizen_Alert_Required`. |
| L-09 | Fijar conteo mágico de binarios | *Oráculo frágil* | **L-CAPSULE** — `binary_count == crate_count`, `stale/missing: 0`, `success: true`. |
| L-10 | Reabrir indexación AUT-335 o mutar el índice desde `execution-status` | *Acreción / mutación* | **L-RO** — solo lectura; AUT-335 se consume (lookup + `workspace_path`). |

---

## D3 — Decisiones estabilizadas

| ID | Decisión |
|----|----------|
| **L-MISSION** | Extender `sddia-qa execution-status --json --execution-id <ID>` para diagnosticar un `pull-request-review` (y cualquier ejecución indexada) en `blocked` o `failed` **sin** lectura manual de `.SddIA/` ni `detached.log`. |
| **L-CMD** | Superficie canónica inalterada: `execution-status --json --execution-id <ID>`. Sin subcomando nuevo. |
| **L-WHEN** | La proyección de diagnóstico aplica cuando `entry.status` es `blocked` o `failed`. Si no hay reporte estructurado o el campo no aplica: `verdict` y `blocked_phase` = `null`; `blocking_findings` = `[]`. En estados distintos de `blocked`/`failed`, los tres campos no aplican (mismos centinelas). |
| **L-KEYS** | El JSON de éxito incluye siempre las claves `verdict`, `blocked_phase` y `blocking_findings` (centinelas cuando no aplican), junto a `entry`, `lifecycle` y el resto de campos vigentes. |
| **L-ADD** | Proyección **aditiva**. Conservar `entry`, `lifecycle` y campos vigentes. No alterar flags `lifecycle` (incl. AUT-330). |
| **L-SOURCE** | Fuente autorizada: reporte estructurado de fases bajo el `workspace_path` **relativo** de la entrada (`execution_report.json` con `phases[]` en PPR; `phase_reports.json` cuando el proceso lo persiste). Si existe `verdict.json` ReviewVerdictDto, `verdict` y `blocking_findings` se toman de ese DTO. Dedalo fija el orden de lectura; **prohibido** `detached.log`. |
| **L-PHASE** | `blocked_phase` = `phase_name` (o `phase_id` si no hay nombre) de la fase con `status` `blocked` o `failed` en el reporte estructurado. |
| **L-VERDICT** | `verdict` = campo `verdict` del ReviewVerdictDto cuando el DTO existe; si no existe, `null` (el DTO no aplica). |
| **L-FINDINGS** | Si el DTO existe: `blocking_findings` = array del DTO (sanitizado). Si no existe: proyectar hallazgos **estructurados** de la fase bloqueada/fallida presentes en el reporte (`friction_id`, `reason`, `message` u homólogos ya persistidos). `[]` solo si no hay hallazgo aplicable. Dedalo fija el mapeo exacto sin inventar telemetría. |
| **L-PPR** | Caso rector: `process_name: pull-request-review`. La misma regla aplica a cualquier ejecución indexada `blocked`/`failed` con reporte estructurado. |
| **L-RO** | Solo lectura: 0 mutaciones de índice, workspace, Git o `.SddIA/`. |
| **L-DA2** | 0 rutas absolutas de host en el JSON de salida; sanitizar strings proyectados con la guarda DA-2 vigente. |
| **L-MIN** | No volcar el reporte completo, ni `body_markdown`, ni listas `remote_ci_checks`. |
| **L-SCHEMA** | Dedalo decide si el `$id` / `schema_version` permanece `1.0.0` (aditivo) o sube de versión; en ambos casos el manifiesto `io_contracts` de `execution-status` debe coincidir con el `$id` emitido. |
| **L-TEST** | Cobertura `--lib` en `sddia-qa` (TempDir): PPR `blocked` con DTO; PPR `blocked` **sin** DTO y con `execution_report.json` (caso vivo `007d8393…`); `failed`; sin reporte → centinelas; estado no aplicable → centinelas; DA-2; regresión `aut290_*` / `aut330_*`. |
| **L-CAPSULE** | Post-forja: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; prohibido conteo numérico mágico de binarios. |
| **L-DEP** | Prerrequisito **AUT-335** APTO: PPR indexado con `workspace_path` y estado `blocked`/`failed`. |
| **L-SCOPE** | Fuera: `runtime-proofs-status`; reabrir AUT-335; mutar PPR/`accept-pr`; `runtime-concurrency-status`; semillas Kaizen en `docs/todos/`. |
| **L-TRACKER** | Canal **AUT-336**; sin fichero nuevo en `docs/todos/`. |
| **L-GIT** | Git solo vía `skill:git-manager`. |
| **L-STOP** | Esta invocación cierra estabilización; handoff a Dedalo (`spec` / `plan`). |

---

## D4 — Criterios de aceptación (contrato de Done)

| ID | Criterio |
|----|----------|
| **AC-1** | `sddia-qa execution-status --json --execution-id <ID>` sobre una ejecución `blocked` o `failed` con reporte estructurado en `workspace_path` incluye `verdict`, `blocked_phase` y `blocking_findings` además de `entry` y `lifecycle`. |
| **AC-2** | Si no hay reporte estructurado o el campo no aplica, `verdict` y `blocked_phase` son `null` y `blocking_findings` es `[]`. |
| **AC-3** | El JSON de salida tiene 0 rutas absolutas de host (DA-2). |
| **AC-4** | Diagnosticar un PPR `blocked`/`failed` no requiere lectura manual de `.SddIA/workspaces/` ni de `detached.log` (`CONTRABANDO_SUSTRATO = 0`). |
| **AC-5** | Tests `--lib` de `sddia-qa` cubren proyección de `verdict` / `blocked_phase` / `blocking_findings` (con y sin `verdict.json`) e invariante 0 DA-2; regresión `aut290_*` / `aut330_*` intacta. |
| **AC-6** | Cápsulas: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; prohibido fijar conteo numérico de binarios. |

Oráculos mecánicos (para Dedalo/plan, no implementación aquí): tests `--lib` TempDir; `sddia-qa execution-status --json --execution-id` sobre fixture; `json_has_absolute_host_paths`; `capabilities-manifest --json` si cambia `$id`; `verify-compiled-capsules --json`; suite DCC cuando aplique.

---

## D5 — Preguntas abiertas

Ninguna. DoR feature cerrado en refine-item (`open_questions: []`). Filtro A confirma anclaje: hueco vivo en `execution_status.rs`; PPR `007d8393…` indexado `blocked` con solo `execution_report.json`; DTO presente solo tras F5. El orden exacto de lectura DTO vs reporte, el `$id` de schema y el mapeo de `friction_id`/`reason`/`message` a `blocking_findings` los fija Dedalo respetando **L-SOURCE** / **L-PHASE** / **L-VERDICT** / **L-FINDINGS** / **L-DA2** / **L-MIN** / **L-SCHEMA**.

---

## D6 — Handoff a Dedalo

Entradas: semilla `item.refined.md` (PBI-CORE-QA-PPR-BLOCKING-FINDINGS), este `clarify.md`, `objectives.md`, `execution_status.rs`, `runtime_proofs_status.rs` (contraste), `runtime_concurrency_status.rs` (`sanitize_value`), `execution_registry.rs` (`lookup_active_execution`), `sddia.agent.review-verdict.schema.json`, workspace PPR `007d8393-a74b-43f0-85e0-ed771efcd3cd` (`execution_report.json` sin DTO), custodia AUT-335.

Restricciones no relajables: superficie `execution-status --json --execution-id`; proyección aditiva; fuente = reporte estructurado ± DTO; centinelas `null`/`[]`; 0 `detached.log`; 0 abs host; solo lectura; sin KM desde Mayeuta/Tekton/Argos; sin materializar `docs/todos/`; invariante cápsulas sin número mágico.

Continúa en `spec.md` / `plan.md`.

## Ley aplicada

- `features-documentation-pattern` (un `.md` por fase + frontmatter)
- `CONSTITUTION_CORE` — Triaje C/A/B; Verdad Objetiva
- Proceso `feature`; Git vía `skill:git-manager`
- Tracker Linear: sin materializar PBI en `docs/todos/`
