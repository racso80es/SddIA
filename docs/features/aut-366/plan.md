---
feature_name: aut-366
created: "2026-12-31"
updated: "2026-12-31"
process: feature
purpose: Blueprint de ejecución — ledger de telemetría para refine-item y proyección verdict/open_questions/brief en execution-status (AUT-366)
branch_name: feat/aut-366
persist_ref: docs/features/aut-366
pbi_ref: AUT-366
tracker_ref: AUT-366
execution_id: "94ebb9e8-3a8b-4f0e-83f5-b1fd7429c90f"
refinement_execution_id: "ceaaf32d-88a0-432c-be00-99c3dc1e63c5"
norm_ref: features-documentation-pattern
agent: dedalo
agent_planificador: dedalo
target_executor: tekton
phase: diseno-blueprint
status: blueprint-ready
dedalo_verdict: ok
rbac_ok: true
effort_est: S
value_class: OBSERVABILIDAD
phases:
  - id: T0
    name: Ola 0 oráculos en rojo
    status: done
    intent: Capturar oracle-red.log (refine-item sin ledger; execution-status sin open_questions/brief y verdict null en refine completed)
  - id: T1
    name: Tramo ledger del peaje en refine-item
    status: done
    intent: D-HOOK/D-LEG/D-SEAM/D-WHEN-LEDGER/D-STATE/D-DURATION/D-ERR en handlers/refine_item/run.rs + vacunas aut366_refine_ledger_*
  - id: T2
    name: Proyección RI en execution-status
    status: done
    intent: D-DETECT/D-WHEN-RI/D-RV/D-VERDICT-RI/D-OQ/D-BRIEF/D-DA2 en execution_status.rs + vacunas aut366_refine_*
  - id: T3
    name: Rebuild, sellado KA-TOR-01 y bitácora
    status: done
    intent: clippy -Dwarnings, build debug+release -p execute-process -p sddia-qa, seal, verify-compiled-capsules, regresión, humo CLI, implementation.md/execution.md
depends_on:
  - AUT-336
---

# Plan — aut-366 (`AUT-366`)

