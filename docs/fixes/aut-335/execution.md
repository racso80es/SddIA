---
feature_name: aut-335
created: "2026-12-23"
process: bug-fix
branch_name: fix/aut-335
persist_ref: docs/fixes/aut-335
tracker_ref: AUT-335
execution_id: "e8730eb9-668c-4abb-9f2b-755317e87b9f"
agent: tekton
phase: Ejecución
verdict: ok
phases_closed:
  - workspace_init
  - design
  - T0
  - T1
  - T2
  - T3
---

# Execution — AUT-335

## T0 — Ola 0

Rojo capturado en `oracle-red.log` **antes** de mutar producto.
`cli_detach.rs` sin `upsert_active_execution`. `residual_runner.rs` sin flush de índice.
F1 PPR `ffe0def6-…` y accept-pr `004a71d0-…` → `NOT_FOUND`. Control bug-fix `e8730eb9-…` → `success: true`.
Índice vivo Ola 0: 343 entradas; 0 `pull-request-review`; 0 `accept-pr`.

## T1 — cli-detach

`maybe_detach` valida el id, registra `running`+`pid`/`pgid` tras spawn y antes del ACK. Fallo de store: termina el grupo y retorna `Err`.

## T2 — residual

`flush_active_execution` compartido. `run_generic` y `execute-suite` indexan al bootstrap y al cierre. Flush residual preserva `pid`/`pgid` y no pisa `cancelled`.

## T3 — vacunas y D10 (P7)

Vacunas `aut335_` verdes (8). Regresión `aut290_` / `aut279_` / `aut290_execution_status` verde.
D10 cumplido en **host autorizado** con compilación **selectiva** (guardrail P7, sin `--workspace`):

- `RUSTFLAGS="-Dwarnings" cargo check --lib -p execute-process -p sddia-qa` → `Finished`
- `cargo build -p execute-process -p sddia-qa` (debug) → `Finished`
- `cargo build --release -p execute-process -p sddia-qa` → `Finished`
- `execute-process --seal-capsules` (`names`: execute-process, sddia-qa; `write_witness: true`) → `2/2 sealed`
- `sddia-qa verify-compiled-capsules --json` → `success: true`, `binary_count: 41`, `crate_count: 41`, `stale_count: 0`, `missing_count: 0`, `profiles_checked: ["release", "debug"]`

Detalle literal en `docs/fixes/aut-335/oracle-green.log` (actualizado en saneamiento de resume).

**Transparencia:** queda **fuera de alcance** de las 8 vacunas `--lib` un E2E detached real de `cli-detach` / PPR en laboratorio foreground; el contrato de escritores queda cubierto por fuente + vacunas + índice en corridas nuevas.

## Oráculos

### sddia-qa run-cargo-test — `aut335_`
```text
8 passed; 0 failed (detach + residual + registry helpers)
```

### Regresión
```text
aut290_: 7 passed
aut279_: 4 passed
sddia-qa aut290_execution_status: 3 passed
```

### KA-TOR-01 / sello
```text
verify-compiled-capsules: 41/41, stale_count: 0, missing_count: 0, success: true
seal-capsules: 2/2 ok (execute-process, sddia-qa)
```

### F1 D7 (cero backfill)
```text
ffe0def6-… → NOT_FOUND (esperado)
004a71d0-… → NOT_FOUND (esperado)
e8730eb9-… → indexado (bug-fix EXEC)
```

### Git commits
```text
4e81768c fix(execute-process): index cli-detach and residual in active-executions (AUT-335)
```

## AC

| ID | Estado |
|----|--------|
| AC-1 | APTO — fuente + vacuna `aut335_detach_registers_running_with_pid` |
| AC-2 | APTO — vacuna `aut335_detach_upsert_fail_closed` |
| AC-3 | APTO — vacunas residual TempDir + lookup |
| AC-4 | APTO — preservación `pid`/`pgid` y ledger `cancelled` |
| AC-5 | APTO — vacunas, regresión, rebuild selectivo `-p`, KA-TOR-01 41/41 |

## Veredicto

**ok** — forja indexada; oráculos de host y KA-TOR-01 coherentes con `oracle-green.log`. Reanudación oficial vía `--resume-execution` + `forge_already_present`.