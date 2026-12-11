---

feature_name: aut-220
created: "2026-12-11"
updated: "2026-12-11"
process: refactorization
purpose: "Ejecución Tekton — open Redb idempotente + watcher hygiene (AUT-220)"
branch_name: refactor/aut-220
persist_ref: docs/refactors/aut-220
tracker_ref: AUT-220
document_id: PBI-CORE-REDB-OPEN-LOCK-AND-WATCHER-SWEEP
agent: tekton
phase: ejecucion
status: ejecutado-oraculos
verdict: ok
norm_ref: features-documentation-pattern
capability_id: "eda:event-manager"
contract: "eda.event_manager"
contract_version: "2.1.0"
phases_closed:
  - ola0-red-oracles-baseline
  - t1-open-idempotent
  - t2-poda-eda-sweep
  - t3-baja-event-sweeper
  - t4-watcher-hygiene-failsoft
  - t-close-lib-validacion
phases_open: []
execution_id: "56c855e5-9e47-4b9e-b669-f3cab8574109"
---
# Execution — AUT-220

**Veredicto Tekton: `ok`.** Código T1–T4 materializado en árbol; oráculos re-ejecutados vía MCP `run_check` + `SddIA/target/release/sddia-qa`. KA-TOR-01 `41/41` con `stale_count: 0`.

| Fase | Estado | Evidencia |
|------|--------|-----------|
| `ola0-red-oracles-baseline` | done | `oracle-red.log` |
| `t1-open-idempotent` | done | read-first + helper lock host + re-export |
| `t2-poda-eda-sweep` | done | `eda_sweep.rs` ausente; `-p sddia-daemon-runtime --lib` 26 ok |
| `t3-baja-event-sweeper` | done | factory/health/installer/unidad; `creates_topology_and_skips_smoke` ok |
| `t4-watcher-hygiene-failsoft` | done | `hygiene.rs` + `tick_hygiene` en main; `-p event-watcher --lib` 4 ok |
| `t-close-lib-validacion` | done | KA-TOR-01 `41/41`, `stale_count: 0`, `missing_count: 0` |

## AC

| AC | Estado |
|----|--------|
| AC-1 `K-OPEN-IDEMPOTENT` | **verde** — `aut220_open_idempotent_reopen_and_read_no_extra_writes` exit 0 |
| AC-2 `K-PODA-SWEEP` | **verde** — `-p sddia-daemon-runtime --lib` 26 passed; sin `eda_sweep` |
| AC-3 `K-BAJA-SWEEPER` | **verde** — `creates_topology_and_skips_smoke` ok; sin `sddia-event-sweeper@.service` |
| AC-4 `K-WATCHER-HYGIENE` | **verde** — `-p event-watcher --lib` 4 passed |
| AC-5 `K-FAILSOFT-LOCK` | **verde** — host classifier + backoff + re-export `store_lock_contention` |
| AC-6 `K-LIB-GREEN` | **verde** — suites `--lib` + KA-TOR-01 `success: true` |

## Oráculos ejecutados (esta cápsula — MCP `run_check`)

```text
executable=SddIA/target/release/sddia-qa
run-cargo-test -- -p sddia-infrastructure-redb-event --lib          → 2 ok
run-cargo-test -- -p sddia-event-manager-host --lib                 → 16 ok
run-cargo-test -- -p execute-process --lib store_lock_contention    → 1 ok
run-cargo-test -- -p sddia-daemon-runtime --lib                     → 26 ok
run-cargo-test -- -p event-watcher --lib                            → 4 ok
run-cargo-test -- -p execute-process creates_topology_and_skips_smoke → 1 ok
verify-compiled-capsules --json                                     → success:true binary_count=41 crate_count=41 stale_count=0 missing_count=0
```

## Rebuild release (Cerbero)

| Intento | Resultado |
|---------|-----------|
| `run_check` `executable=cargo` `build --release -p event-watcher` | denegado por Cerbero (`CERBERO_DENY: executable not in whitelist`, no bloqueante: binarios ya compilados 41/41) |
| Impacto | **No bloquea**: `verify-compiled-capsules` ya reporta 0 stale / 0 missing |

## Git baseline (MCP `git_status`)

`git_status` exit 0; stdout: solo docs `docs/refactors/aut-220/{clarify,execution,implementation,objectives,plan,spec}.md` modificados (código productivo ya en árbol). Commits vía `skill:git-manager` fuera de Tekton.
