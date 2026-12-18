---
feature_name: event-cursor-subscription-filter-c
created: "2026-12-18"
updated: "2026-12-18"
process: feature
purpose: >-
  Especificación técnica — Canal 2: suscripción DOMAIN_BLIND con cursor monotónico u64
  + Filtro C (niveles 1|2|3, defecto [2,3]) sobre EventManagerPort / eda.event_manager 2.1.0
base: main
scope: >-
  DTOs + método default subscribe_events en sddia-core; secuencia ACID + lectura en
  sddia-infrastructure-redb-event; InMemoryEventManagerMock + contract_suite; CLI
  --subscribe-events / reparación --query-events; F5 cli_flags+io_contracts; 0 sddia-io;
  0 HTTP/SSE/kalma2-bridge
branch_name: feat/event-cursor-subscription-filter-c
persist_ref: docs/features/event-cursor-subscription-filter-c
pbi_ref: AUT-291
tracker_ref: AUT-291
document_id: AUT-291
capability_id: "eda:event-manager"
contract: "eda.event_manager"
contract_version: "2.1.0"
related:
  - AUT-219
  - AUT-290
  - MAN-43
refine_execution_id: "86b738e2-3a88-4285-b015-379104195237"
baseline_sha: "94187200"
effort_est: M
value_class: CAPACIDAD
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
project_slug: core
dedalo_verdict: ok
laudo: canal2-cursor-monotonic-filtro-c
execution_id: "a1072529-0ace-486b-b526-67431c859753"
---

# Especificación técnica — event-cursor-subscription-filter-c (`AUT-291`)

Entrada: `objectives.md` + `clarify.md` (laudo **canal2-cursor-monotonic-filtro-c** / L-*).
Esta spec fija el *cómo* mecanizable; **no** reabre el laudo Mayeuta.

## 0. Inventario de evidencia (pre-blueprint)

| Hecho | Evidencia |
|-------|-----------|
| Contrato productivo | `eda.event_manager` **2.1.0** — `SddIA/sddia-core/src/ports/event_manager/mod.rs`; `CONTRACT_VERSION = "2.1.0"` en `contract.rs` |
| Trait 21 ops | `port.rs` L15–L117; defaults en `verify_inline_ecst`, `list_deliveries`, `list_progress`, `seal_dlt`, `get_dlt_seal`; Op 20–21 `sweep_expired` / `maintain` |
| Paginación admin | `event_query.rs` `page_events` ordena por `event_id` lex; lista no vacía + todo `event_id <= cursor` → `Err(InvalidRequest("unknown cursor"))` |
| CLI ciega | `SddIA/engine/execute-process/src/engine/event_store_query.rs`: `let _family` descartado; solo `port.list_pending` |
| Mock | `memory_mock.rs`: `pending: BTreeMap` → orden lex por `event_id`; **sin** secuencia `u64` |
| Redb | Crate **`sddia-infrastructure-redb-event`**, `redb = "=2.6.4"`; `publish_ecst` escribe `em_events` sin META seq; `em_meta` solo manifest/seals |
| Gate | `SddIA/tools/sddia-qa/src/gate_event_manager_port.rs`: vetos EventStore/PATH/`fs::*`/`store_backed`; allowlist host + `infrastructure/` |
| Schema enum | `eda.event_manager.v1.schema.json` — 21 ops; paridad trait↔enum; **añadir op al enum implica bump SemVer** |
| F5 | `capabilities_manifest.rs` no proyecta `--query-events` / `--subscribe-events` |
| Adapters a no romper | `FsEventAdapter`, `ExternalCapsuleEventAdapter`, `RecordingPort` (`event-watcher` hygiene) |
| Colateral | AUT-290 Canal 1 Async — fuera de alcance |
| Baseline | `94187200` |

## 1. Decisiones Dedalo (cierran abiertas Mayeuta D6)

