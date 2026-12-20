---

feature_name: pbi-mem2-05-session-close-telemetry
created: "2026-12-20"
updated: "2026-12-20"
process: feature
purpose: Estabilización Mayeuta — PBI-MEM2-05 telemetría determinista de memoria al cierre de sesión sin ensanchar ProcessExecutionTelemetryDto 1.1.0
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/pbi-mem2-05-session-close-telemetry
persist_ref: docs/features/pbi-mem2-05-session-close-telemetry
pbi_ref: AUT-308
document_id: PBI-MEM2-05
uuid: d926d578-7518-463a-ab50-103eec0b532e
refinement_execution_id: "d707e3a2-c697-4d38-ab84-7c884e7b885d"
norm_ref: features-documentation-pattern
mayeuta_verdict: ok
laudo: session-close-memory-telemetry-envelope-not-ledger
open_decisions: 0
depends_on:
  - AUT-307
execution_id: "a9297f9b-fdc7-43a3-a4a7-6f5e10f28694"
---
# Clarificación — pbi-mem2-05-session-close-telemetry

Transcript Mayeuta (2026-12-20). Fase **Estabilización de Requisitos** del proceso `feature`.
Semilla refinada: **PBI-MEM2-05** / tracker **AUT-308** (`refine-item` `d707e3a2-c697-4d38-ab84-7c884e7b885d`, verdict `refined`, `open_questions: []`).
Dependencia: **AUT-307** / **PBI-MEM2-04** (`bounded-agent-memory-query`, `validacion.md` global APTO; productor de aciertos, tokens inyectados, duración y abstención).
Provider Linear: sin copia nueva bajo `docs/todos/`. Canal leído: `.SddIA/state/tracker-outbound/AUT-308.jsonl`.
Baseline DoR: `003a55c3`.
Esta parada: `clarify.md` + `objectives.md`; diseño Dedalo después.

---

## D0 — Apertura formal

| Pregunta | Decisión |
|----------|----------|
| Proceso | `feature` |
| `feature_name` | `pbi-mem2-05-session-close-telemetry` |
| Rama | `feat/pbi-mem2-05-session-close-telemetry` |
| `persist_ref` | `docs/features/pbi-mem2-05-session-close-telemetry` |
| `document_id` | `PBI-MEM2-05` |
| Tracker | **AUT-308** (Linear) |
| `execution_id` | `37094da9-4201-4e11-841c-00116c44ba00` |
| Refine previo | `d707e3a2-c697-4d38-ab84-7c884e7b885d` — DoR feature cerrado |
| Dependencia | **AUT-307** (consulta acotada / contadores de memoria) — `validacion.md` global APTO |
| Stop planning | esta parada: estabilización; Dedalo produce `spec.md` / `plan.md` |

**Toll:** un `persist_ref`, un PR.

---

## D1 — Estado actual (Filtro A, no narrativa)

| Hecho | Evidencia |
|-------|-----------|
| `ProcessExecutionTelemetryDto` lleva `serde(deny_unknown_fields)`, `SCHEMA_VERSION` **1.1.0**; campos terminan en `phases`, `friction_codes`, `llm_usage` — **no** incluye métricas de memoria | `SddIA/sddia-io/src/execution_telemetry_contracts.rs` (struct + test `schema_version_is_v110`) |
| `LedgerFsTelemetrySource::load_executions` deserializa solo a ese DTO; JSON que no parsea se **descarta** (skip) | `SddIA/engine/sddia-telemetry-rollup/src/adapters/ledger_fs.rs` |
| `SessionRollupEnvelopeDto` es el sobre de cierre de sesión (`session_id`, `since_utc`, `closed_at_utc`, `report`) — distinto del ledger histórico | `SddIA/engine/sddia-telemetry-rollup/src/adapters/daily_rollup_fs.rs` |
| CLI canónica de cierre ya existe: `sddia-qa telemetry-session-close` (AUT-170) | `docs/features/aut-170-telemetry-session-close-cli/` |
| Contadores de consulta acotada viven en el camino MEM2-04 (Mayeuta/Dédalo/Argos; Tekton sin query) | `docs/features/bounded-agent-memory-query/` — ACs APTO |
| Canal tracker | `.SddIA/state/tracker-outbound/AUT-308.jsonl` (refine-item + lifecycle feature) |
| Semilla canónica | `.SddIA/workspaces/refine-item/d707e3a2-c697-4d38-ab84-7c884e7b885d/item.refined.md` |

