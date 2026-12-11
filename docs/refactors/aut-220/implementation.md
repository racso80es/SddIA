---
feature_name: aut-220
created: "2026-12-11"
updated: "2026-12-11"
process: refactorization
purpose: "Forja — open Redb idempotente + poda sweeper + higiene event-watcher (AUT-220)"
branch_name: refactor/aut-220
persist_ref: docs/refactors/aut-220
tracker_ref: AUT-220
document_id: PBI-CORE-REDB-OPEN-LOCK-AND-WATCHER-SWEEP
execution_id: "cdc77f1f-c039-4568-b027-09c5562e834f"
agent: tekton
phase: ejecucion
status: code-materialized
norm_ref: features-documentation-pattern
capability_id: "eda:event-manager"
contract: "eda.event_manager"
contract_version: "2.1.0"
related_refs: ["AUT-218", "AUT-219", "MAN-38", "MAN-42", "eda-redb-07-cutover"]
project_slug: core
---

# Implementación — AUT-220

Open Redb read-first; poda `eda_sweep` + baja `event-sweeper`; invocador único de higiene en `event-watcher` con fail-soft lock.

| Superficie | Cambio |
| --- | --- |
| `SddIA/infrastructure/adapters/redb_event_adapter/src/lib.rs` | `ensure_schema` / `seal_manifest` / `expire_leases` read-first; `Database::open` si existe; contador test + `aut220_open_idempotent_reopen_and_read_no_extra_writes` |
| `SddIA/sddia-event-manager-host/src/lib.rs` | SSOT `STORE_LOCK_CONTENTION` / `F_EDA_STORE_LOCK_CONTENTION` / `is_store_lock_contention_message`; uso en `open_redb_adapter` + `with_productive_port` |
| `SddIA/engine/execute-process/src/core/store_lock_contention.rs` | Re-export desde host (API preservada) |
| `SddIA/sddia-daemon-runtime` | Borrado `eda_sweep.rs`; quitado `pub mod eda_sweep` |
| `instance_creator.rs` / `instance_health_verify.rs` / `tests/instance_creator.rs` | Sin `event-sweeper` en factory/health/expectativas |
| `SddIA/scripts/sddia-installer.sh` | Teardown sin `sddia-event-sweeper` |
| `.SddIA/systemd/sddia-event-sweeper@.service` | Eliminado |
| `SddIA/daemons/event-watcher` (`lib.rs` + `hygiene.rs` + `main.rs` + `Cargo.toml`) | Target `--lib`; `HygieneClock` / backoff; `tick_hygiene` → `sweep_expired`→`maintain` bajo umbral; defer si routes in-flight |

## Notas

- Oráculo AC-1: Δ `test_write_commits()==0` + tamaño de fichero estable en reopen (mtime de open Redb no es fiable en FS local).
- Rebuild `--release -p` de cápsulas stale: **CERBERO_DENY** en MCP `run_check` (`cargo` / `shell-executor` fuera de whitelist) — ver `execution.md`.
- `sddia-qa` no expone comando de rebuild release; solo `run-cargo-test` + `verify-compiled-capsules`.