| ID | Decisión |
|----|----------|
| **D-API** | Extensión **método por defecto** en `EventManagerPort`: `subscribe_events` (no trait segregado separado). Default → `Err(InvalidRequest("subscribe_events not implemented for this adapter"))` (mismo patrón que `list_deliveries`). Override obligatorio en **Mock + Redb**. FS/External/RecordingPort compilan sin override (**AC-4**). |
| **D-VERSION** | Permanecer en **`eda.event_manager` 2.1.0**. Canal 2 es superficie **DI Rust** (DOMAIN_BLIND); **no** añadir valor al enum `operation` del schema JSON en este PBI → evita bump 2.1→2.2 y reabrir AUT-219/MAN-43. Capsule-JSON External no expone `subscribe_events` aún. |
| **D-LEVEL-MAP** | Filtro C niveles ↔ `EventFamily`: **`1` = `telemetry`**, **`2` = `orchestration`**, **`3` = `domain`**. Helper puro en `event_query.rs` (o módulo hermano). Nivel se deriva de `event_uri.family` en publish; no campo libre en ECST. |
| **D-CLI** | Primaria: flag **`--subscribe-events`** en `execute-process` (`event_store_query.rs`). Secundaria: reparar **`--query-events`** para dejar de descartar `family` (delegar a `list_events` admin). Ambos JSON DA-2. |
| **D-SEQ** | Cursor = contador **`u64` monotónico** asignado en `publish_ecst` (Mock contador atómico; Redb META/`em_meta` clave `subscription_seq` + índice por seq en el mismo txn ACID). Independiente del orden lex de `event_id`. |
| **D-SHAPE** | DTOs tipados en `contract.rs` (serde); reexport vía `mod.rs`. Sin deps de red/HTTP/SSE/proveedores en `sddia-core`. |

## 2. Arquitectura objetivo

```mermaid
flowchart LR
  CLI["execute-process\n--subscribe-events"] --> PORT
  PORT["EventManagerPort\nsubscribe_events (default)"] --> MOCK["InMemoryEventManagerMock"]
  PORT --> REDB["RedbEventAdapter\nsddia-infrastructure-redb-event"]
  PORT -.-> FS["Fs / External / Recording\ndefault Err"]
  MOCK --> SUITE["contract_suite Canal 2"]
  REDB --> SUITE
  HELPER["event_query\nfiltro_c + page_by_seq"] --> MOCK
  HELPER --> REDB
```

Reglas de capas:

1. **Suscripción ≠ admin**: `list_events` / `page_events` siguen por `event_id` lex y conservan `unknown cursor`. Canal 2 **nunca** reutiliza ese error para *caught-up*.
2. **DOMAIN_BLIND**: DTOs sin nombres de proveedores, sin sockets, sin `kalma2-bridge`.
3. **redb::\*** solo dentro de `sddia-infrastructure-redb-event` (gate).
4. **`sddia-io`**: 0 cambios.

## 3. Contrato de suscripción (`O1` / `AC-1` / `L-API-SHAPE`)

### 3.1 Tipos Rust (nombres canónicos)

```rust
/// Defecto contractual Filtro C (excluye telemetría HF).
pub fn default_filtro_c_levels() -> Vec<u8> { vec![2, 3] }

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SubscribeEventsRequest {
    /// Cursor exclusivo: devolver eventos con `seq > cursor`.
    /// `0` = desde el origen de la secuencia.
    pub cursor: u64,
    /// Niveles Filtro C `1|2|3`. `None` o vacío → `[2, 3]`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub levels: Option<Vec<u8>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// Filtro opcional adicional por familia URI (string L-1); independiente de levels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub family: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SubscribedEvent {
    pub seq: u64,
    pub event_id: String,
    pub level: u8,
    pub ecst: Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trace_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event_uri: Option<EventUri>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SubscribeEventsResult {
    pub events: Vec<SubscribedEvent>,
    pub next_cursor: u64,
    pub has_more: bool,
}
```

