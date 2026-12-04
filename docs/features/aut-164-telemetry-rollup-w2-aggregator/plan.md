---
feature_name: aut-164-telemetry-rollup-w2-aggregator
created: "2026-12-04"
process: feature
purpose: Blueprint de ejecución Ola 2 — sddia-telemetry-rollup + CLI sddia-qa telemetry-rollup (ítem/ventana determinista)
phases:
  - ola0-red-oracles-and-hermetic-baseline
  - crate-skeleton-ports-fakes
  - pure-aggregators-item-window
  - wire-sddia-qa-cli-ledger-adapter
  - determinism-gates-close
branch_name: feat/aut-164-telemetry-rollup-w2-aggregator
persist_ref: docs/features/aut-164-telemetry-rollup-w2-aggregator
tracker_ref: AUT-164
document_id: PBI-CORE-TELEMETRY-ROLLUP-W2-AGGREGATOR
depends_on:
  - AUT-163
related:
  - MAN-30
  - MAN-47
  - AUT-158
  - AUT-159
  - MAN-59
execution_id: "354b4142-9ebc-4ed3-9778-f5c3134d35f3"
refinement_execution_id: "bdb31185-1815-48bf-bbdd-b4c665e4a5d8"
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Plan — aut-164-telemetry-rollup-w2-aggregator (`AUT-164`)

Blueprint alineado a `spec.md` y laudos `L-CRATE`..`L-SCOPE`. Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md`.

## Fases declarativas

```yaml
phases:
  - id: ola0_red_oracles
    name: "Ola 0 — baseline hermético y oráculos en rojo"
    intent: "Registrar baseline limpio y capturar fallo esperado AC-CRATE..AC-ALIGN en oracle-red.log antes de genoma productivo (crate/subcomando ausentes)."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: crate_skeleton_ports
    name: "Crate sddia-telemetry-rollup — skeleton + puertos + fakes"
    intent: "Alta engine/sddia-telemetry-rollup + default-members; traits TelemetrySource/RollupOutput/KaizenSignalSink; Fake*; reuso ClockPort/FakeClock; reexport opcional process-guard; cero FS en engine/."
    delegates_to: ["agent:tekton"]
  - id: pure_aggregators
    name: "Agregadores puros — percentiles, rework, Pareto, LLM coverage"
    intent: "Implementar L-PCTL/L-REWORK/L-PARETO/L-LLM + Item/Window reports; suite 100% in-memory <1ms/test; Kaizen sink no invocado en feliz."
    delegates_to: ["agent:tekton"]
  - id: wire_cli_ledger
    name: "Composition root sddia-qa — telemetry-rollup + ledger FS"
    intent: "Módulo telemetry_rollup.rs + dispatch/usage; LedgerFsTelemetrySource vía cumulo telemetryRoot; SystemClock solo en CR; envelope JSON estable; fixture ledger real."
    delegates_to: ["agent:tekton"]
  - id: determinism_gates_close
    name: "Determinismo + gates + cierre documental"
    intent: "AC-DET/AC-INDEX/AC-ALIGN verdes; verify-compiled-capsules; sin tools/index; sin tocar execute-process; implementation/execution/validacion; Git skill:git-manager."
    delegates_to: ["agent:tekton", "agent:argos"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0 (Ola 0)** | Baseline hermético (evidencia `skill:git-manager`); stubear/oráculos: crate ausente, `sddia-qa telemetry-rollup` → comando desconocido; capturar rojo en `oracle-red.log` **antes** de scaffold productivo. | AC-CRATE..AC-ALIGN |
| **T1** | Scaffold `SddIA/engine/sddia-telemetry-rollup/` (`Cargo.toml`, `lib.rs`, `ports/`, `testing/`, `types/`); alta `default-members`; deps `sddia-io` + `sddia-process-guard`; fakes `FakeTelemetrySource` / `FakeRollupOutput` / `FakeKaizenSignalSink`; opcional `pub use` Clock/FakeClock en process-guard. | AC-CRATE, AC-PORTS |
| **T2** | `percentiles` nearest-rank; `rework_ratio` (unión failed/blocked ∪ re-ejecuciones); Pareto score; `llm_coverage` sin estimar unavailable; `TelemetryRollupEngine::run`; tests table-driven n=1/par/impar, rework, Pareto orden, LLM coverage, empty source, sink vacío. | AC-TEST, AC-EMPTY, AC-DET (motor), parcial ITEM/WINDOW |
| **T3** | `sddia-qa`: `telemetry_rollup.rs` + match/`usage`; adapters ledger FS + stdout JSON + `SystemClock` en CR; deps Cargo; corridas `--tracker-ref` / `--since/--until --json` sobre `.SddIA/telemetry/executions` fixture; envelope `success`/`exitCode`/`report`. | AC-ITEM, AC-WINDOW, AC-EMPTY |
| **T4** | Assert byte-a-byte doble run; `verify-compiled-capsules --json`; confirmar **no** diff `execute-process/src/` ni `tools/index.md`; `implementation.md` / `execution.md`; Argos `validacion.md`; Git `skill:git-manager`; sin semillas `docs/todos/`. | AC-DET, AC-INDEX, AC-ALIGN, global |

## Oráculos por ola

| Momento | Comando | Expectativa |
|---------|---------|-------------|
| Ola 0 (rojo) | `cargo test -p sddia-telemetry-rollup` (paquete inexistente) + `sddia-qa telemetry-rollup --json` | fallo documentado → `oracle-red.log` |
| Post T1 | `cargo test -p sddia-telemetry-rollup` (smoke compile + fakes) | compila; miembros listados |
| Post T2 | `cargo test -p sddia-telemetry-rollup` | verde; <1 ms/test; percentiles/rework/Pareto/LLM |
| Post T3 | `sddia-qa telemetry-rollup --tracker-ref AUT-163 --json` y ventana ISO sobre ledger local | `exitCode: 0`; JSON estable; vacíos sin error |
| Post T4 | Doble invocación idéntica; `verify-compiled-capsules --json`; diff MAN-30 | byte-eq; `stale_count: 0` si aplica; sin `execute-process/src/` |
| Cierre | `validacion.md` Argos | ok |

## Orden y dependencias

```text
T0 → T1 → T2 → T3 → T4
```

- `T1` debe existir como crate compilable antes de llenar agregadores.
- `T2` no requiere ledger real (solo fakes).
- `T3` depende de engine estable + DTOs de report.
- `T4` solo tras T3 verde.
- Prerrequisito: **AUT-163** (schema + ledger + `telemetryRoot`) mergeado / disponible en el árbol de trabajo.
- AUT-158/159: solo reuso de `ClockPort`/`FakeClock` y calibración **futura** de umbrales — **no** mutar configs en esta ola.

## Invariantes de ejecución

- Materialización de artefactos del piloto **solo** vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager` (sin bypass raw destructivo).
- KM / `docs/todos/`: solo `agent:cumulo` o evento `Kaizen_Alert_Required`.
- No reabrir `L-CRATE`..`L-SCOPE`; Filtro A absoluto (no estimar `unavailable`; no `est_cost_usd` sintético).
- Oráculo mecánico en rojo en Ola 0 antes de cambios productivos (`KZ-PRM-01`).
- Cero lógica nueva en `SddIA/engine/execute-process/src/` (MAN-30).
- Vía CLI única `sddia-qa`; sin cápsula dedicada ni fila en `tools/index.md`.
- `KaizenSignalSinkPort` inyectado pero no emitido en caminos felices (Ola 3).
- Contrato ventana §3.3 de `spec.md` = fuente bloque D para MAN-47 (consumidor no implementado aquí).
