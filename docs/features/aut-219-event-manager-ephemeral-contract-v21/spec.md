---
feature_name: aut-219-event-manager-ephemeral-contract-v21
created: "2026-12-11"
updated: "2026-12-11"
process: feature
purpose: Blueprint — EventManagerPort / eda.event_manager 2.1.0 (Clock, sweep_expired, maintain, purge Legacy, paridad 4 adaptadores)
base: main
baseline_commit: "6c8276814662b6fc88a4cd888a18fbef411cf9ce"
audit_ref: RECON-EVENT-MANAGER-V1.1
scope: "Contrato 2.1.0 + Clock + sweep_expired/maintain + fix purge Legacy + suite determinista"
branch_name: feat/aut-219-event-manager-ephemeral-contract-v21
persist_ref: docs/features/aut-219-event-manager-ephemeral-contract-v21
tracker_ref: AUT-219
document_id: PBI-CORE-EVENT-MANAGER-EPHEMERAL-CONTRACT-V21
capability_id: "eda:event-manager"
contract: "eda.event_manager"
contract_version: "2.1.0"
contract_version_baseline: "2.0.0"
execution_id: "9824d439-8405-4ecc-9912-ade5688ed0a6"
refinement_execution_id: "dd717527-14f8-4522-96e7-19bf3f2233ee"
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
project_slug: core
---

# Especificación técnica — aut-219-event-manager-ephemeral-contract-v21 (`AUT-219`)

Entrada: `objectives.md` + `clarify.md` (laudos L-*) + semilla `PBI-CORE-EVENT-MANAGER-EPHEMERAL-CONTRACT-V21`.
Esta spec fija el *cómo* mecanizable; **no** reabre R5 ni laudos Mayeuta.

## 0. Evidencia viva (revalidada 2026-12-11)

| Hecho | Evidencia |
|-------|-----------|
| Trait 19 métodos; comentario «contrato 2.0» | `SddIA/sddia-core/src/ports/event_manager/port.rs` — sin `sweep_expired` / `maintain` / `Clock` |
| `CONTRACT_VERSION = "2.0.0"`; rango `^2.0.0` | `SddIA/sddia-core/src/ports/event_manager/contract.rs` |
| Schema `x-sddia.version: 2.0.0`; enum `operation` 19 ops | `SddIA/library/norms/capability-contracts/eda.event_manager.v1.schema.json` — UUID `c69b2839-f3c5-4ac2-9b9d-d480d0f1cf67` |
| Reloj de pared | `RedbEventAdapter::now_ms` / `FsEventAdapter::now_ms` → `SystemTime::now()`; `Instant::now()` residual en claim Redb |
| `purge_event` omite Legacy (Redb) | Match solo `ParsedDelivery::Record(r) if r.event_id == req.event_id`; rama `Legacy` → `None` |
| `purge_event` omite Legacy (FS) | Borra solo si `Ok(ParsedDelivery::Record(...))` con `event_id` |
| Suite actual | `run_event_manager_contract_suite` — lifecycle/ack/dlq/traces/o0/o1; **sin** bloques efímeros ni `ManualClock` |
| Baseline citado | `RECON-EVENT-MANAGER-V1.1` @ `6c8276814662b6fc88a4cd888a18fbef411cf9ce` (R3, R5) |

## 1. Contexto y decisión

Evolución **menor aditiva** `2.0.0 → 2.1.0` del contrato `eda.event_manager` / trait `EventManagerPort` para gobernar el ciclo de vida efímero del bus: reloj inyectable, purga por TTL, mantenimiento físico y fix transversal de entregas Legacy huérfanas.

