---
feature_name: aut-163-telemetry-rollup-w1-contracts
created: "2026-12-04"
process: feature
purpose: Blueprint de ejecución Ola 0 — ProcessExecutionTelemetry + REF v1.2.0 + ledger telemetryRoot + Filtro A
phases:
  - ola0-red-oracles-and-hermetic-baseline
  - contracts-execution-telemetry-schema-parity
  - builders-friction-llm-status-pure
  - wire-thermodynamic-ref-v120-ledger
  - compatibility-gates-close
branch_name: feat/aut-163-telemetry-rollup-w1-contracts
persist_ref: docs/features/aut-163-telemetry-rollup-w1-contracts
tracker_ref: AUT-163
document_id: PBI-CORE-TELEMETRY-ROLLUP-W1-CONTRACTS
depends_on:
  - AUT-158
  - AUT-159
related:
  - MAN-30
  - MAN-47
  - MAN-27
execution_id: "0af9e8c9-a5d6-4da3-a88b-abd495536d26"
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Plan — aut-163-telemetry-rollup-w1-contracts (`AUT-163`)

Blueprint alineado a `spec.md` y laudos `L-CONTRACT`..`L-SCOPE`. Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md`.

## Fases declarativas

```yaml
phases:
  - id: ola0_red_oracles
    name: "Ola 0 — baseline hermético y oráculos en rojo"
    intent: "Registrar baseline limpio y capturar fallo esperado AC-SCHEMA..AC-GATES en oracle-red.log antes de genoma productivo."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: contracts_execution_telemetry
    name: "Contrato ProcessExecutionTelemetry + catálogo + x-sddia"
    intent: "Schema Draft 2020-12 sddia.process.execution-telemetry 1.0.0; DTOs en sddia-io; fila contracts-contract.md; emit/paridad verify-contracts-parity; cabecera x-sddia."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: pure_builders
    name: "Builders puros — FrictionCode, LlmUsage, status/phases"
    intent: "map_friction_code table-driven; build_llm_usage_from_provider (Filtro A); derive_process_execution_status + proyección phases[] en phase_terminal; cero reloj/FS/bus en DTOs."
    delegates_to: ["agent:tekton"]
  - id: wire_peaje_ledger
    name: "thermodynamic — REF v1.2.0 + ledger telemetryRoot"
    intent: "Adjuntar execution_telemetry en run (!is_exempt); bump raw-execution-finished.md 1.2.0; paths.telemetryRoot + persistencia atómica fail-soft; captura usage sin unwrap_or(0) hacia el DTO; MAN-30."
    delegates_to: ["agent:tekton"]
  - id: compat_gates_close
    name: "Compat suscriptores + gates + cierre documental"
    intent: "AC-COMPAT/AC-GATES verdes; implementation/execution/validacion; Git solo skill:git-manager; cero docs/todos desde Tekton/Argos."
    delegates_to: ["agent:tekton", "agent:argos"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0 (Ola 0)** | Baseline hermético (evidencia `skill:git-manager`); stubear tests/oráculos AC-SCHEMA..AC-GATES; capturar rojo en `oracle-red.log` **antes** de schema/builders/peaje productivos. | AC-SCHEMA..AC-GATES |
| **T1** | Schema `sddia.process.execution-telemetry` 1.0.0 + `x-sddia`; DTOs `ProcessExecutionTelemetryDto` / `PhaseTelemetryDto` / `LlmUsageDto` / `FrictionCode*`; fila `contracts-contract.md`; `execution_telemetry_emit` + catálogo/paridad. | AC-SCHEMA |
| **T2** | `map_friction_code` (tabla L-FRICTION + UNCLASSIFIED); `build_llm_usage_from_provider`; `derive_process_execution_status` + map phases; suite unit table-driven (sin I/O). | AC-LLM-NULL, AC-FRICTION, AC-PHASES |
| **T3** | `thermodynamic::run`: construir DTO + `payload.execution_telemetry`; bump evento v1.2.0; `cumulo.paths.json` `telemetryRoot`; ledger atómico fail-soft; cablear samples de usage reales; **prohibido** alimentar DTO desde `unwrap_or(0)` del recibo legado. | AC-EMIT, AC-LEDGER, AC-LLM-NULL |
| **T4** | Smoke/compat `radamanto-batch` + `telemetry-compliance-audit` con payload v1.2.0; `gate-entity-no-anemia` + `audit-eda-coverage --scan`; `implementation.md` / `execution.md`; Argos `validacion.md`; Git `skill:git-manager`; sin semillas `docs/todos/`. | AC-COMPAT, AC-GATES, global |

## Oráculos por ola

| Momento | Comando | Expectativa |
|---------|---------|-------------|
| Ola 0 (rojo) | `sddia-qa verify-contracts-parity --json` (schema ausente) + tests builder/peaje ausentes o fallidos | fallo documentado → `oracle-red.log` |
| Post T1 | `sddia-qa verify-contracts-parity --json` | `ok: true` para `sddia.process.execution-telemetry` |
| Post T2 | `cargo test -p sddia-io` / `-p execute-process` (módulos friction/llm/status) | verde; null≠0; mapeos friction; stop_after/blocked |
| Post T3 | `cargo test -p execute-process` (suite peaje/ledger) | REF con `execution_telemetry`; I/O fail no muta exit |
| Post T4 | Suites radamanto/compliance + gates anemia/eda-coverage | verdes; `violation_count: 0`; `orphan_count: 0` |
| Cierre | Diff MAN-30 (builders puros fuera del decision soup) + `validacion.md` | Argos ok |

## Orden y dependencias

```text
T0 → T1 → T2 → T3 → T4
```

- `T1` (schema/paridad) debe verde antes de sellar emitidores con el bloque tipado.
- `T2` puede avanzar en paralelo al esqueleto de T1 tras T0, pero los tests de serialización schema-lock requieren T1.
- `T3` depende de DTOs + builders estables.
- `T4` solo tras T3 verde.
- Prerrequisitos: AUT-158 mergeado; AUT-159 (`loop_detected` / `PROCESS_FRACTURED_LOOP`) — si aún en vuelo, mapear el literal y dejar el oráculo friction listo; no bloquear schema.

## Invariantes de ejecución

- Materialización de artefactos del piloto **solo** vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager` (sin bypass raw destructivo).
- KM / `docs/todos/`: solo `agent:cumulo` o evento `Kaizen_Alert_Required`.
- No reabrir `L-CONTRACT`..`L-SCOPE`; Filtro A absoluto en `LlmUsage`; rutas solo cumulo.
- Oráculo mecánico en rojo en Ola 0 antes de cambios productivos (`KZ-PRM-01`).
- Emisión exclusiva `eda://telemetry/`; `execution_telemetry` opcional en REF v1.2.0; suscriptores compatibles sin reescritura funcional.
- Ledger fail-soft (`THERMODYNAMIC-TOLL-EMERGENCY`) sin alterar `exitCode`.
- El recibo `telemetry_receipt` legado **no** es SSOT del contrato tipado.
