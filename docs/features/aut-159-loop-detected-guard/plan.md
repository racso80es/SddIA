---
feature_name: aut-159-loop-detected-guard
created: "2026-12-03"
process: feature
purpose: Blueprint de ejecución Ola 0 — LoopFingerprint + StateDigestPort + corte loop_detected sobre sddia-process-guard
phases:
  - ola0-red-oracles-and-hermetic-baseline
  - contracts-loop-fingerprint-and-fractured-1-1
  - guard-state-digest-record-step-loop-core
  - wire-execute-process-record-step-hooks
  - integration-tests-nofire-events-di-close
branch_name: feat/aut-159-loop-detected-guard
persist_ref: docs/features/aut-159-loop-detected-guard
tracker_ref: AUT-159
document_id: PBI-CORE-LOOP-GUARD
depends_on:
  - AUT-158
related:
  - AUT-154
  - MAN-30
execution_id: "624a5adc-5c9e-453a-8a8c-63e0d659fdf4"
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Plan — aut-159-loop-detected-guard (`AUT-159`)

Blueprint alineado a `spec.md` y laudos `L-FINGERPRINT`..`L-SCOPE`. Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md`.

## Fases declarativas

```yaml
phases:
  - id: ola0_red_oracles
    name: "Ola 0 — baseline hermético y oráculos en rojo"
    intent: "Registrar baseline limpio y capturar fallo esperado AC-LOOP/AC-NOFIRE/AC-EVENTS/AC-DI en oracle-red.log antes de genoma productivo."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: contracts_loop_fingerprint
    name: "Contrato LoopFingerprint + ProcessFractured 1.1.0"
    intent: "Schema sddia.process.loop-fingerprint; bump fractured con repeated_fingerprints opcional; paridad verify-contracts-parity; actualizar process-fractured.md."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: guard_loop_core
    name: "sddia-process-guard — StateDigestPort, record_step, loop_detect"
    intent: "Puerto StateDigestPort + FakeStateDigest; record_step/StepInput; ventana N=3; presupuesto sin transición de fase; emisión loop_detected vía GuardEventSinkPort; cero std::fs/process/EDA/Git en decisión."
    delegates_to: ["agent:tekton"]
  - id: wire_execute_process
    name: "Composition root — digest adapter + hooks record_step"
    intent: "WorkspaceHashDigestAdapter (+ opcional GitTreeDigestAdapter SE); enganchar record_step tras pasos; check_fracture; corte ordenado sin destruir workspace (AUT-154); MAN-30."
    delegates_to: ["agent:tekton"]
  - id: integration_close
    name: "Tests integración + cierre documental"
    intent: "AC-LOOP/AC-NOFIRE/AC-EVENTS/AC-DI verdes; implementation/execution/validacion; Git solo skill:git-manager; cero docs/todos desde Tekton/Argos."
    delegates_to: ["agent:tekton", "agent:argos"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0 (Ola 0)** | Baseline hermético (evidencia `skill:git-manager`); stubear tests/oráculos AC-LOOP..AC-DI; capturar rojo en `oracle-red.log` **antes** de schemas/lógica productiva de bucle. | AC-LOOP..AC-DI |
| **T1** | Schema `sddia.process.loop-fingerprint` 1.0.0 + DTO `LoopFingerprintDto`; SemVer `ProcessFractured` → 1.1.0 (`repeated_fingerprints`); fila `contracts-contract.md`; catálogo/paridad; actualizar `events/domain/process-fractured.md`. | AC-EVENTS, AC-DI |
| **T2** | Extender `sddia-process-guard`: `StateDigestPort`, `FakeStateDigest`, `record_step`, `guard/loop_detect.rs`, config `N=3` + presupuesto de fase; `check_fracture` emite `LoopDetected`; suite unit (latido no reinicia streak; cambio digest no dispara). | AC-LOOP, AC-NOFIRE, AC-EVENTS, AC-DI |
| **T3** | Wiring `execute-process`: CR injecta digest adapter; hooks `record_step` + `check_fracture`; **prohibido** lógica de ventana en `src/` (MAN-30); opcional `GitTreeDigestAdapter` solo como adapter SE/CR. | AC-LOOP, AC-DI, resume AUT-154 |
| **T4** | Tests integración `execute-process` (N=3; nofire por digest; payload fractured); `implementation.md` / `execution.md`; Argos `validacion.md`; Git `skill:git-manager`; sin semillas `docs/todos/`. | AC-LOOP..AC-DI |

## Oráculos por ola

| Momento | Comando | Expectativa |
|---------|---------|-------------|
| Ola 0 (rojo) | Tests loop ausentes / fallan + schema fingerprint ausente | fallo documentado → `oracle-red.log` |
| Post T1 | `sddia-qa verify-contracts-parity --json` | `ok: true` para `sddia.process.loop-fingerprint` + fractured 1.1.0 |
| Post T2 | `cargo test -p sddia-process-guard` | verde; N=3; nofire; FakeStateDigest determinista |
| Post T3/T4 | `cargo test -p execute-process` (suite guard/loop) | detección + nofire + workspace preservado |
| Cierre | Diff MAN-30 (sin máquina de bucles en decision path EP) + `validacion.md` | AC-DI / global según Argos |

## Orden y dependencias

```text
T0 → T1 → T2 → T3 → T4
```

- `T1` debe verde (paridad schema) antes de sellar emitidores con `repeated_fingerprints`.
- `T2` depende de DTO `LoopFingerprintDto` estable.
- `T3` depende de `record_step` / `StateDigestPort` en el crate.
- `T4` solo tras T2+T3 verdes.
- Prerrequisito de producto: AUT-158 mergeado / crate `sddia-process-guard` disponible en la rama.

## Invariantes de ejecución

- Materialización de artefactos del piloto **solo** vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager` (sin bypass raw destructivo).
- KM / `docs/todos/`: solo `agent:cumulo` o evento `Kaizen_Alert_Required`.
- No reabrir `L-FINGERPRINT`..`L-SCOPE`; no acoplar Git al Core de decisión; no destruir workspace en fractura.
- Oráculo mecánico en rojo en Ola 0 antes de cambios productivos (`KZ-PRM-01`).
- `Process_Fractured` → `eda://domain/`; `fracture_kind: loop_detected`; `resumable: true` + `checkpoint_ref` + `repeated_fingerprints`.
- Latidos (`pulse`) no cuentan como progreso ni reinician la ventana.
