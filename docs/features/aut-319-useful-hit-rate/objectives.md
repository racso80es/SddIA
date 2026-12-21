---
feature_name: aut-319-useful-hit-rate
created: "2026-12-21"
updated: "2026-12-21"
process: feature
branch_name: feat/aut-319-useful-hit-rate
persist_ref: docs/features/aut-319-useful-hit-rate
pbi_ref: AUT-319
execution_id: "e2adf332-a968-4713-a061-4b23ee6ec208"
refinement_execution_id: "0da3f824-0616-42fa-a687-4734e3412507"
norm_ref: features-documentation-pattern
status: requisitos-estabilizados
mayeuta_verdict: ok
laudo: aut-319-useful-hit-rate-vs-injection-rate
phase: Estabilización de Requisitos
agents: mayeuta
baseline_sha: b912b51b
depends_on: []
traces:
  - AUT-307
  - AUT-308
---

# Objetivos — aut-319-useful-hit-rate

## Misión

Exponer **`injection_rate`** (`inject_count / query_attempts`) en `SessionMemoryUsageDto` y recalcular **`useful_hit_rate`** como tasa de utilidad **real**: solo cuenta inyecciones con **cruce determinista (0-LLM)** positivo entre anclas de átomos inyectados y ficheros/artefactos tocados o citados en la ejecución; sin cruce positivo → **`0.0`** (sin `null`, sin asumir `1.0` por mera inyección).

**Por qué:** tras AUT-307/AUT-308 el sobre de sesión ya agrega muestras de memoria, pero `aggregate_memory_samples` iguala `useful_hit_rate` a la tasa bruta de inyección. En el cierre `2026-12-Q` eso produjo `useful_hit_rate: 1.0` (9/9 inject, 0 abstenciones), falseando la métrica de utilidad del Laboratorio (§8.1.1).

## Punto objetivo

> **O-AUT-319:** El rollup de sesión distingue empíricamente `injection_rate` de `useful_hit_rate`; la utilidad exige cruce positivo verificado y falla a `0.0`; tests `--lib` cubren útil / ruido / abstención limpia; DA-2 y KA-TOR-01 se mantienen.

## Alcance

| Dentro | Fuera |
|--------|-------|
| Campo `injection_rate` en `SessionMemoryUsageDto` + retrocompat de lectura | `null` en wire de `useful_hit_rate` |
| Recálculo de `useful_hit_rate` con cruce determinista de evidencia | Asumir utilidad = 1.0 por sola inyección |
| Enriquecer muestras / join de evidencia si hace falta para el cruce | Ensanchar `ProcessExecutionTelemetryDto` 1.1.0 |
| Tests `--lib` (útil / ruido / abstención limpia) | Reabrir presupuesto/fases de consulta AUT-307 |
| 0 abs host; invariante cápsulas post-forja | Selector/schemas/poda MEM-02…04; slugs QA AUT-306 |
| Consumo del canal `memory-queries` + agregación del sobre | Materializar PBI en `docs/todos/` |

## Objetivos medibles

| ID | Objetivo | Criterio |
|----|----------|----------|
| **O1** | `injection_rate` explícito + lectura histórica | AC-1 |
| **O2** | `useful_hit_rate` real fail-closed | AC-2 |
| **O3** | Oráculo `--lib` distingue tasas | AC-3 |
| **O4** | Sin `1.0` sin cruce positivo | AC-4 |
| **O5** | DA-2 + cápsulas saneadas | AC-5 |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1** | `SessionMemoryUsageDto` expone `injection_rate` = `inject_count / query_attempts` (0.0 si `query_attempts == 0`) y un rollup histórico sin el campo sigue deserializando. |
| **AC-2** | `useful_hit_rate` solo cuenta inyecciones con cruce positivo verificado (mismo denominador `query_attempts`); sin cruce positivo → `0.0` (tipo `f64`, sin `null`). |
| **AC-3** | Tests `--lib` de `aggregate_memory_samples` (u oráculo equivalente) cubren: inyección útil, inyección no utilizada (ruido) y abstención limpia, distinguiendo empíricamente `injection_rate` de `useful_hit_rate`. |
| **AC-4** | Ningún rollup diario de prueba/oráculo reporta `useful_hit_rate: 1.0` sin cruce positivo verificado contra evidencia de ejecución. |
| **AC-5** | 0 rutas absolutas de host (DA-2); `binary_count` igual a `crate_count`, `stale_count` 0, `missing_count` 0, `success` true; prohibido fijar un conteo numérico de binarios. |

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Tracker | **AUT-319** (Linear; canal `.SddIA/state/tracker-outbound/AUT-319.jsonl`) |
| Semilla | Kaizen refinada (`refine-item` `0da3f824-…`, verdict `refined`) |
| Trazas | **AUT-307** / **AUT-308** — ambas `validacion.md` global APTO |
| Hueco vivo | `useful_hit_rate = inject_count / query_attempts`; sin `injection_rate`; muestras sin anclas de átomo para cruce |
| Superficie locked | `memory_usage.rs` (`SessionMemoryUsageDto`, `aggregate_memory_samples`); productor/agregación sesión en `telemetry_reactive.rs`; canal `memory_queries_fs.rs` |
| Baseline DoR | `b912b51b` |
| Clarificaciones | `clarify.md` (laudos L-*; veredicto **ok**) |
| Continuidad | Dedalo: `spec.md` / `plan.md` |
| `execution_id` | `e2adf332-a968-4713-a061-4b23ee6ec208` |

## No objetivos

- Introducir `null` en `useful_hit_rate` o romper el contrato `f64` del sobre.
- Ensanchar o versionar `ProcessExecutionTelemetryDto` más allá de 1.1.0.
- Reabrir el diseño de consulta acotada (AUT-307) o el sobre MEM2-05 más allá del cruce/agregación.
- Scoring LLM de «utilidad».
- Selector genómico, schemas Sustrato B o poda (MEM-02…04); slugs QA AUT-306.
- Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos.

## Dependencias

- Trazas (no `depends_on` de semilla): **AUT-307** (muestras / consulta acotada) y **AUT-308** (bloque `memory_usage` en sobre) — ambas APTO.
- SSOT: `memory_usage.rs`, `memory_queries_fs.rs`, `telemetry_reactive.rs` (`materialize_telemetry_session_rollup`).
- Norma `features-documentation-pattern`.
- Clarificaciones canónicas: `clarify.md`.

## Ley aplicada

- Norma `features-documentation-pattern` (un `.md` por fase + frontmatter)
- Proceso `feature`; Git exclusivamente vía `skill:git-manager`
- Jerarquía: Acción → Agente → Skill → Tools
- Tracker Linear: cierre documental sin fichero nuevo en `docs/todos/`
- Clarificaciones canónicas: `clarify.md`
