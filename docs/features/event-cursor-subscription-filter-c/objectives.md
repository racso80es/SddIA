---
feature_name: event-cursor-subscription-filter-c
created: "2026-12-18"
updated: "2026-12-18"
process: feature
branch_name: feat/event-cursor-subscription-filter-c
persist_ref: docs/features/event-cursor-subscription-filter-c
pbi_ref: AUT-291
tracker_ref: AUT-291
document_id: AUT-291
capability_id: "eda:event-manager"
contract: "eda.event_manager"
contract_version: "2.1.0"
status: requisitos-estabilizados
mayeuta_verdict: ok
laudo: canal2-cursor-monotonic-filtro-c
phase: mayeuta-stabilization
norm_ref: features-documentation-pattern
project_slug: core
baseline_sha: "94187200"
refine_execution_id: "86b738e2-3a88-4285-b015-379104195237"
execution_id: "a1072529-0ace-486b-b526-67431c859753"
---

# Objetivos — event-cursor-subscription-filter-c (`AUT-291`)

## Misión

Canal 2 (F3 reactivo): exponer en Core un puerto/contrato DI **DOMAIN_BLIND** de **suscripción de eventos** con **cursor monotónico `u64`** y **Filtro C** por niveles (`1` telemetría HF, `2` orquestación/flujo, `3` dominio/escalados; defecto **`[2, 3]`**), implementado en `sddia-core` + `sddia-infrastructure-redb-event`, con `InMemoryEventManagerMock`/`contract_suite` y primitiva CLI/QA determinista — sin HTTP/SSE, sin `kalma2-bridge` y sin mutar `sddia-io`.

**Por qué:** `page_events` pagina por `event_id` lexicográfico y falla con `unknown cursor` cuando no hay eventos nuevos; `--query-events` descarta `family` y solo llama `list_pending`. Falta una suscripción honesta (cola/tailing *caught-up*) y un filtro de niveles contractual.

## Punto objetivo

> **O-CANAL-2-SUB:** Un consumidor Core obtiene páginas de eventos posteriores a un cursor `u64` estable, filtradas por Filtro C (defecto `2+3`), con *caught-up* vacío sin error, verificado por `contract_suite` (mock + Redb) y CLI DA-2 — sin abrir sockets ni romper adapters existentes.

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Tracker | **AUT-291** (canal `.SddIA/state/tracker-outbound/AUT-291.jsonl`) |
| Refine | `86b738e2-…` · `refined` · `open_questions: []` |
| Contrato base | `eda.event_manager` **2.1.0** (21 ops; AUT-219) |
| Colateral | AUT-290 Canal 1 Async — fuera de este alcance |
| Clarificaciones | `clarify.md` (laudos L-*) |
| Crate Redb | **`sddia-infrastructure-redb-event`**, `redb = "=2.6.4"` |

## Alcance

| Dentro | Fuera |
|--------|-------|
| Contrato/DTOs suscripción DOMAIN_BLIND en `sddia-core` | HTTP/SSE, `kalma2-bridge` (Ola 3) |
| Método default o trait segregado (compat adapters) | Cambios en `sddia-io` |
| Semántica *caught-up* (≠ `unknown cursor` de `page_events`) | Reabrir MAN-43 / AUT-219 / AUT-290 |
| Mock + `contract_suite` (orden, filtros, paginación) | Semillas `docs/todos/` desde Tekton/Argos |
| Secuencia `u64` ACID en Redb + lectura cursor/Filtro C | Filtrar `redb::*` fuera del crate adapter |
| CLI `--query-events` / primitiva suscripción + F5 | Migración masiva de dominio a core |

## Objetivos medibles

| ID | Objetivo | Criterio |
|----|----------|----------|
| **O1** | Contrato suscripción | Cursor `u64` + `levels` Filtro C defecto `[2,3]` + `limit`/`events`/`next_cursor`/`has_more` en core sin deps de red/proveedores |
| **O2** | Compat | Default method o trait segregado; FS/External/RecordingPort + gate verdes |
| **O3** | Caught-up | Sin eventos posteriores → `events: []` + mismo `next_cursor`; cursor malo/futuro → `InvalidRequest` |
| **O4** | Suite | Mock + Redb: orden monotónico; defecto `2+3`; nivel `1` explícito; `limit`/`has_more` |
| **O5** | Redb | Secuencia en `publish_ecst`; lectura por cursor + Filtro C solo en `sddia-infrastructure-redb-event` |
| **O6** | CLI/F5 | Query/suscripción respeta `family`/`cursor`/`levels`/`limit`; DA-2; `cli_flags` + `io_contracts` |
| **O7** | Oráculos | `--lib` Cerbero crates tocados + KA-TOR-01 |

## Criterios de aceptación (oráculos mecánicos)

- **AC-1:** superficie DOMAIN_BLIND en `sddia-core` (tests/`contract_suite` demuestran shape + defecto `2+3`).
- **AC-2:** `contract_suite` mock + Redb — orden monotónico, filtros, caught-up.
- **AC-3:** cursor corrupto/futuro → `EventManagerError::InvalidRequest`.
- **AC-4:** compilación adapters + `gate-event-manager-port` OK.
- **AC-5:** CLI JSON DA-2 + F5 (`capabilities-manifest --json`).
- **AC-6:** `run-cargo-test --lib` + `verify-compiled-capsules` KA-TOR-01.

## No objetivos

- Sustituir o reescribir `page_events` admin por `event_id` como API de suscripción.
- Abrir peaje HTTP/SSE o puente Kalma2.
- Renombrar el crate a `sddia-infrastructure-redb` (nombre canónico = `…-redb-event`).

## Ley aplicada

- Norma `features-documentation-pattern` (un `.md` por fase + frontmatter).
- Proceso `feature`; Git exclusivamente vía `skill:git-manager`.
- Persistencia piloto solo MCP `sddia-workspace-server`.
- KM / `docs/todos/`: solo `agent:cumulo` / `Kaizen_Alert_Required`.
- Clarificaciones canónicas: `clarify.md` (laudo **canal2-cursor-monotonic-filtro-c**).
