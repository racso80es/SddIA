---
feature_name: event-cursor-subscription-filter-c
created: "2026-12-18"
updated: "2026-12-18"
purpose: Estabilización de requisitos — Canal 2 suscripción cursor monotónico u64 + Filtro C (niveles 1|2|3, defecto 2+3) en EventManagerPort / eda.event_manager 2.1.0
process: feature
branch_name: feat/event-cursor-subscription-filter-c
persist_ref: docs/features/event-cursor-subscription-filter-c
pbi_ref: AUT-291
tracker_ref: AUT-291
document_id: AUT-291
capability_id: "eda:event-manager"
contract: "eda.event_manager"
contract_version: "2.1.0"
phase: mayeuta-stabilization
agents: mayeuta
mayeuta_verdict: ok
laudo: canal2-cursor-monotonic-filtro-c
norm_ref: features-documentation-pattern
project_slug: core
baseline_sha: "94187200"
refine_execution_id: "86b738e2-3a88-4285-b015-379104195237"
tracker_channel: ".SddIA/state/tracker-outbound/AUT-291.jsonl"
execution_id: "a1072529-0ace-486b-b526-67431c859753"
---

# Clarificación — event-cursor-subscription-filter-c

Transcript Mayeuta (2026-12-18). Fase **Estabilización de Requisitos** del proceso `feature`.
Semilla refinada: `AUT-291` / `.SddIA/workspaces/refine-item/86b738e2-3a88-4285-b015-379104195237/` (`verdict: refined`, `open_questions: []`). Provider Linear: sin copia nueva bajo `docs/todos/`.

Este artefacto fija el *qué*; no es blueprint de implementación.

## D0 — Semilla y canal tracker

| Hecho | Laudo |
|-------|-------|
| Tracker `pbi_ref` | **AUT-291** (provider Linear). Canal: `.SddIA/state/tracker-outbound/AUT-291.jsonl` (`refine-item` → `lifecycle-phase-action` / `feature`). |
| Documento | **AUT-291** — Canal 2: suscripción oficial con cursor monotónico + Filtro C. |
| Refine | `86b738e2-3a88-4285-b015-379104195237` → `refined`, `open_questions: []` (**L-REFINE**). |
| Baseline citado | `94187200` (**L-BASELINE**). |
| Colateral | **AUT-290** = Canal 1 Async (ciclo de vida por `execution_id`); este ciclo = **Canal 2** reactivo. No absorbe AUT-290. |
| Cuerpo Linear en disco | No materializado en jsonl (solo operaciones). **No bloquea**: `item.refined.md` + semilla operativa + evidencia de código bastan (**L-TRACKER**). |
| `execution_id` | `a1072529-0ace-486b-b526-67431c859753` |
| Rama / persist | `feat/event-cursor-subscription-filter-c` · `docs/features/event-cursor-subscription-filter-c` |

## D1 — Problema verificado (evidencia en disco)

| Hecho | Evidencia |
|-------|-----------|
| Contrato productivo | `eda.event_manager` **2.1.0** — `SddIA/sddia-core/src/ports/event_manager/mod.rs` L1–L26; `CONTRACT_VERSION = "2.1.0"`. |
| Trait 21 ops | `port.rs` L15–L117; `list_events` L62; defaults en `verify_inline_ecst` L52, `list_deliveries` L64, `list_progress` L79, `seal_dlt` L94, `get_dlt_seal` L100; Op 20 `sweep_expired` L110; Op 21 `maintain` L116. |
| Paginación admin | `event_query.rs` `page_events` L57–L78 ordena por `event_id` (L62); si lista no vacía y todo `event_id <= cursor` → `Err(InvalidRequest("unknown cursor"))` (L65–L66); lista vacía no entra en ese branch. |
| CLI query ciega | `event_store_query.rs` L89 `let _family` descartado; L90–L95 solo `port.list_pending` — no aplica familia/cursor/`list_events`. |
| Crate Redb | Paquete **`sddia-infrastructure-redb-event`** (NO `sddia-infrastructure-redb`); `redb = "=2.6.4"` (description «v1» ≠ versión del puerto). |
| Gate | `gate_event_manager_port.rs` L1–L35: vetos `EventStore`/`sddia_event_store`/modos legacy; `PATH_SYMBOL_FORBIDDEN`; `fs::*` en watcher/eda_*; `SUBSTRATE_LEAK_FORBIDDEN` (`store_backed`). Allowlist gate-eda-unit: `contract_suite.rs` + `SddIA/infrastructure/`. |
| Core deps | `sddia-core/Cargo.toml`: `sddia-io`, `semver`, `serde`, `serde_json`, `thiserror` — sin HTTP/SSE ni proveedores. |

