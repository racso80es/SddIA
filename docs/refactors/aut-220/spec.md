---
feature_name: aut-220
created: "2026-12-11"
updated: "2026-12-11"
process: refactorization
purpose: "Spec técnica — open Redb idempotente; poda eda_sweep + baja event-sweeper; invocador único event-watcher (sweep_expired + maintain) fail-soft (AUT-220)"
base: main
branch_name: refactor/aut-220
persist_ref: docs/refactors/aut-220
tracker_ref: AUT-220
document_id: PBI-CORE-REDB-OPEN-LOCK-AND-WATCHER-SWEEP
execution_id: "cdc77f1f-c039-4568-b027-09c5562e834f"
related_refs: ["AUT-218", "AUT-219", "MAN-38", "MAN-42", "eda-redb-07-cutover"]
agent: dedalo
phase: diseno-refactor
status: design-ready
norm_ref: features-documentation-pattern
capability_id: "eda:event-manager"
contract: "eda.event_manager"
contract_version: "2.1.0"
project_slug: core
---

# Especificación técnica — aut-220 (`AUT-220`)

Laudos bloqueados: `L-*` en `clarify.md` / objetivos O1–O6. Esta spec fija el *cómo* mecanizable; **no** reabre MAN-38, AUT-219 (trait 2.1.0), ni open budgets. Git solo vía `skill:git-manager`.

## 0. Inventario de evidencia (HEAD diseño)

| Hecho | Evidencia |
|-------|-----------|
| Baseline auditado SSOT / rama base | `RECON-EVENT-MANAGER-V1.1` (bloque R4, `main @ 6c8276814662b6fc88a4cd888a18fbef411cf9ce`); rama `refactor/aut-220` parte de `main @ 26d15e0a` (post `AUT-218` y `AUT-219`). |
| Open con 2 write-commits incondicionales + `expire_leases` eager | `SddIA/infrastructure/adapters/redb_event_adapter/src/lib.rs` — `open_with_clock` (`L121-L132`) → `ensure_schema()` (`L174-L190`, `begin_write` + `open_table`×7 + `commit`) + `seal_manifest()` (`L192-L202`, `begin_write` + `META/manifest` insert + `commit`); además `expire_leases()` (`L212-L235`) abre `begin_write()` incondicionalmente en `list_pending`/`list_events`/`list_terminal_events` aunque haya 0 leases expirados. |
| Host scoped amplifica I/O + literal lock duplicado | `SddIA/sddia-event-manager-host/src/lib.rs` — `open_redb_adapter` (`L80-L98`), `resolve_productive_port` (`L129-L134`) y `with_productive_port` (`L168-L193`) abren→op→drop y reintentan ante `Database already open` / `Cannot acquire lock` con literales inline en `L88-L89` y `L187` hasta `SDDIA_EVENT_MANAGER_OPEN_BUDGET_MS` (default 2000). |
| Ops 2.1.0 en puerto/adaptador (nota en frío `AUT-219`) | Trait `EventManagerPort::sweep_expired` / `maintain` (`SddIA/sddia-core/src/ports/event_manager/port.rs`); `SweepPolicy` (`contract.rs` `L132-L158`, incluye `unsubscribed_ttl_s` default 300). En `RedbEventAdapter::sweep_expired` (`L856-L1033`), `maintain()` reporta `supported:true, compacted:Some(false)` bajo `&self`, y `policy.unsubscribed_ttl_s` actualmente no se evalúa sobre eventos `Pending` sin suscriptor (solo suma `unsubscribed_purged` al purgar `orphan_deliveries`). |
| Watcher sin higiene TTL y sin target `--lib` | `SddIA/daemons/event-watcher/Cargo.toml` solo declara `[[bin]]` (`src/main.rs`, `POLL_SECONDS = 2`, `L20`, `L172-L234`, `L415-L540`, `L733`); sin `src/lib.rs` ni llamadas a `sweep_expired`/`maintain`. |
| `eda_sweep` huérfano | `SddIA/sddia-daemon-runtime/src/eda_sweep.rs` (`L74-L550`, `sweep_once`) + `pub mod eda_sweep` en `SddIA/sddia-daemon-runtime/src/lib.rs` (`L2`); cero imports productivos fuera del módulo. |
| Barrido post-route vivo | `eda_bus_topology::{try_sweep_event, archive_event_after_sweep}` — **no** depende de `eda_sweep`. |
| Unidad sweeper rota | `.SddIA/systemd/sddia-event-sweeper@.service` → `ExecStart=%f/SddIA/scripts/daemons/event-sweeper.sh` **ausente** (`SddIA/scripts/daemons/` sin ese script). |
| Generación residual | `SddIA/engine/execute-process/src/engine/handlers/instance_creator.rs` (`L290-L297`) `SYSTEMD_FACTORY_DAEMONS` incluye `"event-sweeper"`. |
| Health residual | `SddIA/engine/execute-process/src/engine/handlers/instance_health_verify.rs` (`L13-L21`) `DAEMON_NAMES` incluye `"event-sweeper"`. |
| Installer residual | `SddIA/scripts/sddia-installer.sh` (`L540`) teardown lista `sddia-event-sweeper`. |
| Test factory | `SddIA/engine/execute-process/tests/instance_creator.rs` (`L77-L79`) espera unidad `.SddIA/systemd/sddia-event-sweeper@.service`. |
| Fail-soft tipificado (MAN-42) | `SddIA/engine/execute-process/src/core/store_lock_contention.rs` (`L7-L13`) define `is_store_lock_contention_message` y `F_EDA_STORE_LOCK_CONTENTION`, pero solo vive en `execute-process` (no accesible desde `event-watcher` ni `sddia-event-manager-host`). |
| Arranque canónico ya sin sweeper | `start-sddia.sh` `REQUIRED_DAEMONS=(event-watcher)`; catálogo `SddIA/daemons/index.md` sin fila sweeper. |

