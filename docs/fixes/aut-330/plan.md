---
feature_name: aut-330
created: "2026-12-22"
process: bug-fix
branch_name: fix/aut-330
persist_ref: docs/fixes/aut-330
tracker_ref: AUT-330
execution_id: "44115f41-caee-4dc3-b1f1-9602f41550ca"
agent: dedalo
phase: design
status: design-ready
norm_ref: features-documentation-pattern
phases:
  - id: T0
    name: Ola 0 oráculos en rojo
    status: pending
  - id: T1
    name: Alinear lifecycle_flags de blocked
    status: pending
  - id: T2
    name: Vacunas aut330_ y regresión
    status: pending
  - id: T3
    name: Rebuild sddia-qa y bitácora
    status: pending
---

# Plan — AUT-330

Blueprint alineado a `spec.md`. Un commit por tarea vía `skill:git-manager`. Tekton marca forja en `execution.md`.

## Fases declarativas

```yaml
phases:
  - id: ola0_red
    name: "Ola 0 — oráculos en rojo"
    intent: "Capturar oracle-red.log con lifecycle_flags tratando blocked como terminal/no reanudable frente a run_resume."
    delegates_to: ["agent:tekton"]
  - id: align_flags
    name: "Alinear lifecycle_flags"
    intent: "blocked: resumable true, is_terminal false, cancellable false."
    delegates_to: ["agent:tekton"]
  - id: vaccines
    name: "Vacunas aut330_"
    intent: "Vacunas --lib aut330_ y regresión aut290_execution_status + aut321_."
    delegates_to: ["agent:tekton"]
  - id: rebuild_close
    name: "Rebuild y oráculos verdes"
    intent: "Recompilar sddia-qa; AC-1..AC-5; implementation.md y execution.md."
    delegates_to: ["agent:tekton"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0** | Baseline + `oracle-red.log` **antes** de mutar `lifecycle_flags`. Evidencia: `fs_read` de `execution_status.rs`, `cli_async.rs` (`run_resume` y `run_cancel`). Vacuna blocked en rojo permitida. | AC-1, AC-2 |
| **T1** | `lifecycle_flags`: `terminal` sin `blocked`; `resumable` incluye `blocked`; `cancellable` intacto. | AC-1, AC-2, AC-3 |
| **T2** | Vacunas `aut330_*`; regresión `aut290_execution_status*` y `aut321_resume_blocked_gate_allows`. | AC-1..AC-4 |
| **T3** | Rebuild debug/release `sddia-qa`; KA-TOR-01; `implementation.md` / `execution.md`. Git sólo git-manager. Cero `docs/todos/`. Cero diffs en `cli_async.rs` y crates prohibidos. | AC-1..AC-5 |

## Orden

```text
T0 → T1 → T2 → T3
```

T0 es puerta. T1 exige rojo capturado. T2 puede solaparse con T1 si la vacuna se añadió en T0; el verde solo cuenta tras T1. T3 cierra.

## Oráculos

| Momento | Comando | Expectativa |
|---------|---------|-------------|
| Ola 0 | `fs_read` `execution_status.rs` + `cli_async.rs` | rojo documentado en `oracle-red.log` |
| Post T2 | `sddia-qa run-cargo-test --json -- -p sddia-qa --lib aut330_` | verde |
| Post T2 | `sddia-qa run-cargo-test --json -- -p sddia-qa --lib aut290_execution_status` | regresión verde |
| Post T2 | `sddia-qa run-cargo-test --json -- -p execute-process --lib aut321_` | resume blocked sigue permitido |
| Post T3 | rebuild `sddia-qa` + `verify-compiled-capsules --json` | KA-TOR-01 |
| Post T3 | porcelain entrega vía git-manager | alcance AC-5 |

## Cruce RBAC

| `delegates_to` | Contexto | Tekton |
|----------------|----------|--------|
| `agent:tekton` | n/a (agente) | ejecutor de la fase Ejecución |
| `skill:filesystem-manager` | `filesystem-ops` | permitido |
| `skill:git-manager` | `source-control` | permitido |
| `skill:shell-executor` | `system-operations` | permitido (cargo / sddia-qa en host) |

## Invariantes

- Artefactos del piloto sólo vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager`.
- KM / `docs/todos/`: sólo `agent:cumulo` o `Kaizen_Alert_Required`.
- No tocar `cli_async.rs`, `sddia-core`, `sddia-io`, `lancedb-memory-adapter`.
- `run_resume` permanece SSOT de reanudabilidad; QA solo proyecta.
- `blocked` sigue no cancelable.