| Vector | Laudo |
|--------|-------|
| Versión | **L-VERSION** — `2.1.0`; paridad trait ↔ schema (21 ops); mutación vía `entity-manager` (UUID existente) |
| Reloj | **L-CLOCK** — trait `Clock::now_unix_s`; `SystemClock` / `ManualClock`; `open_with_clock` / `with_clock` |
| Metadatos | **L-META** — `ingested_at_unix_s`, `state_changed_at_unix_s` en envoltorio del adaptador |
| Op 20 | **L-SWEEP** — `sweep_expired(SweepPolicy)` + contadores + `has_more` |
| Op 21 | **L-MAINTAIN** — Redb `compact`; FS `.json.part`; Mock `shrink_to_fit`; External `supported: bool` |
| No-dedup | **L-NO-DEDUP** — sin `dedup_window` en el puerto (R5) |
| Purge | **L-PURGE-LEGACY** — elimina `Record` y `Legacy` sin huérfanas |
| Paridad | **L-PARITY** — 4 adaptadores |
| Suite | **L-SUITE** — 3 bloques deterministas, cero `sleep` |
| Oráculos | **L-ORACLE** — solo `--lib` / `sddia-qa run-cargo-test` / `cargo -p <crate>` |
| Fases | **L-PHASE-ORDER** — ACs de `verification` no dependen de `delivery_close` |
| DA-2 | **L-DA2** — 0 rutas absolutas de host; frontera `SddIA/` vs `.SddIA/` |

## 2. Arquitectura objetivo

```mermaid
flowchart TB
  CLK["Clock\nSystemClock | ManualClock"] --> ADAPT
  PORT["EventManagerPort 2.1.0\n21 ops"] --> ADAPT["4 adaptadores"]
  ADAPT --> REDB["RedbEventAdapter"]
  ADAPT --> FS["FsEventAdapter"]
  ADAPT --> MOCK["InMemoryEventManagerMock"]
  ADAPT --> EXT["ExternalCapsuleEventAdapter"]
  PORT --> SWEEP["sweep_expired(SweepPolicy)"]
  PORT --> MAINT["maintain"]
  PORT --> PURGE["purge_event\nRecord+Legacy"]
  CTS["run_event_manager_contract_suite\n+ 3 bloques ManualClock"] --> ADAPT
  SCH["eda.event_manager schema\nx-sddia.version 2.1.0"] -.-> PORT
```

Reglas de capas:

1. **Tiempo canónico** = `Clock` del adaptador; no parsear timestamps heterogéneos del JSON ECST para TTL/sweep.
2. **Envoltorio** almacena `ingested_at_unix_s` (alta) y `state_changed_at_unix_s` (cada transición de estado relevante).
3. **`sweep_expired`** aplica TTLs por categoría y puede invocar lógica de purge (incl. huérfanas si `purge_orphan_deliveries`).
4. **`maintain`** es higiene física; **no** borra pending/DLQ vivos.
5. **Deduplicación** permanece fuera del puerto (productores/suscriptores).

## 3. Contrato Genoma 2.1.0 (`AC-1`)

### 3.1 Mutación vía entity-manager

| Campo | Valor |
|-------|-------|
| Clase | `capability-contract` |
| UUID | `c69b2839-f3c5-4ac2-9b9d-d480d0f1cf67` (conservar) |
| Path schema | `SddIA/library/norms/capability-contracts/eda.event_manager.v1.schema.json` (nombre de fichero intacto) |
| Versión canónica | `x-sddia.version: "2.1.0"` + `CONTRACT_VERSION = "2.1.0"` |
| Rango host | Mantener `REQUIRED_CONTRACT_RANGE = "^2.0.0"` (acepta 2.1.x) |
| Hash | Recalcular `hash_signature` tras mutación |

**Prohibido** mutar el schema/taxonomía/bindings con Write crudo fuera de `entity-manager` / forja Genoma autorizada.

### 3.2 Enum `operation` → 21 entradas

Conservar las 19 de 2.0.0 y añadir:

| Operación | Payload mínimo | Response `result` |
|-----------|----------------|-------------------|
| `sweep_expired` | `policy: SweepPolicy` | Contadores por categoría + `has_more: bool` |
| `maintain` | `{}` o flags opcionales no-breaking | `supported: bool` + métricas opcionales (`compacted`, `parts_removed`, …) |

### 3.3 Tipos Rust (paridad schema)

