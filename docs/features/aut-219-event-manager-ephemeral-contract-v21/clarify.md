---
feature_name: aut-219-event-manager-ephemeral-contract-v21
created: "2026-12-11"
updated: "2026-12-11"
purpose: Estabilización de requisitos — EventManagerPort / eda.event_manager 2.1.0 (Clock, sweep_expired, maintain, purge Legacy, paridad 4 adaptadores)
process: feature
branch_name: feat/aut-219-event-manager-ephemeral-contract-v21
persist_ref: docs/features/aut-219-event-manager-ephemeral-contract-v21
document_id: PBI-CORE-EVENT-MANAGER-EPHEMERAL-CONTRACT-V21
tracker_ref: AUT-219
capability_id: "eda:event-manager"
contract: "eda.event_manager"
contract_version: "2.1.0"
contract_version_baseline: "2.0.0"
baseline_commit: "6c8276814662b6fc88a4cd888a18fbef411cf9ce"
audit_ref: RECON-EVENT-MANAGER-V1.1
execution_id: "9824d439-8405-4ecc-9912-ade5688ed0a6"
refinement_execution_id: "dd717527-14f8-4522-96e7-19bf3f2233ee"
phase: mayeuta-stabilization
agents: mayeuta
mayeuta_verdict: ok
norm_ref: features-documentation-pattern
project_slug: core
---

# Clarificación — aut-219-event-manager-ephemeral-contract-v21

Semilla `PBI-CORE-EVENT-MANAGER-EPHEMERAL-CONTRACT-V21` (type: `feature`, value_class: `CAPACIDAD`, effort_est: `M`, tracker **AUT-219**, `refinement: refined`, `open_questions: []`). Este artefacto fija laudos de requisitos; no es blueprint de implementación.

## D0 — Problema / baseline verificado

El contrato productivo `eda.event_manager` **2.0.0** (19 operaciones) no gobierna el ciclo de vida efímero del bus: reloj de sistema fijo, sin purga por TTL, sin mantenimiento físico y `purge_event` deja entregas `ParsedDelivery::Legacy` huérfanas.

Estado verificado en estabilización (2026-12-11) sobre código en disco:

| Hecho | Evidencia |
|-------|-----------|
| Trait con 19 métodos | `SddIA/sddia-core/src/ports/event_manager/port.rs` — comentario «contrato 2.0»; sin `sweep_expired` / `maintain` / `Clock` |
| Schema 2.0.0 / 19 ops | `SddIA/library/norms/capability-contracts/eda.event_manager.v1.schema.json` — `x-sddia.version: 2.0.0`; enum `operation` sin `sweep_expired`/`maintain` |
| Reloj de pared | `RedbEventAdapter::now_ms` / `FsEventAdapter::now_ms` usan `SystemTime::now()`; `Instant::now()` residual en claim Redb |
| `purge_event` omite Legacy (Redb) | `redb_event_adapter` `purge_event`: match solo `ParsedDelivery::Record(r) if r.event_id == req.event_id`; rama `Legacy` → `None` |
| `purge_event` omite Legacy (FS) | `fs_event_adapter` `purge_event`: borra solo si `Ok(ParsedDelivery::Record(...))` con `event_id` |
| Baseline citado | Semilla: `main @ 6c8276814662b6fc88a4cd888a18fbef411cf9ce` (`RECON-EVENT-MANAGER-V1.1`, bloques R3 y R5) |
| Refine | `.SddIA/workspaces/refine-item/dd717527-…/verdict.json` → `refined`, `open_questions: []` |

## D1 — Laudos

