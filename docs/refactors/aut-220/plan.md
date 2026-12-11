---

feature_name: aut-220
created: "2026-12-11"
updated: "2026-12-11"
process: refactorization
purpose: "Blueprint de ejecución — open Redb idempotente + poda sweeper + higiene event-watcher (AUT-220)"
phases:
  - ola0-red-oracles-baseline
  - t1-open-idempotent
  - t2-poda-eda-sweep
  - t3-baja-event-sweeper
  - t4-watcher-hygiene-failsoft
  - t-close-lib-validacion
branch_name: refactor/aut-220
persist_ref: docs/refactors/aut-220
tracker_ref: AUT-220
document_id: PBI-CORE-REDB-OPEN-LOCK-AND-WATCHER-SWEEP
related_refs: ["AUT-218", "AUT-219", "MAN-38", "MAN-42", "eda-redb-07-cutover"]
agent: dedalo
phase: diseno-refactor
status: blueprint-ready
norm_ref: features-documentation-pattern
capability_id: "eda:event-manager"
contract: "eda.event_manager"
contract_version: "2.1.0"
project_slug: core
execution_id: "56c855e5-9e47-4b9e-b669-f3cab8574109"
---
# Plan — aut-220 (`AUT-220`)

Blueprint alineado a `spec.md`. Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md`. **No** reabrir laudos L-*.

## Fases declarativas

> Coherencia de cierre (`execution.md:phases_closed`): los `id` siguientes coinciden **1:1** con el frontmatter `phases:` para evitar `apto_coherence_open_phases`.

```yaml
phases:
  - id: ola0-red-oracles-baseline
    name: "Ola 0 — baseline hermético y oráculos en rojo"
    intent: "Registrar evidencia pre-mutación: writes en open; factory/health/installer con event-sweeper; eda_sweep presente; watcher sin sweep_expired/maintain → oracle-red.log."
    delegates_to: ["agent:tekton"]
  - id: t1-open-idempotent
    name: "T1 — ensure_schema/seal_manifest/expire_leases read-first + helper lock en host"
    intent: "Read-first en RedbEventAdapter (0 WriteTransaction en reopen y lecturas sin expiración); promover is_store_lock_contention_message a sddia-event-manager-host; test reopen Δwrites=0 y mtime inalterado."
    delegates_to: ["agent:tekton"]
  - id: t2-poda-eda-sweep
    name: "T2 — poda eda_sweep.rs"
    intent: "Eliminar SddIA/sddia-daemon-runtime/src/eda_sweep.rs y pub mod en lib.rs; preservar eda_bus_topology post-route; alinear referencias vivas mínimas."
    delegates_to: ["agent:tekton"]
  - id: t3-baja-event-sweeper
    name: "T3 — baja event-sweeper"
    intent: "Quitar event-sweeper de SYSTEMD_FACTORY_DAEMONS, DAEMON_NAMES health, sddia-installer.sh teardown y test instance_creator; borrar .SddIA/systemd/sddia-event-sweeper@.service."
    delegates_to: ["agent:tekton"]
  - id: t4-watcher-hygiene-failsoft
    name: "T4 — tick higiene + maintain bajo umbral + fail-soft en event-watcher"
    intent: "Añadir event-watcher/src/lib.rs (hygiene) + cableado en main.rs: sweep_expired(batch_limit=500, unsubscribed_ttl_s) y maintain bajo umbral (purgas o intervalo horario); fail-soft con is_store_lock_contention_message; tests --lib."
    delegates_to: ["agent:tekton"]
  - id: t-close-lib-validacion
    name: "Cierre lib + paridad KA-TOR-01 + validacion"
    intent: "AC-1..AC-6 verdes con cargo -p (PROHIBIDO --workspace); recompilación selectiva de cápsulas stale y verify-compiled-capsules 41/41 (0 stale/missing); implementation.md/execution.md; Argos validacion.md APTO."
    delegates_to: ["agent:tekton", "agent:argos"]
