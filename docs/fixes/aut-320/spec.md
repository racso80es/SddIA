---
feature_name: aut-320
created: "2026-12-21"
process: bug-fix
phase: design
branch_name: fix/aut-320
persist_ref: docs/fixes/aut-320
pbi_ref: AUT-320
tracker_ref: AUT-320
priority: high
effort_est: S
value_class: BLINDAJE
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - AUT-220
  - AUT-221
  - AUT-219
  - MAN-38
execution_id: "699500d4-1271-4a58-82ba-38aec7885992"
---
# Spec — AUT-320: cablear `Database::compact` real en `EventManagerPort::maintain` (Redb)

Entrada: `objectives.md` + semilla orquestador. Esfuerzo **S / BLINDAJE**. **No** se emite `plan.md`: sin blueprint genómico ni mutación de proceso; el contrato (causa, directrices, F1–F3, AC) cabe en este `spec.md` para Tekton.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión / rama / `execution_id` / semilla compact vs no-op |
| Semilla orquestador | OK — `hygiene.rs` llama `maintain`; adaptador Redb no-op `compacted: Some(false)` |
| Código vivo `hygiene.rs` (`run_hygiene_pass` / `should_maintain`) | OK — invocador único correcto (AUT-220) |
| Código vivo `redb_event_adapter` (`maintain`, `one_shot_sanitize`, `Database::compact`) | OK — anclas abajo |
| Contrato `MaintainResult` / suite efímera `maintain_preserves_live_pending_and_dlq` | OK — exige `supported`; no exige `compacted == true` |
| AUT-221 (`one_shot_sanitize` ya compacta con handle `&mut`) | OK — precedente de compactación exclusiva fuera del ciclo de higiene |
| Corrida `cargo test` / `sddia-qa` en esta sesión Dedalo | **No materializada** — aduana MCP no expone `cargo`/`sddia-qa` aquí; Ola 0 obligatoria en Ejecución (Tekton) |

## Problema

El ciclo de higiene del `event-watcher` ya decide cuándo compactar (`HygieneClock::should_maintain` → `port.maintain()`), pero el adaptador productivo Redb **no ejecuta** `Database::compact`. `maintain` declara `supported: true` y devuelve `compacted: Some(false)` sin tocar el fichero: la higiene lógica (`sweep_expired`) libera filas, el fichero `events.redb` **no recupera** espacio en el tick de maintain.

Impacto: crecimiento termodinámico del store pese a TTL/sweep; el camino one-shot AUT-221 (`one_shot_sanitize`) sí compacta, pero el ciclo periódico AUT-220 queda incompleto.

## Reproducción (locked)

```text
# Contraste código (sin runtime):
#   SddIA/daemons/event-watcher/src/hygiene.rs
#     run_hygiene_pass → si should_maintain → port.maintain()
#   SddIA/infrastructure/adapters/redb_event_adapter/src/lib.rs
#     fn maintain(&self) → Ok(MaintainResult { supported: true, compacted: Some(false), … })
#     # comentario: compact requiere &mut self; no-op under &self
#   Contraste verde one-shot:
#     one_shot_sanitize → adapter.db.compact()  (handle &mut adapter)

# Oráculo unitario post-diseño (Tekton Ola 0/1):
sddia-qa run-cargo-test -- -p sddia-infrastructure-redb-event --lib
# (filtro orientativo) maintain / aut320 / compact
```

Ola 0: capturar evidencia de no-op (test rojo que aserte compactación real **antes** del cableado, o lectura del `maintain` actual en `oracle-red.log`) → `{persist_ref}/oracle-red.log`.

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| Invocador | `run_hygiene_pass` llama `port.maintain()` tras umbral de purges o intervalo; **no** es el defecto. |
| API Redb 2.6.4 | `Database::compact(&mut self) -> Result<bool, _>` exige acceso mutable exclusivo al handle. |
| Trait puerto | `EventManagerPort::maintain(&self)` — firma compartida; no se cambia el contrato 2.1. |
| Adaptador | `RedbEventAdapter { db: Database, … }` expone solo `&self` vía el trait → el implementador actual elige no-op «seguro» en lugar de interior mutability. |
| Precedente | `one_shot_sanitize` posee `mut adapter` y ya llama `db.compact()` (AUT-221). |
| Mock | `InMemoryEventManagerMock::maintain` hace `shrink_to_fit` real (`shrink_to_fit: Some(true)`); Redb es el único hueco. |

