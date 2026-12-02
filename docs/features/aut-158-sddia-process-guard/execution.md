---
feature_name: aut-158-sddia-process-guard
created: "2026-12-02"
process: feature
purpose: Bitácora de forja Tekton — AUT-158 process guard
branch_name: feat/aut-158-sddia-process-guard
persist_ref: docs/features/aut-158-sddia-process-guard
tracker_ref: AUT-158
document_id: PBI-CORE-HEARTBEAT-WATCHDOG
execution_id: "dbb9dd9d-ce26-4cd7-aa48-774c534ced2f"
agent: tekton
phase: ejecucion
status: forged
norm_ref: features-documentation-pattern
phases_closed:
  - ola0-red-oracles-and-hermetic-baseline
  - contracts-events-process-heartbeat-fractured
  - crate-ports-fakes-guard-core
  - wire-execute-process-execution-guard
  - integration-tests-resume-di-close
---

# Execution — aut-158-sddia-process-guard (`AUT-158`)

## Forja por tarea

| Tarea | Estado | Evidencia |
|-------|--------|-----------|
| T0 Ola 0 rojo | done | `oracle-red.log` (stub baseline + nota post-impl) |
| T1 contratos + eventos | done | `sddia.process.*.schema.json`, `process-heartbeat.md`, `process-fractured.md`, `verify-contracts-parity` |
| T2 crate guard | done | `engine/sddia-process-guard/` + tests AC-* unit |
| T3 cableado execute-process | done | `execution_guard/` adapters + hooks en `executor.rs` |
| T4 integración + docs | done | tests `execution_guard` + `implementation.md` |

## Oráculos

```text
cd SddIA && cargo test -p sddia-process-guard
cargo test -p execute-process execution_guard --lib
SddIA/target/debug/sddia-qa verify-contracts-parity --json
```

## Git

Commits vía `skill:git-manager`. Branch: `feat/aut-158-sddia-process-guard`.