```

## Tabla de tareas

| Fase (slug `phases_closed`) | Alcance | ACs |
|-----------------------------|---------|-----|
| `ola0-red-oracles-baseline` | Baseline: `git grep`/inspección open writes, `eda_sweep` presente, factory/health/installer con sweeper, watcher sin ops 2.1.0 higiene → `oracle-red.log`. Cero cambios productivos. | AC-1..AC-5 (rojo) |
| `t1-open-idempotent` | `redb_event_adapter`: `ensure_schema`/`seal_manifest`/`expire_leases` read-first + test `--lib` (0 `WriteTransaction`, `mtime` inalterado); `sddia-event-manager-host`: exportar `is_store_lock_contention_message` y re-export en `execute-process/src/core/store_lock_contention.rs`. | AC-1, AC-5, AC-6 |
| `t2-poda-eda-sweep` | Borrar `SddIA/sddia-daemon-runtime/src/eda_sweep.rs` + quitar `pub mod eda_sweep;` en `lib.rs`; alinear docs locales mínimas; `-p sddia-daemon-runtime --lib`. | AC-2, AC-6 |
| `t3-baja-event-sweeper` | Quitar `"event-sweeper"` de `instance_creator.rs`, `instance_health_verify.rs`, `sddia-installer.sh` teardown y `tests/instance_creator.rs`; eliminar `.SddIA/systemd/sddia-event-sweeper@.service`. | AC-3 |
| `t4-watcher-hygiene-failsoft` | Crear `SddIA/daemons/event-watcher/src/lib.rs` (`hygiene`) y cablear en `src/main.rs`: `HygieneClock`, `SweepPolicy` (`batch_limit = 500`, `unsubscribed_ttl_s`), `maintain` bajo umbral (purgas acumuladas o intervalo horario), backoff fail-soft ante `F-EDA-STORE-LOCK-CONTENTION`; tests `-p event-watcher --lib`. | AC-4, AC-5, AC-6 |
| `t-close-lib-validacion` | Regresión selectiva con `cargo -p` (PROHIBIDO `--workspace`), recompilación `--release -p` de binarios stale + `sddia-qa verify-compiled-capsules --json` (41/41, 0 stale/missing); `implementation.md`/`execution.md` cerrando los 6 slugs exactos; Argos `validacion.md` APTO. | AC-1..AC-6 + KA-TOR-01 |

## Oráculos por ola

| Momento | Comando / chequeo | Expectativa |
|---------|-------------------|-------------|
| `ola0-red-oracles-baseline` | Inspección open + factory/health/installer + `git grep` hygiene/eda_sweep | Hits documentados → `oracle-red.log` |
| Post `t1-open-idempotent` | `sddia-qa run-cargo-test -- -p sddia-infrastructure-redb-event --lib` + `-p sddia-event-manager-host --lib` + `-p execute-process --lib store_lock_contention` | AC-1 verde (0 writes reopen/lectura) + helper único verde |
| Post `t2-poda-eda-sweep` | `sddia-qa run-cargo-test -- -p sddia-daemon-runtime --lib` + `git grep -n "eda_sweep" SddIA/sddia-daemon-runtime/` | AC-2 verde (0 hits) |
| Post `t3-baja-event-sweeper` | `sddia-qa run-cargo-test -- -p execute-process --test instance_creator` + diff factory/health/installer + ausencia `.SddIA/systemd/sddia-event-sweeper@.service` | AC-3 verde |
| Post `t4-watcher-hygiene-failsoft` | `sddia-qa run-cargo-test -- -p event-watcher --lib` | AC-4, AC-5 verdes |
| Cierre `t-close-lib-validacion` | Suites `-p` tocadas + `cargo build --release -p <bins_stale>` + `sddia-qa verify-compiled-capsules --json` + `validacion.md` APTO | AC-6 + KA-TOR-01 (`41/41`, `0` stale/missing) + O6 |

## Orden y dependencias

```text
ola0-red-oracles-baseline → t1-open-idempotent → t2-poda-eda-sweep → t3-baja-event-sweeper → t4-watcher-hygiene-failsoft → t-close-lib-validacion
```

- `t1-open-idempotent` prioriza la eliminación de writes en open/lecturas y promueve `is_store_lock_contention_message` a `sddia-event-manager-host` (necesario antes de `t4-watcher-hygiene-failsoft`).
- `t2-poda-eda-sweep` y `t3-baja-event-sweeper` eliminan código muerto y unidad rota; completar ambas antes de cerrar la unicidad de invocador.
- `t4-watcher-hygiene-failsoft` requiere `t1-open-idempotent` (open barato + helper lock en `sddia-event-manager-host`).
- `t-close-lib-validacion` solo con las fases previas en verde y `verify-compiled-capsules` sin binarios `stale`.

## Corpus mutable (cerrado)

**Productivo:**

- `SddIA/infrastructure/adapters/redb_event_adapter/src/lib.rs`
- `SddIA/sddia-event-manager-host/src/lib.rs`
- `SddIA/engine/execute-process/src/core/store_lock_contention.rs`
- `SddIA/sddia-daemon-runtime/src/lib.rs` y borrado de `SddIA/sddia-daemon-runtime/src/eda_sweep.rs`
- `SddIA/engine/execute-process/src/engine/handlers/instance_creator.rs`
- `SddIA/engine/execute-process/src/engine/handlers/instance_health_verify.rs`
- `SddIA/engine/execute-process/tests/instance_creator.rs`
- `SddIA/scripts/sddia-installer.sh`
- `.SddIA/systemd/sddia-event-sweeper@.service` (delete)
- `SddIA/daemons/event-watcher/src/lib.rs` (nuevo módulo `--lib` de higiene) y `SddIA/daemons/event-watcher/src/main.rs`
- Docs residuales que citen sweeper/`eda_sweep` como vivo (mínimo: `SddIA/events/events-contract.md`, `SddIA/events/telemetry/daemon-heartbeat.md`, `SddIA/process/route-domain-event.md`, `SddIA/templates/eda-instance-events/README.md` si procede sin romper hashes)

**Prohibido:** mutar trait 2.1.0; `with_productive_port` lifetime; `eda_bus_topology` consenso post-route; inflar open budgets; usar `cargo --workspace`; semillas `docs/todos/`.

## Invariantes de ejecución

- Git exclusivamente `skill:git-manager`.
- KM / `docs/todos/`: solo `agent:cumulo` o `Kaizen_Alert_Required`.
- Oráculo en rojo Ola 0 antes de cambios productivos (`KZ-PRM-01`).
- Un solo invocador periódico de higiene: `event-watcher`.
- Recompilación selectiva `cargo build --release -p ...` (sin `--workspace`) y paridad `KA-TOR-01` en verde antes de `Argos`.