Cadena:

```text
sweep_expired (libera páginas lógicas)
  → HygieneClock.should_maintain
  → port.maintain()   # &self
  → RedbEventAdapter::maintain  # no-op, compacted: Some(false)
  → events.redb no compacta
```

**No es** fallo del planificador de higiene ni del contrato `MaintainResult`; es **cableado ausente** de compactación exclusiva bajo el adaptador Redb.

## Directrices (D1–D6)

| ID | Decisión |
|----|----------|
| **D1** | Conservar firma `maintain(&self)` del contrato 2.1; **no** cambiar `EventManagerPort` ni bump de schema. |
| **D2** | Obtener `&mut Database` vía interior mutability en el adaptador: `std::sync::RwLock<Database>` (preferido) o `Mutex<Database>`. Ops normales: guardia compartida/`&Database` (`begin_read`/`begin_write`). `maintain`: guardia exclusiva/`&mut Database` → `compact()`. |
| **D3** | `MaintainResult` post-fix: `supported: true`, `compacted: Some(did)` donde `did` es el `bool` de `Database::compact` (puede ser `false` si no había espacio recuperable — **honesto**, no hardcode). `parts_removed` / `shrink_to_fit` siguen `None` en Redb. |
| **D4** | Errores de compact → `EventManagerError::Storage` (mismo estilo que `one_shot_sanitize`). Contención de lock de proceso / mensajes ya clasificados por higiene (`locked`) no se debilitan. |
| **D5** | Helpers internos (`with_db` / `with_db_mut` o equivalente) para no esparcir `.read()`/`.write()` a mano en cada método; `one_shot_sanitize` y tests que tocan `adapter.db` se actualizan al mismo ownership. |
| **D6** | Alcance: crate `sddia-infrastructure-redb-event` (+ tests). **Prohibido** tocar genoma, `hygiene.rs` (salvo bug demostrado), seeds `docs/todos/`, o `_agent_handoff.md`. |

## Solución

### F1 — Ownership exclusivo para compact (AC-1, AC-2)

1. Cambiar el campo a `db: RwLock<Database>` (o `Mutex` si Tekton justifica serialización total).
2. Introducir helpers que encapsulen lock poison → `Storage`.
3. Migrar todos los `self.db.begin_*` / usos internos al helper de lectura; `compact` solo vía helper mutable.
4. En `one_shot_sanitize`, tras el bucle de sweep, compactar con el mismo camino (paridad AUT-221).

Pseudocódigo:

```text
fn maintain(&self) -> Result<MaintainResult, EventManagerError> {
    let mut db = self.db.write().map_err(poison)?;
    let did = db.compact().map_err(|e| Storage(format!("compact: {e}")))?;
    Ok(MaintainResult {
        supported: true,
        compacted: Some(did),
        parts_removed: None,
        shrink_to_fit: None,
    })
}
```

### F2 — Vacunas de contrato (AC-1..AC-4)

| ID | Caso | Expectativa |
|----|------|-------------|
| T1 | Suite efímera existente `maintain_preserves_live_pending_and_dlq` | verde; pending/dlq vivos |
| T2 | Tras insertar+purgar volumen suficiente, `maintain()` → `supported` y `compacted.is_some()`; **no** constante `Some(false)` sin llamar a compact | `compacted == Some(did)` con `did` del motor |
| T3 | Ideal: tamaño de fichero no crece (o baja) tras purge+maintain vs solo purge | assert blando documentado si el motor a veces devuelve `false` |
| T4 | `one_shot_sanitize` sigue reportando `compacted` coherente | no-regresión AUT-221 |

Sitio: `redb_event_adapter` `#[cfg(test)]` con `tempfile` (0 literales de store productivo).

### F3 — Verificación (Tekton / Argos)

| Paso | Comando | Expectativa |
|------|---------|-------------|
| Ola 0 | evidencia no-op / test rojo T2 → `{persist_ref}/oracle-red.log` | rojo pre-parche |
| Unit | `sddia-qa run-cargo-test -- -p sddia-infrastructure-redb-event --lib` | T1–T4 + suite efímera |
| Watcher (opcional) | `-p` del crate `event-watcher` filtros `hygiene::tests` | no-regresión invocador |
| Cierre | `implementation.md` / `execution.md` / `validacion.md` | evidencia real; sin inventar APTO |