---

## D2 — Fisuras / tentaciones (triadas)

| ID | Tentación | Clasificación | Resolución |
|----|-----------|---------------|------------|
| L-01 | Meter `useful_hit_rate` / tokens / duración en `ProcessExecutionTelemetryDto` | *Rompe ledger histórico* | **L-LEDGER-CLOSED** — DTO 1.1.0 permanece cerrado; el bloque va al sobre de cierre. |
| L-02 | Versionar/bump el ledger a 1.2.0 “porque es telemetría” | *Acreción / compat* | **L-NO-BUMP** — no bump de `ProcessExecutionTelemetryDto`; ledger legado debe seguir cargando. |
| L-03 | Meter tipos del dominio software-engineering en `sddia-io` | *DOMAIN_BLIND roto* | **L-DOMAIN-BLIND** — nombres/DTO del bloque ciegos al dominio SE. |
| L-04 | Inventar contadores en cierre sin consumir MEM2-04 | *Oráculo sintético* | **L-SOURCE** — contadores salen de la consulta acotada AUT-307. |
| L-05 | Reabrir diseño de query / presupuesto / fases MEM2-04 | *Acreción* | **L-SCOPE** — consumir productor; no reabrir Mayeuta/Dédalo/Argos/Tekton de MEM2-04. |
| L-06 | Cron / Telegram / Kalma2 como canal de cierre | *Alcance* | **L-CHANNEL** — sobre de `sddia-telemetry-rollup` + CLI session-close existente; sin nuevos canales. |
| L-07 | Conteos mágicos de binarios en ACs/docs | *Oráculo frágil* | **L-CAPSULE** — `binary_count == crate_count`, stale/missing 0, `success: true`. |
| L-08 | Rutas absolutas de host en payload/evidencia | *DA-2* | **L-DA2** — 0 abs host. |
| L-09 | Materializar PBI en `docs/todos/` | *Provider Linear* | **L-TRACKER** — `pbi_ref: AUT-308`; KM solo `agent:cumulo` / `Kaizen_Alert_Required`. |

---

## D3 — Decisiones estabilizadas

| ID | Decisión |
|----|----------|
| **L-MISSION** | Al cierre de ciclo/sesión, registrar un bloque determinista de uso de memoria (hit rate útil, tokens inyectados, duración de query, abstención limpia, salud de versiones del contrato de memoria) en el **sobre de cierre** de `sddia-telemetry-rollup`. |
| **L-ENVELOPE** | El bloque nuevo viaja en el sobre de cierre (`SessionRollupEnvelopeDto` / `rollups/<date>.json`), no en el ledger de ejecuciones. Forma exacta del campo (hermano de `report` vs anidado) la fija Dedalo sin mover el destino fuera del sobre. |
| **L-METRICS** | El bloque declara, como mínimo: `useful_hit_rate`, `memory_tokens_injected`, `memory_query_duration_ms`, señal de **abstención limpia**, y **salud de versiones** del contrato de memoria; nombres `DOMAIN_BLIND`. |
| **L-LEDGER-CLOSED** | `ProcessExecutionTelemetryDto` conserva `deny_unknown_fields` y versión **1.1.0**; sin campos nuevos de memoria. |
| **L-COMPAT** | Un ledger histórico 1.1.0 sigue deserializando en `LedgerFsTelemetrySource::load_executions` (sin skip por campos desconocidos inventados en este PBI). |
| **L-SOURCE** | Contadores / abstención salen del productor PBI-MEM2-04 (**AUT-307**); este PBI no reimplementa la consulta acotada. |
| **L-DOMAIN-BLIND** | El bloque no introduce tipos del dominio software-engineering en `sddia-io`. |
| **L-CHANNEL** | Superficie de cierre: pipeline de session-close / daily rollup existente; fuera: cron, Telegram, Kalma2 como canal nuevo. |
| **L-CAPSULE** | Post-forja: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; prohibido conteo numérico mágico de binarios. |
| **L-DA2** | 0 rutas absolutas de host en bloque / evidencia. |
| **L-SCOPE** | Fuera: ensanchar ledger 1.1.0; bump de schema del DTO de ejecución; reabrir MEM2-04; selector/schemas/poda MEM-02…04; slugs QA AUT-306. |
| **L-TRACKER** | Canal **AUT-308**; sin fichero nuevo en `docs/todos/`. |
| **L-GIT** | Git solo vía `skill:git-manager`. |
| **L-STOP** | Esta invocación cierra estabilización; handoff a Dedalo (`spec` / `plan`). |

