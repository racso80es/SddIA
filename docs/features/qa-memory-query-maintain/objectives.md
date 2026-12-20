---
feature_name: qa-memory-query-maintain
created: "2026-12-20"
updated: "2026-12-20"
process: feature
branch_name: feat/qa-memory-query-maintain
persist_ref: docs/features/qa-memory-query-maintain
pbi_ref: AUT-306
document_id: PBI-MEM2-02
uuid: 4e43587c-6f7b-4427-8bc1-613b7ddb383c
execution_id: "8f09d2be-8fe6-407f-9019-f7619ad54a4f"
refinement_execution_id: "80936b48-fec9-4b2d-8969-2882cf8310a8"
norm_ref: features-documentation-pattern
status: requisitos-estabilizados
mayeuta_verdict: ok
laudo: qa-memory-query-maintain-di-delegate-no-lancedb
phase: Estabilización de Requisitos
agents: mayeuta
depends_on:
  - AUT-303
  - AUT-304
---

# Objetivos — qa-memory-query-maintain

## Misión

Exponer en Canal 1 las primitivas **`sddia-qa memory-query --json`** y **`sddia-qa memory-maintain --json`**, delegando en el proveedor resuelto por **`memory.provider`** (misma resolución que `resolve_memory_tool_id`), con **`io_contracts` poblados** en F5 y **sin** incorporar `lancedb` / `arrow` / `tokio` al crate `sddia-qa`.

**Por qué:** ya existen `memory-store-status` (frontera RO) y las capacidades satélite de consulta (AUT-303 / MEM2-01) y mantenimiento (AUT-304 / MEM2-06), pero `qa_command_slugs` / `qa_io_contracts_ssot` aún no exponen `memory-query` ni `memory-maintain`. Sin estos subcomandos, Canal 1 no puede invocar consulta ni compactación/migración vía DI sin contaminar QA con deps Lance.

## Punto objetivo

> **O-MEM2-02:** `sddia-qa memory-query --json` y `memory-maintain --json` delegan en el proveedor `memory.provider`; `Cargo.toml` de QA sin deps de store; F5 lista ambos slugs con `io_contracts` no vacíos; 0 rutas absolutas de host; cápsulas saneadas sin conteo mágico de binarios.

## Alcance

| Dentro | Fuera |
|--------|-------|
| Slugs `memory-query` y `memory-maintain` en `qa_command_slugs` + `QA_CLI_FLAG_TABLE` + `match` de `sddia-qa` | Reimplementar KNN/upsert átomos (MEM2-01) en QA |
| Delegación al proveedor DI (`memory.provider` / `resolve_memory_tool_id`) | Reimplementar compactación/migración (MEM2-06) en QA |
| Query → ops consulta MEM2-01; maintain → compactación/migración MEM2-06 | Añadir `lancedb`/`arrow`/`tokio` a `sddia-qa` |
| Poblar `qa_io_contracts_ssot` para ambos slugs | Mutar o sustituir `memory-store-status` |
| Proyección F5 con `io_contracts` no vacíos | Selector genómico / hardcodes MEM-02 |
| `--json` obligatorio; rutas relativas; 0 DA-2 | Schemas `memory.*` / poda MEM-03/04 |
| Invariante cápsulas post-forja (sin número mágico) | Fijar conteo numérico de binarios en ACs |

## Objetivos medibles

| ID | Objetivo | Criterio |
|----|----------|----------|
| **O1** | Query delegada vía DI | AC-1 |
| **O2** | Maintain delegada vía DI | AC-2 |
| **O3** | Binario QA sin deps de store | AC-3 |
| **O4** | F5 + `io_contracts` no vacíos | AC-4 |
| **O5** | Higiene DA-2 (0 abs host) | AC-5 |
| **O6** | Cápsulas saneadas | AC-6 |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1** | `sddia-qa memory-query --json` delega la consulta en el proveedor resuelto por `memory.provider`. |
| **AC-2** | `sddia-qa memory-maintain --json` delega compactación y migración en ese proveedor. |
| **AC-3** | `Cargo.toml` de `sddia-qa` sigue sin `lancedb`, `arrow` y `tokio`. |
| **AC-4** | F5 lista ambos slugs con `io_contracts` no vacíos. |
| **AC-5** | La salida JSON no contiene rutas absolutas de host. |
| **AC-6** | `binary_count` igual a `crate_count`, `stale_count` 0, `missing_count` 0, `success` true; prohibido fijar un conteo numérico de binarios. |

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Tracker | **AUT-306** (Linear; canal `.SddIA/state/tracker-outbound/AUT-306.jsonl`) |
| Semilla | **PBI-MEM2-02** refinada (`refine-item` `80936b48-…`, verdict `refined`) |
| Dependencias | **AUT-303** / MEM2-01 y **AUT-304** / MEM2-06 — ambas `validacion.md` global APTO |
| Hueco vivo | Slugs `memory-query` / `memory-maintain` ausentes en `qa_command_slugs` y sin brazo en `qa_io_contracts_ssot` |
| Patrón frontera | `memory-store-status` ya forjado; este corte añade query + maintain por delegación |
| Selector | `resolve_memory_tool_id` + `memory.provider` en `execute-process` |
| Baseline DoR | `003a55c3` |
| Clarificaciones | `clarify.md` (laudos L-*; veredicto **ok**) |
| Continuidad | Dedalo: `spec.md` / `plan.md` |
| `execution_id` | `8f09d2be-8fe6-407f-9019-f7619ad54a4f` |

## No objetivos

- Rehacer consulta híbrida / upsert `superseded_by` (MEM2-01) dentro de QA.
- Rehacer compactación / import legado (MEM2-06) dentro de QA.
- Contaminar `sddia-qa` con deps LanceDB/Arrow/Tokio.
- Cambiar el comportamiento de `memory-store-status`.
- Selector de proveedor genómico, schemas o poda (MEM-02…04).
- Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos.

## Dependencias

- **AUT-303** (PBI-MEM2-01) — cerrada APTO; fuente de la consulta delegada.
- **AUT-304** (PBI-MEM2-06) — cerrada APTO; fuente de compactación/migración delegada.
- SSOT: `capabilities_manifest.rs` (`qa_command_slugs` / `qa_io_contracts_ssot` / `QA_CLI_FLAG_TABLE`), `memory_provider_resolve.rs`.
- Norma `features-documentation-pattern`.
- Clarificaciones canónicas: `clarify.md`.

## Ley aplicada

- Norma `features-documentation-pattern` (un `.md` por fase + frontmatter)
- Proceso `feature`; Git exclusivamente vía `skill:git-manager`
- Jerarquía: Acción → Agente → Skill → Tools
- Tracker Linear: cierre documental sin fichero nuevo en `docs/todos/`
- Clarificaciones canónicas: `clarify.md`
