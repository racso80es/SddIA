---
feature_name: pbi-mem2-05-session-close-telemetry
created: "2026-12-20"
updated: "2026-12-20"
process: feature
branch_name: feat/pbi-mem2-05-session-close-telemetry
persist_ref: docs/features/pbi-mem2-05-session-close-telemetry
pbi_ref: AUT-308
document_id: PBI-MEM2-05
uuid: d926d578-7518-463a-ab50-103eec0b532e
execution_id: "37094da9-4201-4e11-841c-00116c44ba00"
refinement_execution_id: "d707e3a2-c697-4d38-ab84-7c884e7b885d"
norm_ref: features-documentation-pattern
status: requisitos-estabilizados
mayeuta_verdict: ok
laudo: session-close-memory-telemetry-envelope-not-ledger
phase: Estabilización de Requisitos
agents: mayeuta
depends_on:
  - AUT-307
---

# Objetivos — pbi-mem2-05-session-close-telemetry

## Misión

Registrar al **cierre del ciclo/sesión** un bloque determinista de uso de memoria (`useful_hit_rate`, `memory_tokens_injected`, `memory_query_duration_ms`, abstención limpia y salud de versiones del contrato de memoria) en el **sobre de cierre** de `sddia-telemetry-rollup`, **sin** ensanchar `ProcessExecutionTelemetryDto` 1.1.0.

**Por qué:** MEM2-04 (AUT-307) ya produce aciertos, tokens inyectados, duración y abstención en las fases de consulta acotada, pero el cierre de sesión (AUT-170 / daily rollup) no materializa ese bloque. Meter las métricas en el ledger de ejecuciones rompería `deny_unknown_fields` y haría que `LedgerFsTelemetrySource` descarte JSON histórico. El sobre de sesión es el destino correcto.

## Punto objetivo

> **O-MEM2-05:** Al cierre de sesión, el rollup emite el bloque de memoria con hit rate útil, tokens inyectados, duración de query, abstención limpia y salud de versiones; el DTO de ejecución 1.1.0 permanece cerrado; el ledger histórico sigue cargando; DOMAIN_BLIND en `sddia-io`; cápsulas saneadas sin conteo mágico.

## Alcance

| Dentro | Fuera |
|--------|-------|
| Bloque en sobre de cierre (`SessionRollupEnvelopeDto` / `rollups/<date>.json`) | Campos nuevos en `ProcessExecutionTelemetryDto` 1.1.0 |
| Métricas: `useful_hit_rate`, `memory_tokens_injected`, `memory_query_duration_ms`, abstención, salud de versiones | Bump de schema del ledger de ejecuciones |
| Consumo de contadores AUT-307 (MEM2-04) | Reabrir consulta acotada / presupuesto / fases MEM2-04 |
| Compat: ledger histórico 1.1.0 deserializa | Tipos dominio software-engineering en `sddia-io` |
| Invariante cápsulas; 0 abs host | Cron / Telegram / Kalma2 como canal nuevo de cierre |
| Extensión del pipeline session-close / daily rollup existente | Selector MEM-02; schemas/poda MEM-03/04; slugs QA AUT-306 |

## Objetivos medibles

| ID | Objetivo | Criterio |
|----|----------|----------|
| **O1** | Bloque de memoria en cierre de sesión | AC-1 |
| **O2** | Ledger DTO 1.1.0 intacto | AC-2 |
| **O3** | Compat histórica del ledger | AC-3 |
| **O4** | DOMAIN_BLIND en `sddia-io` | AC-4 |
| **O5** | Cápsulas saneadas | AC-5 |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1** | El cierre de sesión emite `useful_hit_rate`, `memory_tokens_injected`, `memory_query_duration_ms`, abstención limpia y salud de versiones. |
| **AC-2** | `ProcessExecutionTelemetryDto` conserva `deny_unknown_fields` y la versión 1.1.0. |
| **AC-3** | Un ledger histórico 1.1.0 sigue deserializando en `LedgerFsTelemetrySource`. |
| **AC-4** | El bloque no introduce tipos del dominio software-engineering en `sddia-io`. |
| **AC-5** | `binary_count` igual a `crate_count`, `stale_count` 0, `missing_count` 0, `success` true; prohibido fijar un conteo numérico de binarios. |

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Tracker | **AUT-308** (Linear; canal `.SddIA/state/tracker-outbound/AUT-308.jsonl`) |
| Semilla | **PBI-MEM2-05** refinada (`refine-item` `d707e3a2-…`, verdict `refined`) |
| Dependencia | **AUT-307** / MEM2-04 — `validacion.md` global APTO (productor de contadores) |
| Hueco vivo | Sobre de sesión sin bloque de memoria; ledger 1.1.0 cerrado con `deny_unknown_fields` |
| Anclaje FS | `SessionRollupEnvelopeDto` ≠ `ProcessExecutionTelemetryDto`; CLI `telemetry-session-close` (AUT-170) |
| Baseline DoR | `003a55c3` |
| Clarificaciones | `clarify.md` (laudos L-*; veredicto **ok**) |
| Continuidad | Dedalo: `spec.md` / `plan.md` |
| `execution_id` | `37094da9-4201-4e11-841c-00116c44ba00` |

## No objetivos

- Ensanchar o versionar `ProcessExecutionTelemetryDto` más allá de 1.1.0.
- Reabrir el diseño de consulta acotada (MEM2-04 / AUT-307).
- Introducir tipos del dominio software-engineering en `sddia-io`.
- Nuevos canales de cierre (cron, Telegram, Kalma2).
- Selector genómico, schemas Sustrato B o poda (MEM-02…04); slugs QA AUT-306.
- Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos.

## Dependencias

- **AUT-307** (PBI-MEM2-04) — `validacion.md` global APTO; productor de aciertos, tokens, duración y abstención.
- SSOT: `execution_telemetry_contracts.rs`, `daily_rollup_fs.rs`, `ledger_fs.rs`, pipeline AUT-170 session-close.
- Norma `features-documentation-pattern`.
- Clarificaciones canónicas: `clarify.md`.

## Ley aplicada

- Norma `features-documentation-pattern` (un `.md` por fase + frontmatter)
- Proceso `feature`; Git exclusivamente vía `skill:git-manager`
- Jerarquía: Acción → Agente → Skill → Tools
- Tracker Linear: cierre documental sin fichero nuevo en `docs/todos/`
- Clarificaciones canónicas: `clarify.md`