## 1. Principio rector

```text
Open caliente (DB ya inicializada)  →  lecturas / no-op (0 write txn de schema/manifest)
Primera apertura / migración real   →  write permitido
Higiene TTL periódica               →  solo event-watcher (sweep_expired → maintain)
Consenso post-route                 →  eda_bus_topology (intacto)
Contención lock redb 2.x            →  fail-soft + backoff (no fractura / no DL / no budget↑)
```

## 2. T1 — Open idempotente (`RedbEventAdapter`)

### 2.1 Algoritmo `ensure_schema`

1. Intentar **read txn**: abrir las siete tablas (`EVENTS`, `LEASES`, `DELIVERIES`, `DLQ`, `PROCESSED`, `TRACES`, `META`).
2. Si todas abren → **return Ok** (cero `begin_write`).
3. Si falta alguna / error de tabla ausente → camino actual: **write txn** + `open_table`×N + `commit`.

### 2.2 Algoritmo `seal_manifest`

1. Serializar `self.manifest()` → `expected: Vec<u8>`.
2. **Read txn** sobre `META` clave `"manifest"`.
3. Si bytes actuales `== expected` → **return Ok** (cero write).
4. Si ausente o distinto → write txn + insert + commit (primera apertura o bump de manifiesto real).

### 2.3 `expire_leases` read-first y superficie