### 3.2 Trait (`D-API` / `L-COMPAT`)

En `port.rs`, tras Op 21 (aditivo, default):

```rust
fn subscribe_events(
    &self,
    _req: SubscribeEventsRequest,
) -> Result<SubscribeEventsResult, EventManagerError> {
    Err(EventManagerError::InvalidRequest(
        "subscribe_events not implemented for this adapter".into(),
    ))
}
```

**Prohibido** hacer el método abstracto sin default (rompería FS/External/RecordingPort).

### 3.3 Semántica (`L-CURSOR` / `L-CAUGHT-UP` / `L-CURSOR-BAD` / `L-FILTRO-C`)

| Caso | Resultado |
|------|-----------|
| `levels` inválido (≠ `{1,2,3}` o duplicados normalizables) | `InvalidRequest` |
| `limit` | default **100**; clamp forja `1..=5000` (alineado CLI query) |
| `cursor == head` (no hay `seq > cursor`) | `events: []`, `next_cursor == cursor`, `has_more: false` (*caught-up*) — **nunca** `unknown cursor` |
| `cursor > head` (futuro) | `InvalidRequest` (mensaje estable p.ej. `cursor_out_of_range`) |
| Página parcial | orden **asc por `seq`**; `next_cursor` = `seq` del último evento devuelto; `has_more` si quedan más tras filtros |
| Defecto levels | `[2, 3]` → excluye nivel `1` (telemetry) salvo inclusión explícita |
| `family` | Si presente, AND con Filtro C (parse L-1); vacío/None = sin filtro familia extra |

Helper de nivel:

```text
EventFamily::Telemetry     → 1
EventFamily::Orchestration → 2
EventFamily::Domain        → 3
```

Eventos sin `event_uri` / familia desconocida: **excluidos** del stream de suscripción (fail-closed de filtro; no inventar nivel).

## 4. Mock (`O4` / `L-MOCK-SUITE`)

`InMemoryEventManagerMock`:

1. Contador `AtomicU64` / campo bajo mutex: en cada `publish_ecst` exitoso, `seq = fetch_add(1)` empezando en **1** (head inicial **0** ⇒ caught-up inmediato sin publishes).
2. Persistir `seq` en `StoredEvent` (o mapa paralelo `event_id → seq`).
3. `subscribe_events`: filtrar `seq > cursor` ∧ level ∈ levels ∧ family; sort by seq; paginar.

## 5. Redb (`O5` / `L-REDB`)

Solo crate **`sddia-infrastructure-redb-event`** (`Cargo.toml` name canónico; pin `redb = "=2.6.4"`):

| Pieza | Contrato |
|-------|----------|
| Secuencia | En el **mismo** write txn de `publish_ecst`: leer/incrementar META `subscription_seq` (u64 BE o JSON), asignar `seq` al envelope persistido (campo en JSON de `StoredEvent` **o** tabla/índice `em_subscription` `seq → event_id`). |
| Lectura | `subscribe_events` bajo read txn: escanear por seq ascendente (índice o materialización ordenada); aplicar Filtro C + family + limit. |
| Migración | DBs existentes sin seq: primer `publish`/`open` inicializa META a 0; eventos legacy sin seq **no** aparecen en suscripción (documentar; suite usa DB efímera). |
| Gate | 0 `redb::*` fuera del crate; 0 literales de backend real fuera allowlist `gate-eda-unit-no-real-backend`. |

**No** renombrar el paquete a `sddia-infrastructure-redb`.

## 6. Suite contractual (`AC-2` / `AC-3`)

Bloques nuevos en `contract_suite.rs` (paridad **mock + Redb** vía harness existente ephemeral):

