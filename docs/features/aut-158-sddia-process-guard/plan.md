---
feature_name: aut-158-sddia-process-guard
created: "2026-12-02"
process: feature
purpose: Blueprint de ejecución Ola 0 — sddia-process-guard + contratos Process_* + cableado ExecutionGuardPort
phases:
  - ola0-red-oracles-and-hermetic-baseline
  - contracts-events-process-heartbeat-fractured
  - crate-ports-fakes-guard-core
  - wire-execute-process-execution-guard
  - integration-tests-resume-di-close
branch_name: feat/aut-158-sddia-process-guard
persist_ref: docs/features/aut-158-sddia-process-guard
tracker_ref: AUT-158
document_id: PBI-CORE-HEARTBEAT-WATCHDOG
related:
  - AUT-154
  - MAN-30
execution_id: "dbb9dd9d-ce26-4cd7-aa48-774c534ced2f"
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Plan — aut-158-sddia-process-guard (`AUT-158`)

Blueprint alineado a `spec.md` y laudos `L-HEARTBEAT`..`L-SCOPE`. Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md`.

## Fases declarativas

```yaml
phases:
  - id: ola0_red_oracles
    name: "Ola 0 — baseline hermético y oráculos en rojo"
    intent: "Registrar baseline limpio y capturar fallo esperado AC-RENEW..AC-DI en oracle-red.log antes de genoma productivo."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: contracts_and_events
    name: "Contratos ProcessHeartbeat/ProcessFractured + defs EDA"
    intent: "Schemas Draft 2020-12, paridad verify-contracts-parity, events telemetry/domain Process_Heartbeat y Process_Fractured con cobertura EDA."
    delegates_to: ["agent:tekton", "tool:sddia-qa", "tool:entity-manager"]
  - id: guard_crate_core
    name: "Crate sddia-process-guard — puertos, FakeClock, motor"
    intent: "Crear engine/sddia-process-guard con ClockPort/ProcessTreeProbePort/HeartbeatStorePort/GuardEventSinkPort/ExecutionGuardPort; stall 300s + hard cap 14400; cero std::fs/process/SystemTime/Instant/EDA/redb en decisión."
    delegates_to: ["agent:tekton"]
  - id: wire_execute_process
    name: "Composition root — inyectar ExecutionGuardPort"
    intent: "Adapters productivos en execute-process; pulse en fase/IO/30s; check_fracture; corte ordenado sin destruir workspace (AUT-154)."
    delegates_to: ["agent:tekton"]
  - id: integration_close
    name: "Tests integración + cierre documental"
    intent: "AC-RENEW/AC-STALL/AC-EVENTS/AC-RESUME/AC-DI verdes; implementation/execution/validacion; Git solo skill:git-manager; cero docs/todos desde Tekton/Argos."
    delegates_to: ["agent:tekton", "agent:argos"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0 (Ola 0)** | Baseline hermético (evidencia `skill:git-manager`); stubear tests/oráculos AC-RENEW..AC-DI; capturar rojo en `oracle-red.log` **antes** de crate/schemas/events productivos. | AC-RENEW..AC-DI |
| **T1** | Schemas `sddia.process.heartbeat` / `sddia.process.fractured`; fila `contracts-contract.md`; `ola0_schema_catalog` + `verify-contracts-parity`; defs `events/telemetry/process-heartbeat.md` + `events/domain/process-fractured.md` vía entity-manager/emit; cobertura EDA. | AC-EVENTS, AC-DI |
| **T2** | Crear `SddIA/engine/sddia-process-guard`; puertos + `FakeClock`/fakes; `pulse`/`check_fracture`; umbral silencio 300 s + hard cap `SDDIA_HARD_CAP_SECS=14400`; escritura atómica vía puerto; suite unit DI &lt; 1 ms/test. | AC-STALL, AC-EVENTS, AC-DI |
| **T3** | Wiring en `execute-process`: composition root adapters; enganches fase/IO/tick; reacción a fractura; **prohibido** lógica pesada embebida en `src/` (MAN-30); degradar timeout de pared como política primaria documentada. | AC-RENEW, AC-RESUME, AC-DI |
| **T4** | Tests integración `execute-process` (renovación con actividad; stall rápido; workspace intacto post-fractura); `implementation.md` / `execution.md`; Argos `validacion.md`; Git `skill:git-manager`; sin semillas `docs/todos/`. | AC-RENEW..AC-DI |

## Oráculos por ola

| Momento | Comando | Expectativa |
|---------|---------|-------------|
| Ola 0 (rojo) | `cargo test -p sddia-process-guard` (crate ausente) + `sddia-qa verify-contracts-parity --json` (schemas process ausentes) + grep defs eventos | fallo documentado → `oracle-red.log` |
| Post T1 | `sddia-qa verify-contracts-parity --json` | `ok: true` para `sddia.process.*` |
| Post T2 | `cargo test -p sddia-process-guard` | verde; stall/hardcap/FakeClock deterministas |
| Post T3/T4 | `cargo test -p execute-process` (suite guard/resume) | renovación sin fractura; stall; workspace preservado |
| Cierre | Diff MAN-30 (sin lógica pesada en decision path) + `validacion.md` | AC-DI / global según Argos |

## Orden y dependencias

```text
T0 → T1 → T2 → T3 → T4
```

- `T1` (contratos/eventos) puede solaparse parcialmente con esqueleto de `T2` tras T0, pero la paridad schema debe verde antes de sellar emitidores.
- `T3` depende de `ExecutionGuardPort` estable en `T2`.
- `T4` solo tras T2+T3 verdes.

## Invariantes de ejecución

- Materialización de artefactos del piloto **solo** vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager` (sin bypass raw destructivo).
- KM / `docs/todos/`: solo `agent:cumulo` o evento `Kaizen_Alert_Required`.
- No reabrir `L-HEARTBEAT`..`L-SCOPE`; no acoplar Git/producto; no destruir workspace en fractura.
- Oráculo mecánico en rojo en Ola 0 antes de cambios productivos (`KZ-PRM-01`).
- `Process_Heartbeat` → `eda://telemetry/`; `Process_Fractured` → `eda://domain/`; `resumable: true` + `checkpoint_ref` obligatorios.