- En `RedbEventAdapter::expire_leases` (`SddIA/infrastructure/adapters/redb_event_adapter/src/lib.rs` `L212-L235`): hacer primero una `ReadTransaction` sobre `LEASES` para comprobar si existe algún registro con `until_ms <= now`; si no hay leases expirados, retornar `Ok(())` sin abrir `begin_write()`. Así las operaciones de solo lectura (`get_event`, `list_pending`, `list_events`, `list_terminal_events`, `list_dlq`, `list_deliveries`, `list_traces`) sobre un store ya inicializado y sin expiraciones pendientes ejecutan **cero `WriteTransaction`**, manteniendo inalterados el contador `tx` y el `mtime` del fichero `.redb`.
- En `open_with_clock`: si el fichero existe usar `Database::open` (o `Database::create` solo si no existe) y luego `ensure_schema()` + `seal_manifest()` read-first.
- En `SddIA/sddia-event-manager-host/src/lib.rs` (`L80-L98`, `L129-L134`, `L168-L193`): **no** alterar el lifetime scoped de `with_productive_port` (L-NO-REOPEN-38) ni los defaults de `SDDIA_EVENT_MANAGER_OPEN_BUDGET_MS` (L-NO-BUDGET); promover aquí el clasificador único `is_store_lock_contention_message` + constantes `STORE_LOCK_CONTENTION` / `F_EDA_STORE_LOCK_CONTENTION` (ver §5.4) y reemplazar los literales inline en `open_redb_adapter` (`L88-L89`) y `with_productive_port` (`L187`).

### 2.4 Oráculo AC-1 (`K-OPEN-IDEMPOTENT`)

Test `--lib` en `sddia-infrastructure-redb-event`:

1. Abrir con `open_with_clock` sobre tempdir (primera vez → writes permitidos).
2. Capturar `mtime` (y tamaño/contador de write-commits `cfg(test)` de `ensure_schema` + `seal_manifest` + `expire_leases`) tras una pausa mínima o lectura determinista.
3. Reabrir con `open_with_clock` la misma ruta y ejecutar operaciones de solo lectura (`get_event` / `list_pending` / `list_events` / `list_terminal_events`) → **Δ write-commits == 0** y `mtime` inalterado.
4. Verificar que bytes `META/manifest` son idénticos pre/post reopen y que si falta una tabla o cambia el manifest sí se ejecuta la escritura de migración.

Comando: `sddia-qa run-cargo-test -- -p sddia-infrastructure-redb-event --lib` (filtro `open_idempotent` / `aut220`).

## 3. T2 — Poda `eda_sweep.rs`

### 3.1 Acción

- Eliminar el módulo productivo `SddIA/sddia-daemon-runtime/src/eda_sweep.rs` (incluye `sweep_once`, helpers y tests colocalizados solo-test del módulo muerto).
- Quitar `pub mod eda_sweep;` de `sddia-daemon-runtime/src/lib.rs`.
- Alinear docs/comentarios que aún citen `eda_sweep::sweep_once` / `POLL_SECONDS` del módulo daemon como paso vivo (sin reescribir contratos ajenos).

### 3.2 Intacto

- `eda_bus_topology::{try_sweep_event, archive_event_after_sweep}` y su semántica post-route.
- Cualquier test de topología que ejercite ese consenso.

### 3.3 Oráculo AC-2 (`K-PODA-SWEEP`)

- Compilación del crate `sddia-daemon-runtime` sin el módulo `eda_sweep`.
- Gate `git grep` acotado: cero `eda_sweep::` / `mod eda_sweep` en fuentes productivas de `SddIA/sddia-daemon-runtime/`.
- `sddia-qa run-cargo-test -- -p sddia-daemon-runtime --lib` verde.

## 4. T3 — Baja `event-sweeper`

### 4.1 Corpus mutable

| Path | Cambio |
|------|--------|
| `SddIA/engine/execute-process/src/engine/handlers/instance_creator.rs` | Quitar `"event-sweeper"` de `SYSTEMD_FACTORY_DAEMONS` |
| `SddIA/engine/execute-process/src/engine/handlers/instance_health_verify.rs` | Quitar `"event-sweeper"` de `DAEMON_NAMES` |
| `SddIA/scripts/sddia-installer.sh` | Retirar `sddia-event-sweeper` del teardown/listas |
| `SddIA/engine/execute-process/tests/instance_creator.rs` | Dejar de esperar unidad sweeper |
| `.SddIA/systemd/sddia-event-sweeper@.service` | Eliminar residuo de instancia |

### 4.2 Ya conforme (verificar, no regenerar sweeper)

- `start-sddia.sh` (required + `_materialize_systemd_units` sin sweeper).
- `SddIA/templates/systemd/` (solo factory genérica + email).
- Catálogo `SddIA/daemons/index.md` (sin fila sweeper).
- Ausencia de `SddIA/scripts/daemons/event-sweeper.sh`.

