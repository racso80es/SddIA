---
feature_name: aut-384
process: bug-fix
phase: execution
agent: tekton
execution_id: "095eec21-868f-4aaa-a382-e07e33fb571d"
verdict: blocked
persist_ref: docs/fixes/aut-384
branch_name: fix/aut-384
pbi_ref: AUT-384
---

# Execution — AUT-384 (`095eec21-868f-4aaa-a382-e07e33fb571d`)

## Git (MCP `git_status`)

- Modificado: `SddIA/sddia-io/src/execution_telemetry_contracts.rs`
- Nuevos bajo `docs/fixes/aut-384/` (incl. `oracle-red.log`, `implementation.md`, `execution.md`, `oracle-green.log`)
- Sin commit en esta fase (git de producto vía `skill:git-manager`; no invocado aquí)

## Oráculos

| Oráculo | Resultado |
|---------|-----------|
| Ola 0: `run-cargo-test … -p sddia-io --lib aut384` (pre-L1) | **ok (rojo esperado)** — ver `oracle-red.log`; `exit_code: 101`, 3 failed |
| AC-1/2: `run-cargo-test --json -- -p sddia-io --lib aut384` | **ok** — 5 passed |
| Regresión: `run-cargo-test --json -- -p sddia-io --lib` | **ok** — 67 passed |
| AC-3: `verify-contracts-parity --json` | **ok** — `ok: true`, `checked_schemas: 19` |
| P7: `run-cargo-test --json -- -p execute-process --lib aut354_ac3_p7_line_budget` | **ok** |
| `verify-process-integrity` | **ok** |
| L3 KA-TOR-01: `verify-compiled-capsules --json` | **NO OK** — `stale_count: 40`, `success: false`; `cargo build --workspace` no está en whitelist `run_check` (Cerbero deniega `cargo` / `shell-executor`) |

## Fases plan

| Fase | Estado |
|------|--------|
| L0 Ola 0 | ok — tests `aut384_*` + `oracle-red.log` |
| L1 mapper | ok — ramas exactas D2/D3 |
| L2 tests AC | ok |
| L3 higiene KA-TOR-01 | **bloqueado** — rebuild release/debug de consumidores stale pendiente fuera de aduana MCP o ampliación whitelist |

## Veredicto Tekton

**blocked** — AC-1..AC-3 y regresión `sddia-io --lib` verdes; falta recompilar cápsulas stale (`stale_count: 0`) para cerrar KA-TOR-01 en L3.

PBI local `AUT-384` ausente; entrada tomada de `spec.md` / refine / `async_inputs.json`.