## Criterios de aceptación

| ID | Criterio | Oráculo |
|----|----------|---------|
| **AC-1** | `RedbEventAdapter::maintain` invoca `Database::compact` bajo acceso exclusivo. | diff + T2 |
| **AC-2** | `compacted` refleja el `bool` del motor (`Some(did)`), no hardcode `Some(false)`. | T2 |
| **AC-3** | `maintain` no elimina pending/DLQ vivos (contrato suite efímera). | T1 |
| **AC-4** | `one_shot_sanitize` sigue compactando; sin regresión AUT-221. | T4 + `--lib` |
| **AC-5** | Sin cambio de firma `EventManagerPort::maintain`; sin bump `eda.event_manager` 2.1. | diff puerto/contrato vacío |
| **AC-6** | `hygiene.rs` intacto salvo necesidad demostrada; 0 `docs/todos/` desde Tekton/Argos. | diff |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/infrastructure/adapters/redb_event_adapter/src/lib.rs` | `RwLock`/`Mutex` + helpers; cablear `compact` en `maintain`; ajustar `one_shot_sanitize`/tests que acceden a `db` |
| `docs/fixes/aut-320/` | `oracle-red.log` (Ola 0); `implementation.md` / `execution.md` / `validacion.md` en fases posteriores |

## Fuera de alcance

- Cambiar umbrales/intervalos de `HygieneClock` o env `SDDIA_EVENT_HYGIENE_*`.
- Compactación cross-process (cerrar todos los poseedores del FD / reiniciar daemons) — MAN-38 lifetime es complemento, no este ticket.
- Sustituir Redb, bump contrato 2.1, o alterar `MaintainResult` shape.
- Reimplementar `one_shot_sanitize` CLI (`event-bus-audit`) salvo ajuste mecánico al ownership del campo `db`.
- Semillas Kaizen en `docs/todos/` (solo Cúmulo / `Kaizen_Alert_Required`).
- Editar `_agent_handoff.md` (runtime).
- Forja genómica / proceso nuevo.

## Riesgos / no-regresión

- **Lock poison / deadlock:** no anidar `write` dentro de un `read` del mismo hilo; los helpers deben adquirir, operar, soltar. Transacciones Redb no deben vivir más allá del guard del helper.
- **`compacted: Some(false)` legítimo:** tras un store sin páginas libres el motor puede devolver `false`; el AC exige «llamó a compact y reportó su bool», no «siempre true».
- **Concurrencia:** `RwLock` write en maintain bloquea ops concurrentes del mismo adapter hasta terminar compact — aceptable en tick horario/umbral; no elevar presupuesto de open como «solución».
- No inventar éxito de `cargo test` / oráculos en fase Diseño.

## Dependencias

| Ítem | Relación |
|------|----------|
| AUT-220 | higiene `sweep → maintain` (invocador) |
| AUT-221 | `one_shot_sanitize` + `Database::compact` one-shot |
| AUT-219 | contrato efímero 2.1 / suite `maintain_preserves_*` |
| MAN-38 | lifetime scoped del puerto (complementario; no sustituye cablear compact) |

## Remisiones

| Ítem | Destino |
|------|---------|
| Invocador higiene | `SddIA/daemons/event-watcher/src/hygiene.rs` `run_hygiene_pass` |
| No-op actual | `SddIA/infrastructure/adapters/redb_event_adapter/src/lib.rs` `fn maintain` |
| Compact one-shot | mismo archivo `one_shot_sanitize` |
| Contrato | `sddia-core` `MaintainResult` / `EventManagerPort::maintain` |
| Suite | `contract_suite.rs` `maintain_preserves_live_pending_and_dlq` |
| Oráculo | `sddia-qa run-cargo-test -- -p sddia-infrastructure-redb-event --lib` |

## Nota blueprint

No se emite `plan.md`: reparación quirúrgica en un crate de adaptador (interior mutability + cableado `compact` + tests). Contrato completo (Ola 0/1, F1–F3, AC-1..6) en este `spec.md`.
