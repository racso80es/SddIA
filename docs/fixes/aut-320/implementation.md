---
feature_name: aut-320
created: "2026-12-21"
process: bug-fix
phase: execution
branch_name: fix/aut-320
persist_ref: docs/fixes/aut-320
pbi_ref: AUT-320
tracker_ref: AUT-320
agent: tekton
status: implemented
execution_id: "699500d4-1271-4a58-82ba-38aec7885992"
---

# Implementation — AUT-320

## Cambio

Cableado de `Database::compact` real en `RedbEventAdapter::maintain` sin alterar `EventManagerPort::maintain(&self)` (contrato 2.1).

## Superficies tocadas

| Archivo | Qué |
|---------|-----|
| `SddIA/infrastructure/adapters/redb_event_adapter/src/lib.rs` | `db: RwLock<Database>`; helpers `db_read` / `db_write` / `compact_exclusive`; `maintain` reporta `compacted: Some(did)`; `one_shot_sanitize` reutiliza el mismo camino; vacunas T2/T4 |
| `docs/fixes/aut-320/oracle-red.log` | Ola 0 (no-op pre-parche) |
| `docs/fixes/aut-320/implementation.md` | este artefacto |
| `docs/fixes/aut-320/execution.md` | oráculos |

## Directrices aplicadas

- **D1** — firma del trait intacta.
- **D2** — `RwLock<Database>`; ops normales con guardia de lectura; compact con write exclusivo.
- **D3** — `supported: true`, `compacted: Some(did)` del motor (sin hardcode `Some(false)`).
- **D4** — errores de compact → `EventManagerError::Storage`.
- **D5** — helpers centrales; tests/`one_shot` migrados al ownership nuevo.
- **D6** — sin tocar `hygiene.rs`, genoma ni `docs/todos/`.

## Tests añadidos

- `aut320_maintain_invokes_compact_and_reports_engine_bool` — contador de llamadas a compact + `compacted.is_some()`.
- `aut320_one_shot_sanitize_still_compacts` — no-regresión AUT-221.

## Fuera de alcance (respetado)

- Umbrales `HygieneClock` / env higiene.
- Compactación cross-process (MAN-38).
- Bump contrato 2.1 / cambio de shape `MaintainResult`.