### 4.3 Oráculo AC-3 (`K-BAJA-SWEEPER`)

- `SYSTEMD_FACTORY_DAEMONS` / `DAEMON_NAMES` (health) / installer teardown sin `event-sweeper`.
- No existe unidad/plantilla activa `sddia-event-sweeper` en factory render ni en `.SddIA/systemd/` del camino canónico tras forja.
- Arranque canónico no exige script `event-sweeper.sh`.
- Test `instance_creator` sin expectativa de unidad sweeper.

## 5. T4 — Invocador único en `event-watcher`

### 5.1 Arquitectura de librería `--lib` y tick de higiene (cadencia propia)

- Añadir `SddIA/daemons/event-watcher/src/lib.rs` (target `[lib]` nativo del crate `event-watcher`, consumido exclusivamente por `SddIA/daemons/event-watcher/src/main.rs`) para alojar el planificador/ejecutor de higiene (`pub mod hygiene;`) sin exponerlo a otros daemons vía `sddia-daemon-runtime` (**L-ONE-INVOKER**) y habilitando tests unitarios reales bajo `sddia-qa run-cargo-test -- -p event-watcher --lib`.
- Constante `HYGIENE_TICK_SECONDS` = **30** (override `SDDIA_EVENT_HYGIENE_SECONDS`, mínimo `>= 5`; **distinta** de `POLL_SECONDS = 2` del claim).
- Reloj propio `HygieneClock` en el loop principal de `event-watcher`, independiente de claim y de probes Argos/vitalidad.
- No abrir el store para higiene mientras haya hijos `route-*` en vuelo (`routes_block_store_claim(&book)`), evitando contención autoinfligida; si hay en vuelo, diferir el tick al siguiente ciclo.

### 5.2 Cuerpo del tick y umbral de `maintain` (L-OPS-PAIR + L-NO-REOPEN-38 + SSOT Alcance #3)

Una sola op scoped por tick vencido:

```rust
with_productive_port(repo, "hygiene_tick", |port| {
    run_hygiene_pass(port, &policy, should_maintain)
})
```

Semántica estricta:
1. Ejecutar `let sweep = port.sweep_expired(policy)?` con `batch_limit = 500`.
2. Sumar purgas del lote: `batch_purged = sweep.processed_purged + sweep.telemetry_purged + sweep.dlq_purged + sweep.unsubscribed_purged + sweep.dlt_seals_purged + sweep.orphan_deliveries_purged`, acumulándolo en `HygieneClock::purges_since_maintain`.
3. Invocar `port.maintain()?` **bajo umbral** cuando se cumpla cualquiera de las dos condiciones:
   - `purges_since_maintain >= maintain_purge_threshold` (const `HYGIENE_MAINTAIN_PURGE_THRESHOLD = 500`, override `SDDIA_EVENT_HYGIENE_MAINTAIN_PURGE_THRESHOLD`, mínimo `>= 1`), **o**
   - `now - last_maintain >= maintain_interval` (const `HYGIENE_MAINTAIN_INTERVAL_SECONDS = 3600`, intervalo horario, override `SDDIA_EVENT_HYGIENE_MAINTAIN_INTERVAL_SECONDS`, mínimo `>= 60`).
4. Orden fijo cuando aplica `maintain`: **`sweep_expired` → `maintain`**. Tras éxito de `maintain`, reiniciar `purges_since_maintain = 0` y `last_maintain = now`. Que `RedbEventAdapter::maintain` reporte `supported: true, compacted: Some(false)` bajo `&self` es válido y no bloquea (L-MAINTAIN-SEMANTICS).

### 5.3 `SweepPolicy` (caller del watcher) y `unsubscribed_ttl_s`