```rust
pub trait Clock: Send + Sync {
    fn now_unix_s(&self) -> i64;
}

pub struct SystemClock;
impl Clock for SystemClock { /* wall clock */ }

pub struct ManualClock { /* interior mutability; set/advance */ }
impl Clock for ManualClock { /* tests */ }

pub struct SweepPolicy {
    pub processed_grace_ttl_s: u64,          // obligatorio; sin default de contrato
    pub telemetry_max_ttl_s: u64,            // default 3600
    pub dlq_ttl_s: u64,                      // default 1_209_600
    pub unsubscribed_ttl_s: u64,             // default 300
    pub dlt_seal_ttl_s: u64,                 // default 2_592_000 (30d)
    pub batch_limit: u32,                    // caller
    pub purge_orphan_deliveries: bool,
}

// Defaults de contrato solo donde L-SWEEP lo fija; processed_grace_ttl_s lo fija el caller/suite.
```

Trait ampliado (ops 20–21; firmas idiomáticas ajustables por Tekton sin cambiar nombres):

```rust
fn sweep_expired(&self, policy: SweepPolicy) -> Result<SweepExpiredResult, EventManagerError>;
fn maintain(&self) -> Result<MaintainResult, EventManagerError>;
```

Handshake / manifiestos dual-version de adapters: `implements_contract.contract_version: "2.1.0"`.

Paridad trait ↔ schema: test existente de paridad contractual (crate `execute-process` / helper `eda_contract_parity`) debe ver **21** operaciones y versión `2.1.0`.

## 4. Clock e inyección (`L-CLOCK` / `L-META`)

### 4.1 Superficie de construcción

| Adapter | API |
|---------|-----|
| Redb / FS | `open(path)` → usa `SystemClock`; `open_with_clock(path, clock: Arc<dyn Clock>)` |
| Mock | `new()` → SystemClock; `with_clock(clock)` / constructor clockeable |
| External | `open`/`with_clock` + propagación al hijo si aplica; dummy capsule alinea versión 2.1.0 |

Sustituir `SystemTime::now()` / `Instant::now()` en caminos de TTL, leases y metadatos del ciclo efímero. Leases pueden seguir en ms derivados de `now_unix_s` (×1000) o exponer helper `now_ms` basado en `Clock` — **una** fuente de tiempo.

### 4.2 Envoltorio temporal

Campos en el registro persistido del adaptador (no en el JSON ECST de dominio):

| Campo | Semántica |
|-------|-----------|
| `ingested_at_unix_s` | `Clock::now_unix_s` en `publish_ecst` |
| `state_changed_at_unix_s` | Actualizar en claim/ack/nack/dlq/replay/seal/processed |

`sweep_expired` compara `now_unix_s - state_changed_at_unix_s` (o campo canónico por categoría) contra los TTLs de `SweepPolicy`.

## 5. `sweep_expired` (`L-SWEEP`)

### 5.1 Categorías y defaults

| Categoría | Campo TTL | Default contrato |
|-----------|-----------|------------------|
| Processed (gracia) | `processed_grace_ttl_s` | **sin default** — caller/suite obligatorio |
| Telemetry | `telemetry_max_ttl_s` | `3600` |
| DLQ | `dlq_ttl_s` | `1209600` |
| Unsubscribed / entregas sin suscriptor | `unsubscribed_ttl_s` | `300` |
| DLT seal | `dlt_seal_ttl_s` | `2592000` |

### 5.2 Semántica

- Procesar como máximo `batch_limit` candidatos elegibles; si quedan más → `has_more: true`.
- Contadores **exactos** por categoría purgada en el lote (no estimaciones).
- Si `purge_orphan_deliveries: true`, eliminar entregas huérfanas detectables (sin evento padre) en el mismo barrido / lote.
- Debe respetar `dlt_seal_ttl_s` (oracle de suite).
- Determinismo: con `ManualClock`, avanzar tiempo explícitamente; **cero** `sleep`.

### 5.3 Resultado tipado (mínimo)

```rust
pub struct SweepExpiredResult {
    pub processed_purged: u32,
    pub telemetry_purged: u32,
    pub dlq_purged: u32,
    pub unsubscribed_purged: u32,
    pub dlt_seals_purged: u32,
    pub orphan_deliveries_purged: u32,
    pub has_more: bool,
}
```