---

## D4 — Criterios de aceptación (contrato de Done)

| ID | Criterio |
|----|----------|
| **AC-1** | El cierre de sesión emite `useful_hit_rate`, `memory_tokens_injected`, `memory_query_duration_ms`, abstención limpia y salud de versiones. |
| **AC-2** | `ProcessExecutionTelemetryDto` conserva `deny_unknown_fields` y la versión 1.1.0. |
| **AC-3** | Un ledger histórico 1.1.0 sigue deserializando en `LedgerFsTelemetrySource`. |
| **AC-4** | El bloque no introduce tipos del dominio software-engineering en `sddia-io`. |
| **AC-5** | Cierre de cápsulas: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; prohibido fijar un conteo numérico de binarios. |

Oráculos mecánicos (para Dedalo/plan, no implementación aquí): test de envelope/session-close con bloque presente; assert de rechazo/compat del DTO 1.1.0 (`deny_unknown_fields` + roundtrip ledger); gate estático/DOMAIN_BLIND sobre `sddia-io`; `verify-compiled-capsules` / KA-TOR-01; suite DCC cuando aplique.

---

## D5 — Preguntas abiertas

Ninguna. DoR feature ya cerrado en refine-item; Filtro A confirma anclaje (ledger cerrado 1.1.0; envelope de sesión distinto; CLI session-close; productor AUT-307 APTO). Forma exacta del campo en el sobre, schema tipado de abstención/salud de versiones y punto de agregación desde contadores MEM2-04 los fija Dedalo respetando **L-ENVELOPE** / **L-METRICS** / **L-LEDGER-CLOSED** / **L-SOURCE** / **L-DOMAIN-BLIND**.

---

## D6 — Handoff a Dedalo

Entradas: semilla `item.refined.md` (PBI-MEM2-05), este `clarify.md`, `objectives.md`, `execution_telemetry_contracts.rs`, `daily_rollup_fs.rs`, `ledger_fs.rs`, custodia AUT-307 (`bounded-agent-memory-query`), AUT-170 (CLI session-close).

Restricciones no relajables: bloque en sobre de cierre; ledger 1.1.0 intacto; compat histórica; DOMAIN_BLIND; contadores desde AUT-307; invariante cápsulas; 0 abs host; sin KM desde Mayeuta/Tekton/Argos; sin materializar `docs/todos/`.

Continúa en `spec.md` / `plan.md`.

## Ley aplicada

- `features-documentation-pattern` (un `.md` por fase + frontmatter)
- `CONSTITUTION_CORE` — Triaje C/A/B; Verdad Objetiva
- Proceso `feature`; Git vía `skill:git-manager`
- Tracker Linear: sin materializar PBI en `docs/todos/`