| Bloque | Assert |
|--------|--------|
| `subscribe_monotonic_order` | Pubs con `event_id` lex desordenado → página por `seq` asc |
| `subscribe_default_filtro_c_excludes_level_1` | Sin `levels` → no telemetría; sí orchestration+domain |
| `subscribe_explicit_level_1` | `levels: [1]` incluye solo telemetry |
| `subscribe_caught_up_empty` | cursor en head → `[]` + mismo `next_cursor`; **no** `unknown cursor` |
| `subscribe_limit_has_more` | `limit` respeta truncado + `has_more` + `next_cursor` |
| `subscribe_cursor_future_invalid` | cursor > head → `InvalidRequest` |

**Prohibido** `sleep` de pared.

## 7. CLI / F5 (`O6` / `AC-5` / `L-CLI`)

### 7.1 `--subscribe-events` (canónico Canal 2)

Invocación (forma exacta ajustable por Tekton en `usage`, campos estables):

```text
execute-process --subscribe-events --cursor <u64> [--levels 2,3] [--limit N] [--family domain|telemetry|orchestration]
```

Stdout JSON DA-2 (0 rutas absolutas de host), shape alineado a `SubscribeEventsResult` + metadatos mínimos (`schema_version` / `success` según envelope CLI existente del módulo). Diagnósticos/`[CONFIG]` solo stderr.

### 7.2 `--query-events` (reparación)

- Dejar de hacer `let _family` descartado.
- Sin flags de suscripción: `list_events` con `family` / `event_type` / `limit` / cursor **string** admin (semántica `page_events` intacta).
- No mezclar cursor string admin con cursor `u64` de Canal 2 en el mismo parseo ambiguo: si el operador pide Canal 2, usar `--subscribe-events`.

### 7.3 F5

Proyectar en genoma/`capabilities_manifest` / `io_contracts` de `execute-process` (o fila SSOT que F5 ya use para binarios de acción):

- `cli_flags`: `--subscribe-events`, `--cursor`, `--levels`, `--limit`, `--family` (y documentar reparación de `--query-events`).
- `io_contracts`: id estable p.ej. `sddia.execute-process.subscribe-events.output/1.0.0`.
- Verificación: `sddia-qa capabilities-manifest --json`.

## 8. Gates e higiene (`AC-4` / `L-GATE`)

- Mantener vetos `gate_event_manager_port` / allowlist `gate-eda-unit-no-real-backend` (`contract_suite.rs` + `SddIA/infrastructure/`).
- Tests unitarios: 0 literales de store real fuera allowlist.
- Compilación: `FsEventAdapter`, `ExternalCapsuleEventAdapter`, `RecordingPort` verdes **sin** implementar suscripción.

## 9. Oráculos mecánicos (`O7` / `AC-6` / `L-ORACLE`)

Prescripción exclusiva — **prohibido** `--workspace` crudo / bash fuera de Cerbero:

| Momento | Comando | Expectativa |
|---------|---------|-------------|
| Ola 0 | Filtro `subscribe_` / `aut291_` ausente o rojo; usage sin `--subscribe-events` | `oracle-red.log` |
| Lib core | `sddia-qa run-cargo-test --json -- -p sddia-core --lib` (filtros Canal 2) | AC-1…AC-3 mock |
| Lib Redb | `sddia-qa run-cargo-test --json -- -p sddia-infrastructure-redb-event --lib` | paridad Redb |
| Execute-process | `sddia-qa run-cargo-test --json -- -p execute-process --lib` (vacunas CLI) | AC-5 |
| Gate | `sddia-qa gate-eda-unit-no-real-backend --json` + gate event-manager-port | 0 violaciones |
| F5 | `sddia-qa capabilities-manifest --json` | flags/io_contracts |
| KA-TOR-01 | `sddia-qa verify-compiled-capsules --json` | `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` |

Secuencia Tekton recomendada (crates tocados, **no** `--workspace`):