(Nombres exactos alineables al schema; paridad 1:1 requerida.)

## 6. `maintain` (`L-MAINTAIN`)

| Adapter | Comportamiento |
|---------|----------------|
| Redb | `compact` (o API redb equivalente documentada); `supported: true` |
| FS | Eliminar `.json.part` huérfanos bajo el root del adapter; `supported: true` |
| Mock | `shrink_to_fit` en colecciones internas; `supported: true` |
| External | Reportar `supported: bool` sin inventar side-effects en la cápsula remota si no aplica |

**Invariante:** no borrar pending ni DLQ vivos (`maintain_preserves_live_pending_and_dlq`).

## 7. Fix `purge_event` Legacy (`AC-2` / `L-PURGE-LEGACY`)

### 7.1 Defecto actual

- Redb: al enumerar `DELIVERIES`, solo elimina `ParsedDelivery::Record` con `event_id` igual; `Legacy` se descarta.
- FS: solo borra ficheros cuyo parseo es `Record` con `event_id` igual.

### 7.2 Comportamiento objetivo

Tras `purge_event(event_id)`:

1. Evento ausente en pending/processed/dlq (comportamiento actual).
2. **Cero** entregas residuales asociadas a ese `event_id`, tanto `Record` como `Legacy`.
3. Asociación Legacy↔`event_id`: detalle de forja (clave de tabla/fichero, índice auxiliar, o envelope enriquecido al escribir Legacy). El *qué* exige **cero residuos** verificables por el oracle.

Paridad mock/external: mismos asserts de suite.

## 8. Paridad de adaptadores (`AC-3` / `L-PARITY`)

| Crate / módulo | Touch |
|----------------|-------|
| `SddIA/sddia-core/src/ports/event_manager/{port,contract,memory_mock,contract_suite}.rs` (+ clock module si aplica) | Trait, tipos, mock, suite |
| `SddIA/infrastructure/adapters/redb_event_adapter/src/lib.rs` | Clock, meta, purge, sweep, maintain |
| `SddIA/infrastructure/adapters/fs_event_adapter/src/lib.rs` | Idem |
| `SddIA/infrastructure/adapters/external_capsule_event_adapter/src/lib.rs` (+ cápsula dummy) | Ops 20–21 + versión 2.1.0 |

Cada adapter ejecuta `run_event_manager_contract_suite` (incl. bloques nuevos) bajo `--lib`.

## 9. Suite contractual ampliada (`L-SUITE`)

Añadir a `run_event_manager_contract_suite` (o helper clockeable invocado por ella) tres bloques con `ManualClock`:

| Bloque | Assert mínimo |
|--------|---------------|
| `ephemeral_purge_leaves_zero_orphan_deliveries` | Tras seed con `Record` + `Legacy` del mismo `event_id`, `purge_event` → 0 entregas residuales (listado/inspección adapter-safe) |
| `sweep_expired_respects_ttls_and_batch_limit` | Avance de reloj; TTLs (incl. `dlt_seal_ttl_s`); `batch_limit` → `has_more`; contadores exactos |
| `maintain_preserves_live_pending_and_dlq` | Tras `maintain`, pending y DLQ vivos intactos; higiene física verificable donde aplique |

**Prohibido** `std::thread::sleep` / waits de pared en estos bloques.

Si la suite pública permanece `&dyn EventManagerPort` sin clock expuesto, Tekton puede:

- exponer `run_event_manager_contract_suite_with_clock(...)`, o
- construir adapters vía `open_with_clock`/`with_clock` **antes** de pasar `&dyn EventManagerPort`, compartiendo el mismo `Arc<ManualClock>`.

## 10. Oráculos mecánicos (`L-ORACLE`)

Prescripción exclusiva — **prohibido** `--workspace`, `--test` suelto o bash crudo de cargo bajo Cerbero/MCP:

