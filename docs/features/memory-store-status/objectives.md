---
feature_name: memory-store-status
created: "2026-12-19"
updated: "2026-12-19"
process: feature
branch_name: feat/memory-store-status
persist_ref: docs/features/memory-store-status
pbi_ref: AUT-302
document_id: PBI-MEM-05
execution_id: "4dc13535-b4ee-429c-aebf-a6d2d05aa26d"
refinement_execution_id: "6673efbe-916a-4b5f-8dde-c87f78ddd12a"
norm_ref: features-documentation-pattern
status: requisitos-estabilizados
mayeuta_verdict: ok
laudo: memory-store-status-qa-ro-m5-no-lancedb
phase: Estabilización de Requisitos
agents: mayeuta
depends_on:
  - AUT-298
---

# Objetivos — memory-store-status

## Misión

Exponer la primitiva de Canal 1 **`sddia-qa memory-store-status --json`** que reporte, en **solo lectura**, el estado del memory store (campos M5: proveedor activo, tablas `.lance`, versiones sin compactar, bytes lógicos, modelo/dimensión e índices ANN), registrada en F5 con **`io_contracts` poblados**, **sin** incorporar `lancedb` / `arrow` / `tokio` al binario QA, con 0 DA-2.

**Por qué:** hoy `qa_command_slugs` y `qa_io_contracts_ssot` no cubren este slug (solo `execution-status` / `sanitized-config` tienen contratos); el store vive detrás de `tool:lancedb-memory-adapter`. Sin una primitiva RO de frontera, Canal 1 no puede auditar salud del store sin contaminar `sddia-qa` con deps del adaptador.

## Punto objetivo

> **O-MEM-05:** `sddia-qa memory-store-status --json` existe; store vacío/ausente → `success: true` con reporte M5 explícito; `Cargo.toml` de QA sin deps de store; F5 lista el slug con `io_contracts` no vacío; 0 rutas absolutas de host; cápsulas saneadas y 0 DA-2.

## Alcance

| Dentro | Fuera |
|--------|-------|
| Slug `memory-store-status` en `qa_command_slugs` + `match` de `sddia-qa` | Compactar tablas o mutar el store |
| Salida JSON RO con campos M5 | Selector de proveedor (`PBI-MEM-02` / AUT-300) |
| Salud vía metadatos/invoke de cápsula satélite (sin linkear adaptador en QA) | Publicar schemas `memory.*` (`PBI-MEM-03` / AUT-299) |
| Poblar `qa_io_contracts_ssot` para el slug | Poda de símbolos muertos (`PBI-MEM-04` / AUT-301) |
| Proyección F5 con `io_contracts` no vacío | Añadir `lancedb`/`arrow`/`tokio` a `sddia-qa` |
| Invariante cápsulas post-forja + 0 DA-2 / 0 abs host | Ensachar `CognitiveMemoryPort` con forma Lance |

## Objetivos medibles

| ID | Objetivo | Criterio |
|----|----------|----------|
| **O1** | Comando + JSON M5 (empty-safe) | AC-1 |
| **O2** | Binario QA sin deps de store | AC-2 |
| **O3** | F5 + `io_contracts` no vacío | AC-3 |
| **O4** | Higiene DA-2 + cápsulas + 0 DA-2 | AC-4 |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1** | `sddia-qa memory-store-status --json` existe; con store vacío o ausente responde `success: true` con reporte explícito (no crash) y lista los campos M5. |
| **AC-2** | `Cargo.toml` de `sddia-qa` sigue sin `lancedb` / `arrow` / `tokio`. |
| **AC-3** | F5 incluye el slug `memory-store-status` y `io_contracts` no vacío para ese slug. |
| **AC-4** | 0 rutas absolutas de host en la salida; `binary_count` igual a `crate_count`, `stale_count` 0, `missing_count` 0, `success` true; cero DA-2. |

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Tracker | **AUT-302** (Linear; canal `.SddIA/state/tracker-outbound/AUT-302.jsonl`) |
| Semilla | **PBI-MEM-05** refinada (`refine-item` `6673efbe-…`, verdict `refined`) |
| Dependencia | **AUT-298** / **PBI-MEM-01** cerrado (`validacion.md` APTO) |
| Hueco vivo | Slug ausente en `qa_command_slugs`; `qa_io_contracts_ssot` sin fila para este comando |
| Puerto | `CognitiveMemoryPort` sin método status; M5 no se mete en el trait |
| SSOT store | `capability-bindings.md` → `tool:lancedb-memory-adapter` |
| Clarificaciones | `clarify.md` (laudos L-*; veredicto **ok**) |
| Continuidad | Dedalo: `spec.md` / `plan.md` |
| `execution_id` | `4dc13535-b4ee-429c-aebf-a6d2d05aa26d` |

## No objetivos

- Compactar o mutar el memory store.
- Elegir proveedor (`PBI-MEM-02`) o publicar schemas (`PBI-MEM-03`).
- Poda ontológica (`PBI-MEM-04`).
- Contaminar `sddia-qa` con deps LanceDB/Arrow/Tokio.
- Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos.

## Dependencias

- **AUT-298** (PBI-MEM-01) — cerrada; frontera DI/puerto (sin ensanchar trait con M5).
- Relacionadas (fuera): `PBI-MEM-02`, `PBI-MEM-03`.
- SSOT: `capability-bindings.md`, `capabilities_manifest.rs` (`qa_command_slugs` / `qa_io_contracts_ssot`).
- Norma `features-documentation-pattern`.
- Clarificaciones canónicas: `clarify.md`.

## Ley aplicada

- Norma `features-documentation-pattern` (un `.md` por fase + frontmatter)
- Proceso `feature`; Git exclusivamente vía `skill:git-manager`
- Jerarquía: Acción → Agente → Skill → Tools
- Tracker Linear: cierre documental sin fichero nuevo en `docs/todos/`
- Clarificaciones canónicas: `clarify.md`