| Campo | Valor productor |
|-------|-----------------|
| `processed_grace_ttl_s` | **300** (const `HYGIENE_PROCESSED_GRACE_TTL_S`; override `SDDIA_EVENT_HYGIENE_PROCESSED_GRACE_TTL_S`) |
| `telemetry_max_ttl_s` | default contrato **3600** |
| `dlq_ttl_s` | default **1_209_600** |
| `unsubscribed_ttl_s` | default **300** (override `SDDIA_EVENT_HYGIENE_UNSUBSCRIBED_TTL_S`) |
| `dlt_seal_ttl_s` | default **2_592_000** |
| `batch_limit` | **500** (override `SDDIA_EVENT_HYGIENE_BATCH_LIMIT`) |
| `purge_orphan_deliveries` | `true` |

- `has_more: true` → **no** bucle bloqueante en el mismo tick; el siguiente `HYGIENE_TICK` continúa (L-POLICY).
- **Nota de trazabilidad `unsubscribed_ttl_s` (validación en frío `AUT-219`)**: el watcher construye y pasa explícitamente `unsubscribed_ttl_s` en `SweepPolicy` (sin mutar el trait 2.1.0 de `AUT-219`). Si Tekton verifica en T4 la aplicación a eventos sin suscriptor en core y codex (`sddia-eda-catalog`), deberá comprobar si `event-watcher` marca/purga los eventos sin suscriptor caducados por `unsubscribed_ttl_s` usando el catálogo de suscripciones ya en dependencias de `event-watcher` (`sddia-eda-catalog`), o dejar documentado el contrato exacto con test unitario dedicado, sin romper la `run_event_manager_contract_suite_ephemeral` de `AUT-219`.

### 5.4 Fail-soft lock (L-FAILSOFT-LOCK / L-NO-BUDGET) — Fuente única de verdad

Promover las constantes `STORE_LOCK_CONTENTION`, `F_EDA_STORE_LOCK_CONTENTION` y el helper `pub fn is_store_lock_contention_message(message: &str) -> bool` a `SddIA/sddia-event-manager-host/src/lib.rs` (crate ya compartido por `event-watcher`, `sddia-daemon-runtime` y `execute-process`):
- `SddIA/sddia-event-manager-host/src/lib.rs` usa `is_store_lock_contention_message` en `open_redb_adapter` (`L88-L89`) y `with_productive_port` (`L187`).
- `SddIA/engine/execute-process/src/core/store_lock_contention.rs` re-exporta `pub use sddia_event_manager_host::{F_EDA_STORE_LOCK_CONTENTION, STORE_LOCK_CONTENTION, is_store_lock_contention_message};` (preservando su API y tests).
- `event-watcher` importa `sddia_event_manager_host::is_store_lock_contention_message` sin duplicar literales ni acoplarse a `execute-process`.

Ante error de open/op clasificado como lock:
1. **No** panic; **no** emitir `System_Fracture_Detected`; **no** DL por lock.
2. Log estructurado: `[WATCHER] hygiene_tick outcome=locked|error ...`.
3. Backoff fail-soft exponencial acotado: `backoff_secs` inicia en **5**, ×2 hasta tope **60**; reset a `0` tras éxito.
4. Continuidad del loop de claim/probes.
5. **Prohibido** subir defaults `SDDIA_EVENT_STORE_OPEN_BUDGET_MS` / `SDDIA_EVENT_MANAGER_OPEN_BUDGET_MS`.

Errores no-lock del tick: log + no tumbar el daemon (fail-soft operativo); el crash-only del heartbeat side-channel permanece intacto.

### 5.5 Unicidad (L-ONE-INVOKER)

- Prohibido resucitar daemon/unidad/script `event-sweeper`.
- Ningún otro binario periódico llama `sweep_expired`/`maintain` en productivo.

### 5.6 Oráculos AC-4 / AC-5