## D2 — Laudos de estabilización (cerrados)

| ID | Decisión |
|----|----------|
| **L-CANAL-2** | Canal 2 = puerto/contrato DI **DOMAIN_BLIND** de **suscripción** de eventos (F3 reactivo): cursor monotónico + Filtro C. Distinto de Canal 1 (AUT-290) y de `list_events` admin lexicográfico. |
| **L-CURSOR** | Cursor canónico = **`u64` monotónico** asignado en `publish_ecst` (secuencia ACID en Redb / contador en mock). Independiente del orden lexicográfico de `event_id`. |
| **L-CAUGHT-UP** | Semántica de cola/tailing: cursor en cabeza **sin** eventos posteriores → `events: []` + **mismo** `next_cursor` (*caught-up*). **Prohibido** reutilizar el `Err("unknown cursor")` de `page_events` para este caso. |
| **L-CURSOR-BAD** | Cursor corrupto o **fuera de rango futuro** → `EventManagerError::InvalidRequest` fail-closed. |
| **L-FILTRO-C** | Filtro C = niveles enteros **`1`** (telemetría alta frecuencia), **`2`** (orquestación/flujo), **`3`** (dominio/escalados). Defecto contractual **`[2, 3]`** (excluye nivel `1` salvo inclusión explícita). |
| **L-API-SHAPE** | DTOs de suscripción: `cursor`, `levels` (defecto `[2,3]`), `limit`, `events`, `next_cursor`, `has_more`. Sin acoplar a Kalma2, HTTP/SSE ni nombres de proveedores comerciales. |
| **L-COMPAT** | Extensión **aditiva**: preferir **método por defecto** en `EventManagerPort` **o** trait segregado de suscripción bajo `ports/event_manager/`. **No** romper `FsEventAdapter`, `ExternalCapsuleEventAdapter`, `RecordingPort` ni `gate_event_manager_port`. |
| **L-VERSION** | Permanecer en contrato **`eda.event_manager` 2.1.0** salvo que Dedalo demuestre necesidad de bump menor aditivo; la suscripción es capacidad Canal 2 sobre el puerto vigente, no reabrir MAN-43/AUT-219. |
| **L-MOCK-SUITE** | `InMemoryEventManagerMock` + bloques nuevos en `contract_suite`: orden monotónico estricto; filtro `1`/`2`/`3` y defecto `2+3`; caught-up sin error; paginación `limit`/`has_more`. Paridad **mock + RedbEventAdapter**. |
| **L-REDB** | Solo crate **`sddia-infrastructure-redb-event`**: persistir secuencia `u64` en `publish_ecst` (tabla/META ACID); lectura por cursor + Filtro C. **Prohibido** filtrar/usar `redb::*` fuera de ese crate (gate). Pin `redb = "=2.6.4"`. |
| **L-CLI** | Alinear `--query-events` en `event_store_query.rs` **y/o** primitiva `sddia-qa` / flag `--subscribe-events` determinista: aceptar `cursor`, `levels` (defecto `2,3`), `limit`; **dejar de ignorar** `family`; JSON DA-2 (0 rutas absolutas de host); proyectar F5 `cli_flags` + `io_contracts`. |
| **L-GATE** | Mantener vetos de `gate_event_manager_port` / allowlist `gate-eda-unit-no-real-backend`. Tests unitarios sin literales de backend real fuera de allowlist. |
| **L-NON-GOALS** | 0 cambios en **`sddia-io`**; 0 HTTP/SSE / `kalma2-bridge` (Ola 3); 0 migración masiva de lógica de dominio hacia `sddia-core` fuera del puerto de suscripción; 0 semillas Kaizen desde Tekton/Argos en `docs/todos/`. |
| **L-ORACLE** | Verificación vía `sddia-qa run-cargo-test` `--lib` (crates tocados) + `verify-compiled-capsules` (**KA-TOR-01**). Prohibido `--workspace` crudo / bash fuera de Cerbero. |
| **L-GIT** | Git solo vía `skill:git-manager` / evidencia nativa PPR. |
| **L-TRACKER** | Provider Linear **AUT-291**: sin ficheros nuevos bajo `docs/todos/`; KM/TODOs solo `agent:cumulo` / `Kaizen_Alert_Required`. |
| **L-MCP** | Artefactos bajo `persist_ref` solo vía MCP `sddia-workspace-server`. |