1. `cargo clippy` selectivo `-p sddia-core -p sddia-infrastructure-redb-event -p execute-process` (`-D warnings` si el régimen del repo lo exige).
2. `cargo build --release` mismos `-p` con `CARGO_TARGET_DIR=$PWD/SddIA/target`.
3. `--seal-capsules` de binarios afectados **antes** de `--lib` en paralelo si el régimen KA-TOR lo exige.
4. `run-cargo-test --lib` + gates + `verify-compiled-capsules`.

## 10. Criterios de aceptación ↔ oráculos

| AC | Oráculo |
|----|---------|
| **AC-1** | Types + default method + tests shape/defecto `[2,3]` en `sddia-core` |
| **AC-2** | `contract_suite` mock + Redb: orden, filtros, caught-up |
| **AC-3** | cursor futuro/corrupto → `InvalidRequest` |
| **AC-4** | compile adapters + gate port |
| **AC-5** | CLI JSON DA-2 + F5 |
| **AC-6** | Cerbero `--lib` crates tocados + KA-TOR-01 |

## 11. Touchpoints (mapa de forja)

| Path | Cambio |
|------|--------|
| `SddIA/sddia-core/src/ports/event_manager/contract.rs` | DTOs `Subscribe*` + `default_filtro_c_levels` |
| `SddIA/sddia-core/src/ports/event_manager/port.rs` | `subscribe_events` default |
| `SddIA/sddia-core/src/ports/event_manager/event_query.rs` | helpers level map + page_by_seq (caught-up) |
| `SddIA/sddia-core/src/ports/event_manager/memory_mock.rs` | seq en publish + override subscribe |
| `SddIA/sddia-core/src/ports/event_manager/contract_suite.rs` | bloques Canal 2 |
| `SddIA/sddia-core/src/ports/event_manager/mod.rs` | reexports si aplica |
| `SddIA/infrastructure/adapters/redb_event_adapter/src/lib.rs` | META seq + subscribe |
| `SddIA/engine/execute-process/src/engine/event_store_query.rs` | `--subscribe-events` + fix `_family` |
| `SddIA/engine/execute-process/src/main.rs` | wiring flag |
| Genoma / `capabilities_manifest` / acción `execute-process` | F5 flags + io_contracts |
| Tests `--lib` | prefijo estable `aut291_` o `subscribe_` |

**Fuera de touchpoints:** `SddIA/sddia-io/**`, schema enum Genoma (sin bump), `kalma2-bridge`, HTTP/SSE.

## 12. Fuera de alcance (`L-NON-GOALS`)

- Sustituir `page_events` admin por suscripción.
- HTTP/SSE / `kalma2-bridge` (Ola 3).
- Mutaciones `sddia-io`.
- Reabrir MAN-43 / AUT-219 / AUT-290.
- Renombrar crate a `sddia-infrastructure-redb`.
- Semillas `docs/todos/` desde Tekton/Argos.
- Bump contrato 2.1.0 → 2.2.0 / nueva op en enum schema.

## 13. Ley de ejecución

- Git solo `skill:git-manager` / evidencia nativa PPR.
- Persistencia piloto solo MCP `sddia-workspace-server`.
- KM / `docs/todos/`: solo `agent:cumulo` o `Kaizen_Alert_Required`.
- Oráculo primero (`KZ-PRM-01`); baseline Ola 0 en `execution.md` por Tekton.
- Verdad objetiva: sin corrida autorizada → no inventar APTO.

## 14. Remisiones

| Ítem | Destino |
|------|---------|
| Objetivos | `objectives.md` |
| Clarificaciones / laudos | `clarify.md` |
| Plan ejecutable | `plan.md` |
| Tracker | Linear **AUT-291** (canal `.SddIA/state/tracker-outbound/AUT-291.jsonl`) |
| Contrato base | AUT-219 / `eda.event_manager` 2.1.0 |

## Veredicto Dedalo

`dedalo_verdict: ok` — blueprint mecanizable (talla **M**); handoff a Tekton vía `plan.md`.