| ID | Oráculo |
|----|---------|
| AC-4 `K-WATCHER-HYGIENE` | Tests `--lib` en `event-watcher` (`src/lib.rs`) con puerto mock: (a) tick vencido invoca `sweep_expired` con `batch_limit = 500` y `unsubscribed_ttl_s`; (b) `maintain` NO se invoca bajo umbral y SÍ se invoca en orden `sweep_expired -> maintain` al superar `maintain_purge_threshold` o `maintain_interval` horario, reiniciando contadores. |
| AC-5 `K-FAILSOFT-LOCK` | Tests `--lib` en `event-watcher`: inyección de error clasificado por `is_store_lock_contention_message` (`Database already open`, `StoreError::Locked`) → sin panic, backoff exponencial 5→10→20→40→60 s, reset tras éxito, continuidad del loop y budgets sin cambio. |

## 6. Oráculos mecánicos y Matriz `cargo -p` / `KA-TOR-01`

**Prohibido `--workspace` en `cargo test` y `cargo build`.**

| ID | Criterio | Comando / chequeo |
| :--- | :--- | :--- |
| AC-1 `K-OPEN-IDEMPOTENT` | Reopen + lecturas sin `WriteTransaction` (`tx`/`mtime` inalterados) | `sddia-qa run-cargo-test -- -p sddia-infrastructure-redb-event --lib` |
| AC-2 `K-PODA-SWEEP` | `eda_sweep.rs` fuera; `eda_bus_topology` intacta | `git grep -n "eda_sweep" SddIA/sddia-daemon-runtime/` + `sddia-qa run-cargo-test -- -p sddia-daemon-runtime --lib` |
| AC-3 `K-BAJA-SWEEPER` | Factory/health/installer/unidad sin `event-sweeper` | `git grep` en `instance_creator.rs`, `instance_health_verify.rs`, `sddia-installer.sh`, `.SddIA/systemd/` + `sddia-qa run-cargo-test -- -p execute-process --test instance_creator` |
| AC-4 `K-WATCHER-HYGIENE` | Tick `sweep_expired` (`batch_limit = 500`) + `maintain` bajo umbral | `sddia-qa run-cargo-test -- -p event-watcher --lib` |
| AC-5 `K-FAILSOFT-LOCK` | Locked → backoff fail-soft, 0 fractura, helper único | `sddia-qa run-cargo-test -- -p sddia-event-manager-host --lib` + `-p event-watcher --lib` + `-p execute-process --lib store_lock_contention` |
| AC-6 `K-LIB-GREEN` + `KA-TOR-01` | Suites `--lib` verdes y paridad de cápsulas 41/41 | Recompilar con `cargo build --release -p <pkg>` solo los binarios afectados/stale (`event-watcher`, `execute-process` y dependientes transitivos marcados `stale`) + `sddia-qa verify-compiled-capsules --json` exigiendo `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. |

Ola 0 (`KZ-PRM-01`): capturar baseline en `docs/refactors/aut-220/oracle-red.log` **antes** de mutar productivos (open writes presentes; cero call sites hygiene en watcher; factory/health/installer con sweeper; módulo `eda_sweep` presente).

## 7. Fuera de alcance (reafirmado)

- Reabrir trait/schema AUT-219; lifetime MAN-38; lectores AUT-218; topología MAN-43.
- Compact exclusivo Redb (`Database::compact` &mut) como gate.
- Nuevo daemon sweeper / reparar `event-sweeper.sh`.
- Semillas `docs/todos/` desde Dedalo/Tekton/Argos (solo `agent:cumulo` / `Kaizen_Alert_Required`).

## 8. Viabilidad RBAC (ejecutor Tekton)

Alineado a `agent:tekton`: `ecosystem-evolution`, `filesystem-ops`, `source-control`, `system-operations`. Cápsulas: `skill:git-manager`, QA vía `sddia-qa`. Sin mutación manual de genoma no indexado.

## 9. Criterios de Done de diseño

- [x] Laudos L-* consumidos sin reabrir.
- [x] Algoritmos T1–T4 + política SweepPolicy/backoff cerrados.
- [x] Oráculos AC-1..AC-6 con comando ejecutable.
- [x] `plan.md` con Ola 0 + tareas atomizables (1 commit / tarea).
- [x] Residuos T3 y helper MAN-42 cerrados tras evidencia de exploración.