| ID | Superficie | Comando / filtro | Expectativa |
|----|------------|------------------|-----------|
| AC-1a | Genoma + core | Paridad schema↔trait / `CONTRACT_VERSION == "2.1.0"` vía `sddia-qa run-cargo-test` (`--lib`, crates `sddia-core` / `execute-process` según locus del test de paridad) | 21 ops; versión 2.1.0 |
| AC-2 | Suite | Filtro `ephemeral_purge_leaves_zero_orphan_deliveries` en los 4 adapters | 0 huérfanas Legacy |
| AC-3a | Suite | `sweep_expired_respects_ttls_and_batch_limit` | TTLs + `has_more` |
| AC-3b | Suite | `maintain_preserves_live_pending_and_dlq` | pending/DLQ vivos |
| AC-3c | Crates adapter | `sddia-qa run-cargo-test` `--lib` `-p sddia-core` y `-p` crates redb/fs/external-capsule-event | suite verde |
| AC-4 | KA-TOR-01 | Oráculo de paridad de cápsulas compiladas del ecosistema (vía `sddia-qa` / gate documentado) | `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` |

Compilación puntual permitida: `cargo -p <crate>` explícito (check/test lib) cuando el wrapper QA lo delegue; nunca `--workspace`.

**Anti-deadlock:** AC-1…AC-4 son evaluables en fase `verification` (Argos) **sin** artefactos de `delivery_close` (sin depender de PR merge, Linear done-gate ni sellos post-entrega).

## 11. Criterios de aceptación

| ID | Criterio | Fase evaluable |
|----|----------|----------------|
| **AC-1** | `EventManagerPort` + schema `eda.event_manager` en **2.1.0** con paridad exacta (21 operaciones) | `verification` |
| **AC-2** | `purge_event` elimina `ParsedDelivery::Record` y `ParsedDelivery::Legacy` sin entregas huérfanas | `verification` |
| **AC-3** | Los 4 adaptadores aprueban los 3 bloques deterministas nuevos de la suite bajo `--lib` vía `sddia-qa run-cargo-test` | `verification` |
| **AC-4** | Paridad cápsulas **KA-TOR-01** en verde | `verification` |

## 12. Touchpoints (mapa de forja)

| Path | Rol |
|------|-----|
| `SddIA/library/norms/capability-contracts/eda.event_manager.v1.schema.json` | Schema 2.1.0 vía entity-manager |
| `SddIA/sddia-core/src/ports/event_manager/contract.rs` | `CONTRACT_VERSION`, `SweepPolicy`, resultados, Clock types |
| `SddIA/sddia-core/src/ports/event_manager/port.rs` | Ops 20–21 |
| `SddIA/sddia-core/src/ports/event_manager/memory_mock.rs` | Paridad Clock/sweep/maintain/purge |
| `SddIA/sddia-core/src/ports/event_manager/contract_suite.rs` | 3 bloques nuevos |
| `SddIA/infrastructure/adapters/redb_event_adapter/src/lib.rs` | Clock, meta, purge Legacy, sweep, compact |
| `SddIA/infrastructure/adapters/fs_event_adapter/src/lib.rs` | Clock, meta, purge Legacy, sweep, `.json.part` |
| `SddIA/infrastructure/adapters/external_capsule_event_adapter/src/lib.rs` (+ dummy) | Paridad ops + versión |
| Bindings/taxonomía/`index` si entity-manager exige alineación de versión publicada | Solo vía Genoma |

## 13. Fuera de alcance

- `dedup_window` / deduplicación por `event_id` en el puerto (R5).
- Reabrir desacople MAN-43 / topología runtime `.events/`.
- Oráculos no-Rust; `--workspace` / bash crudo bajo Cerbero.
- Semillas Kaizen / TODOs bajo `docs/todos/` desde Tekton/Argos.
- Reescribir `_agent_handoff.md` entero.

## 14. Remisiones

| Ítem | Destino |
|------|---------|
| Objetivos | `objectives.md` |
| Clarificaciones / laudos | `clarify.md` |
| Plan ejecutable | `plan.md` |
| Baseline audit | `RECON-EVENT-MANAGER-V1.1` @ `6c827681…` |
| Tracker | Linear **AUT-219** (sin ficheros nuevos en `docs/todos/`) |