## D3 — Criterios observables

| ID | Criterio |
|----|----------|
| **AC-1** | `sddia-core` expone contrato DOMAIN_BLIND de suscripción (cursor `u64` + Filtro C `1\|2\|3`, defecto `2+3`) sin red/HTTP/SSE/Kalma2/proveedores. |
| **AC-2** | `contract_suite` verde en mock + Redb: orden monotónico (≠ lex `event_id`); defecto `2+3` excluye `1`; inclusión explícita de `1`; caught-up `events: []` + `next_cursor` estable. |
| **AC-3** | Cursor corrupto / futuro → `EventManagerError::InvalidRequest`. |
| **AC-4** | `FsEventAdapter`, `ExternalCapsuleEventAdapter`, `RecordingPort` compilan; 0 violaciones `gate_event_manager_port`. |
| **AC-5** | CLI suscripción/`--query-events` JSON DA-2; respeta `family`/`cursor`/`levels`/`limit`; F5 `cli_flags` + `io_contracts`. |
| **AC-6** | `--lib` Cerbero en crates tocados + `verify-compiled-capsules` KA-TOR-01 (`binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`). |

## D4 — Fuera de alcance

- `kalma2-bridge` y cualquier servidor HTTP/SSE (Ola 3).
- Mutaciones de `SddIA/sddia-io`.
- Reabrir cutover MAN-43 / ephemeral AUT-219 / Canal 1 AUT-290.
- Cambiar semántica de `page_events` admin salvo lo estrictamente necesario para no confundirla con suscripción (la suscripción **no** hereda `unknown cursor` de cola vacía de nuevos).
- Semillas bajo `docs/todos/` desde Tekton/Argos.

## D5 — Dependencias y touchpoints locked

- `depends_on: []` (independiente).
- Capacidad `eda:event-manager` / contrato `eda.event_manager` **2.1.0**.
- Touchpoints: `port.rs`, `event_query.rs`, `memory_mock.rs`, `contract_suite.rs`, `redb_event_adapter` (`Cargo.toml` + `lib.rs`), `event_store_query.rs`, `gate_event_manager_port.rs`, adapters FS/External + `RecordingPort` / hygiene.
- Norma `features-documentation-pattern`.

## D6 — Preguntas abiertas → cerradas

| # | Pregunta | Resolución |
|---|----------|------------|
| 1 | ¿Bump de contrato 2.1 → 2.2? | **No** como requisito Mayeuta; permanecer en 2.1.0 con API aditiva (**L-VERSION**). Dedalo decide firma exacta sin reabrir el *qué*. |
| 2 | ¿Método default vs trait segregado? | Cualquiera de las dos vías aditivas (**L-COMPAT**); forja elige sin romper adapters. |
| 3 | ¿`--query-events` vs `--subscribe-events` / `sddia-qa`? | Al menos una primitiva CLI/QA determinista (**L-CLI**); Dedalo fija superficie exacta. |
| 4 | ¿Reutilizar `page_events` para suscripción? | **No** para caught-up (**L-CAUGHT-UP**); `page_events` sigue siendo admin por `event_id`. |
| 5 | ¿Cuerpo Linear completo en disco? | No bloquea (**L-TRACKER**). |

## D7 — Veredicto

**ok** — Requisitos estabilizados. Laudo **`canal2-cursor-monotonic-filtro-c`**: Canal 2 DOMAIN_BLIND con cursor `u64` monotónico, Filtro C niveles `1|2|3` (defecto `2+3`), semántica *caught-up*, extensión aditiva sin romper adapters/gates, Redb solo en `sddia-infrastructure-redb-event`, CLI honesta (sin `_family` descartado), 0 `sddia-io` / 0 HTTP-SSE. Cero preguntas abiertas (`refine` + L-*). Handoff a Dedalo.