Blueprint alineado a `spec.md` (decisiones D-*) y laudos `L-*` de `clarify.md`. Esfuerzo **S**. Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md`.

## Viabilidad RBAC

| Cápsula | Contexto | Tekton |
|---------|----------|--------|
| `skill:filesystem-manager` / MCP `sddia-workspace-server` | `filesystem-ops` | permitido |
| `skill:git-manager` | `source-control` | permitido — única vía Git (**L-GIT**) |
| `skill:shell-executor` | `system-operations` | permitido (`cargo` / `sddia-qa` en host autorizado) |
| `action:execute-process` → `--seal-capsules` | runtime | post-forja (**L-CAPSULE**) |

**Prohibido:** diff en `engine/mod.rs`, `thermodynamic.rs`, `execution_telemetry_peaje.rs`, `telemetry_execution_ledger.rs`, `sddia-io`, `renamed.rs`, `load_review_verdict`, `capabilities_manifest.rs`; invocar `thermodynamic::run` desde refine-item; backfill del ledger; TODOs bajo `docs/todos/`; `--workspace` como cierre por defecto; rutas absolutas de host en JSON.

## Fases declarativas

```yaml
phases:
  - id: ola0_red
    name: "Ola 0 — oráculos en rojo"
    intent: "oracle-red.log: fs_list .SddIA/telemetry/executions/2026-12-31 sin ceaaf32d…; fs_read run.rs::run sin Instant ni ledger; fs_read execution_status.rs success_payload sin open_questions/brief; CLI execution-status ceaaf32d… (verdict null) y telemetry-execution ceaaf32d… (NOT_FOUND) si el binario es invocable."
    delegates_to: ["agent:tekton", "skill:filesystem-manager", "skill:shell-executor"]
  - id: refine_ledger
    name: "Tramo ledger en refine-item"
    intent: "Instant en run; RefineLedgerOutcome + emit_refine_ledger; D-ERR fail-soft relativizado; vacunas aut366_refine_ledger_*."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: status_projection
    name: "Proyección RI en execution-status"
    intent: "is_refine_item, load_refine_verdict, load_refine_brief; integración en success_payload; claves open_questions/brief siempre presentes; schema 1.0.0; vacunas aut366_refine_* y aut366_non_refine_unchanged."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: rebuild_close
    name: "Rebuild y oráculos verdes"
    intent: "clippy; build debug+release; seal; KA-TOR-01; regresión; humo CLI; implementation.md / execution.md."
    delegates_to: ["agent:tekton", "skill:shell-executor", "skill:git-manager", "action:execute-process"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0 (Ola 0)** | Baseline hermético (`KZ-PRM-03`). `oracle-red.log` bajo `persist_ref` con: ausencia de `ceaaf32d…` en ledger del día; extracto de `run.rs::run` (L479–L540) sin peaje; extracto de `success_payload` (L308–L345) sin `open_questions`/`brief`; CLI vivo si invocable (`execution-status` → `verdict: null`; `telemetry-execution` → `NOT_FOUND`). Si el CLI no es invocable desde el canal autorizado, dejarlo escrito; las vacunas en rojo bastan. | AC-1, AC-2 (rojo) |
| **T1** | `handlers/refine_item/run.rs`: spec §2.1 y §4.1. Vacunas `aut366_refine_ledger_completed_seam`, `_failed_via_run`, `_skips_awaiting`, `_error_fail_soft` (sembrar `SddIA/core/cumulo.paths.json`; localizar registro por escaneo de día). Regresión `aut351_`, `aut346_`, `envelope_phases_tests`. | AC-1, AC-5, AC-6 |
| **T2** | `execution_status.rs`: spec §2.2 y §4.2. Vacunas de spec §6.1 lado `sddia-qa`. Regresión `aut290_`, `aut330_`, `aut336_`, `aut345_`. | AC-2, AC-3, AC-4, AC-5, AC-6 |
| **T3** | Secuencia spec §7. `verify-compiled-capsules` guiado por salida (dependientes stale de `execute-process` se reconstruyen y resellan según lista emitida, no por número fijo). Humo CLI AC-2 sobre `ceaaf32d…`; humo AC-1 solo si hay refine real autorizado post-rebuild. `implementation.md` / `execution.md`. Git solo git-manager. Cero `docs/todos/`. | AC-1..AC-7 |

## Orden

```text
T0 → (T1 ∥ T2) → T3
```

T0 es puerta. T1 y T2 son independientes (crates distintos, sin contrato compartido nuevo) y pueden forjarse en cualquier orden; el verde solo cuenta tras ambos. T3 cierra.

## Oráculos por ola

| Momento | Comando / prueba | Expectativa |
|---------|------------------|-------------|
| Ola 0 | `fs_list` ledger + `fs_read` fuentes + CLI si invocable | rojo → `oracle-red.log` |
| Post T1 | `sddia-qa run-cargo-test --json -- -p execute-process --lib aut366_` | verde |
| Post T1 | idem `aut351_`, `aut346_` | regresión verde |
| Post T2 | `sddia-qa run-cargo-test --json -- -p sddia-qa --lib aut366_` | verde |
| Post T2 | idem `aut290_`, `aut330_`, `aut336_`, `aut345_` | regresión verde |
| Post T3 | clippy `-D warnings`; build debug+release; seal; `verify-compiled-capsules --json` | `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` |
| Post T3 | `capabilities-manifest --json` | `io_contracts` `sddia.qa.execution-status.output/1.0.0` |
| Post T3 | `execution-status --json --execution-id ceaaf32d-88a0-432c-be00-99c3dc1e63c5` | `verdict: "refined"`, `open_questions: []`, `brief` whitelist; 0 abs host. Si ya no está indexado, vacunas cierran; no inventar CLI. |
| Post T3 | Barrera P7 | verde |

## Invariantes de ejecución

- Materialización del piloto **solo** vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager`.
- KM / `docs/todos/`: solo `agent:cumulo` o `Kaizen_Alert_Required` (candidatos D-LLM y D-LEDGER-STATUS de spec §8 no se materializan aquí).
- No reabrir `L-MISSION`…`L-STOP`.
- Oráculo en rojo antes de cambios productivos (`KZ-PRM-01`).
- Fail-soft del ledger: el envelope de refine-item solo puede ganar `data.execution_telemetry_ledger_error`.
- `execution-status` solo lectura; schema 1.0.0 aditivo; centinelas `null`.
- `file_name.len() <= 128` B en tests que escriben ficheros.
- Verdad objetiva: sin corrida autorizada → no inventar APTO.

## Riesgos y mitigaciones

Ver `spec.md` §9. Adicional de planificación: si `sddia-qa run-cargo-test` no es invocable desde el canal autorizado, Tekton lo declara en `execution.md` y no marca AC-6 verde.

## Veredicto Dedalo

`dedalo_verdict: ok` — plan listo para instanciación Tekton.