| Ref | Pregunta | Laudo |
|-----|----------|-------|
| **L-VERSION** | ¿Qué versión del contrato? | Menor **`2.1.0`** (additive: Clock + ops 20–21 + fix `purge_event`). Paridad exacta trait ↔ JSON Schema (21 operaciones). Mutación genoma vía **`entity-manager`** (clase `capability-contract`, UUIDv4 RFC 4122 del entity existente; conservar UUID `c69b2839-f3c5-4ac2-9b9d-d480d0f1cf67` salvo laudo contrario de entity-manager). Nombre de fichero schema puede permanecer `eda.event_manager.v1.schema.json`; la versión canónica es `x-sddia.version` / `CONTRACT_VERSION`. |
| **L-CLOCK** | ¿Cómo se inyecta el tiempo? | Trait **`Clock`** con `now_unix_s(&self) -> i64`. Producción: **`SystemClock`**. Tests: **`ManualClock`**. Constructores/adaptadores: **`open_with_clock`** y **`with_clock`**. Sustituye `SystemTime::now()` / `Instant::now()` en caminos de TTL, leases y metadatos temporales del ciclo efímero. |
| **L-META** | ¿Dónde vive el tiempo canónico? | Envoltorio del adaptador (no parseo de timestamps heterogéneos del JSON ECST): **`ingested_at_unix_s`**, **`state_changed_at_unix_s`** alimentados por `Clock`. |
| **L-SWEEP** | ¿Operación 20? | **`sweep_expired(SweepPolicy)`** → contadores exactos por categoría + **`has_more`**. Política: `processed_grace_ttl_s` (**obligatorio**, sin default en contrato; caller/suite lo fijan), `telemetry_max_ttl_s` default **3600**, `dlq_ttl_s` default **1209600**, `unsubscribed_ttl_s` default **300**, `dlt_seal_ttl_s` default **2592000** (30 días), `batch_limit` (caller; si hay más candidatos → `has_more: true`), `purge_orphan_deliveries: bool`. |
| **L-MAINTAIN** | ¿Operación 21? | **`maintain`**: Redb → `compact`; FS → limpieza de `.json.part` huérfanos; Mock → `shrink_to_fit`; External → reporta `supported: bool` (sin inventar side-effects). No debe borrar pending/DLQ vivos (oracle `maintain_preserves_live_pending_and_dlq`). |
| **L-NO-DEDUP** | ¿`dedup_window` por `event_id` en el puerto? | **No** (R5 cerrado). Deduplicación = productores/suscriptores por clave de negocio. |
| **L-PURGE-LEGACY** | ¿Qué hace `purge_event` con Legacy? | Elimina **todas** las entregas del `event_id`, incluyendo `ParsedDelivery::Legacy`, sin huérfanas. Aplica a **Redb** y **FS** (y paridad mock/external). Oracle: `ephemeral_purge_leaves_zero_orphan_deliveries`. Mecanismo de asociación Legacy↔`event_id` (envelope/índice/clave) es detalle de forja; el *qué* exige cero residuos de entrega para ese `event_id` tras purge. |
| **L-PARITY** | ¿Qué adaptadores? | Los **4**: `RedbEventAdapter`, `FsEventAdapter`, `InMemoryEventManagerMock`, `ExternalCapsuleEventAdapter` (+ cápsula dummy). Mismos contratos Clock/sweep/maintain/purge-Legacy. |
| **L-SUITE** | ¿Qué bloques nuevos en la suite? | En `run_event_manager_contract_suite`, con **`ManualClock`** y **cero `sleep`**: (1) `ephemeral_purge_leaves_zero_orphan_deliveries`; (2) `sweep_expired_respects_ttls_and_batch_limit` (incluye `dlt_seal_ttl_s`); (3) `maintain_preserves_live_pending_and_dlq`. |
| **L-ORACLE** | ¿Cómo se verifica? | Exclusivamente tests Rust `--lib` vía **`sddia-qa run-cargo-test`** y `cargo -p <crate>` explícito. **Prohibido** `--workspace`, `--test` suelto o bash crudo bajo Cerbero/MCP. Paridad cápsulas **`KA-TOR-01`**: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. |
| **L-PHASE-ORDER** | ¿Anti-deadlock de fases? | Ningún AC evaluable en `verification` (Argos) depende de artefactos de `delivery_close`. |
| **L-DA2** | ¿Rutas? | 0 rutas absolutas de host en artefactos/código de la feature; frontera `SddIA/` vs `.SddIA/` estricta. |
| **L-SCOPE-OUT** | ¿Fuera? | `dedup_window` en puerto; reloj distinto de `Clock`/`SystemClock`/`ManualClock`; ampliar a ops distintas de 20–21 salvo fix `purge_event`; reabrir desacople MAN-43 / topología `.events/` runtime; semillas Kaizen desde Tekton/Argos en `docs/todos/`. |
| **L-GIT** | ¿Git? | Solo vía `skill:git-manager` / runtime PPR; sin bypass destructivo. |
| **L-TRACKER** | ¿Backlog file? | Provider Linear **AUT-219**: sin ficheros nuevos bajo `docs/todos/`; KM/TODOs solo `agent:cumulo` / `Kaizen_Alert_Required`. |

## D2 — Criterios observables

| ID | Criterio |
|----|----------|
| **AC-1** | `EventManagerPort` + schema `eda.event_manager` en **2.1.0** con paridad exacta trait ↔ JSON Schema (**21** operaciones, incl. `sweep_expired` y `maintain`). |
| **AC-2** | `purge_event` elimina `ParsedDelivery::Record` y `ParsedDelivery::Legacy` sin entregas huérfanas del `event_id` (Redb + FS como mínimo; suite en los 4). |
| **AC-3** | Los 4 adaptadores ejecutan y aprueban los 3 bloques deterministas nuevos de `run_event_manager_contract_suite` bajo `--lib` vía `sddia-qa run-cargo-test`. |
| **AC-4** | Paridad cápsulas compiladas **KA-TOR-01** en verde (`binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`). |

## D3 — Fuera de alcance

- `dedup_window` / deduplicación por `event_id` en el puerto (R5).
- Reabrir cutover/desacople MAN-43 o demoler topologías ya cerradas.
- Oráculos no-Rust o invocaciones `--workspace` / bash crudo en Cerbero.
- Escritura de TODOs Kaizen por Tekton/Argos.

## D4 — Dependencias

- `depends_on: []` (semilla).
- Capacidad `eda:event-manager` / contrato `eda.event_manager` **2.0.0 → 2.1.0**.
- Baseline auditado citado: `RECON-EVENT-MANAGER-V1.1` @ `6c8276814662b6fc88a4cd888a18fbef411cf9ce` (R3, R5).
- Rutas locked: `port.rs`, `contract_suite.rs`, `memory_mock.rs`, `eda.event_manager.v1.schema.json`, `redb_event_adapter`, `fs_event_adapter`, `external_capsule_event_adapter`.

## D5 — Veredicto

**ok** — Requisitos estabilizados. El *qué* queda cerrado: contrato **2.1.0** con Clock inyectable, `sweep_expired`/`maintain`, fix transversal Legacy en `purge_event`, paridad de 4 adaptadores y suite determinista sin `sleep`. Cero preguntas abiertas (`refine` + laudos L-*). Handoff a Dedalo/Tekton sin reabrir R5.
