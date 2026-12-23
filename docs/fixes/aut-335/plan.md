---
feature_name: aut-335
created: "2026-12-23"
process: bug-fix
branch_name: fix/aut-335
persist_ref: docs/fixes/aut-335
tracker_ref: AUT-335
execution_id: "e8730eb9-668c-4abb-9f2b-755317e87b9f"
agent: dedalo
phase: design
status: design-ready
norm_ref: features-documentation-pattern
phases:
  - id: T0
    name: Ola 0 oráculos en rojo
    status: done
  - id: T1
    name: Upsert fail-closed en cli-detach
    status: done
  - id: T2
    name: Flush de índice en residual_runner
    status: done
  - id: T3
    name: Vacunas, rebuild y oráculos verdes
    status: done
---

# Plan — AUT-335

Blueprint alineado a `spec.md`. Un commit por tarea vía `skill:git-manager`. Tekton marca forja en `execution.md`.

## Fases declarativas

```yaml
phases:
  - id: ola0_red
    name: "Ola 0 — oráculos en rojo"
    intent: "Capturar oracle-red.log: detach y residual sin upsert; F1 NOT_FOUND en PPR histórico; control bug-fix indexado."
    delegates_to: ["agent:tekton"]
  - id: detach_upsert
    name: "Upsert fail-closed en cli-detach"
    intent: "maybe_detach registra running+pid/pgid antes del ACK; fallo de store aborta sin ACK de éxito."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: residual_flush
    name: "Flush de índice en residual_runner"
    intent: "run_generic y execute-suite fluyen como executor::flush_active; preservan pid/pgid del padre detach."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: rebuild_close
    name: "Vacunas, rebuild y oráculos verdes"
    intent: "aut335_ verdes; regresión aut290_/aut279_; rebuild execute-process; KA-TOR-01; implementation.md y execution.md."
    delegates_to: ["agent:tekton", "skill:shell-executor", "tool:sddia-qa", "action:execute-process"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0** | Baseline + `oracle-red.log` **antes** de mutar producto. Evidencia: `fs_read` de `cli_detach.rs`, `residual_runner.rs`, `cli_async.rs` L481–495, `executor.rs` `flush_active`; índice vivo sin PPR; F1 `ffe0def6-…` → `NOT_FOUND`; control `e8730eb9-…` → hit. | AC-1, AC-3 |
| **T1** | Upsert fail-closed en `maybe_detach` (D1–D2); helper testeable; vacunas detach. | AC-1, AC-2 |
| **T2** | Compartir `flush_active`; residual `run_generic` + `execute-suite`; preservar pid/pgid/`cancelled` (D3–D5). | AC-3, AC-4 |
| **T3** | Vacunas `aut335_`; regresión; rebuild selectivo `-p execute-process -p sddia-qa`; `implementation.md` / `execution.md`. Git sólo git-manager. Cero `docs/todos/`. Cero backfill histórico. | AC-1..AC-5 |

## Orden

```text
T0 → T1
T0 → T2
T1 + T2 → T3
```

T1 y T2 son independientes tras T0. T2 exige `flush_active` compartible. T3 cierra.

## Oráculos

| Momento | Comando | Expectativa |
|---------|---------|-------------|
| Ola 0 | `fs_read` fuentes + F1 PPR histórico + índice vivo | rojo en `oracle-red.log` |
| Post T1 | `sddia-qa run-cargo-test --json -- -p execute-process --lib aut335_detach` | verde registro + fail-closed |
| Post T2 | `sddia-qa run-cargo-test --json -- -p execute-process --lib aut335_residual` | lookup hit + pid preservado |
| Post T3 | `aut335_` completo + `aut290_` + `aut279_` | regresión verde |
| Post T3 | rebuild selectivo `-p`; `verify-compiled-capsules --json` | KA-TOR-01 |
| Post T3 | porcelain entrega vía git-manager | alcance AC-5 |

## Invariantes

- Artefactos del piloto sólo vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager`.
- KM / `docs/todos/`: sólo `agent:cumulo` o `Kaizen_Alert_Required`.
- F1 `execution-status` no cambia de contrato; deja de ver `NOT_FOUND` sólo cuando el escritor indexa.
- Cero backfill de `ffe0def6-…` ni del resto de workspaces históricos.
- `--async` y allowlist detach se conservan.
- Flush residual no pisa `pid`/`pgid` del padre.