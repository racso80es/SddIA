---
feature_name: aut-185-dcc-fail-closed-early-abort
created: "2026-12-07"
process: feature
purpose: Blueprint de ejecución — corte temprano fail-closed en delivery_close::run (AUT-185)
phases:
  - id: ola0-red-oracles-baseline
    status: pending
  - id: halt-wire-and-helpers
    status: pending
  - id: tests-gates-close
    status: pending
branch_name: feat/aut-185-dcc-fail-closed-early-abort
persist_ref: docs/features/aut-185-dcc-fail-closed-early-abort
tracker_ref: AUT-185
document_id: PBI-CORE-DCC-FAIL-CLOSED-EARLY-ABORT
related:
  - AUT-38
  - AUT-130
  - AUT-143
execution_id: "2bcf6dda-24f1-495a-91a3-fb716b922da3"
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Plan — aut-185-dcc-fail-closed-early-abort (`AUT-185`)

Blueprint alineado a `spec.md` y laudos `L-SCOPE-HALT`…`L-SCOPE-OUT`. Esfuerzo **S**. Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md`.

## Fases declarativas

```yaml
phases:
  - id: ola0-red-oracles-baseline
    name: "Ola 0 — baseline hermético y oráculos en rojo"
    status: pending
    intent: "Evidencia skill:git-manager; demostrar que aduana previa blocked no corta el bucle hoy; capturar asserts AC-1/AC-2 en rojo → oracle-red.log antes de genoma productivo."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: halt-wire-and-helpers
    name: "Halt unificado + helpers + nota códice"
    status: pending
    intent: "Implementar halt_reason / dcc_pre_remote_phase / dcc_early_abort_reason / dcc_skip_report en delivery_close::run; preservar prior_push_not_ok para suite/push; nota fail-closed en delivery-close-cycle.md sin tocar phases[]; vacunas AC-1..AC-4."
    delegates_to: ["agent:tekton"]
  - id: tests-gates-close
    name: "Suite verde + gates + cierre documental"
    status: pending
    intent: "AC-1..AC-5 verdes vía sddia-qa run-cargo-test --lib; KA-TOR-01 simbólica limpia; implementation/execution; Argos validacion; Git skill:git-manager; sin docs/todos/ desde Tekton/Argos."
    delegates_to: ["agent:tekton", "agent:argos"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0 (Ola 0)** | Baseline: `halt_after_push` solo suite/push; redactar `oracle-red.log` con caso «Aduana evolution blocked → hoy aún ejecuta/permite fases posteriores»; worktree hermético. | AC-1, AC-2 (rojo) |
| **T1** | Wire en `delivery_close.rs` según `spec.md` §1 (preferencia halt unificado; fallback dual-flag OK); helpers; nota operativa en `delivery-close-cycle.md` **sin** mutar array `phases`; tests AC-1..AC-4. | AC-1…AC-4, AC-3 regresión |
| **T2** | Suite `--lib` completa; `sddia-qa run-cargo-test`; `KA-TOR-01`; `implementation.md` / `execution.md`; Argos `validacion.md`; commits `skill:git-manager`; **no** semillas `docs/todos/`. | AC-5, métrica |

## Oráculos por ola

| Momento | Comando / prueba | Expectativa |
|---------|------------------|-----------|
| Ola 0 (rojo) | Test/harness o asserts documentados: pre-remote blocked no produce skips `prior_aduana_not_ok:*` hoy | fallo → `oracle-red.log` |
| Post T1 | `sddia-qa run-cargo-test` filtros `delivery_close` / early-abort / `prior_aduana` | AC-1..AC-4 verdes; suite/push siguen `prior_push_not_ok` |
| Post T2 | Suite + `KA-TOR-01` | verdes; `validacion.md` ok |

## Orden y dependencias

```text
T0 → T1 → T2
```

- Related **AUT-38 / AUT-130 / AUT-143**: no bloquean forja; **no** mutar semántica de sus gates — solo control de flujo post-bloqueo.
- Esfuerzo S: preferir cambio localizado en el bucle de `run`; no extraer módulo nuevo salvo necesidad de testabilidad.

## Invariantes de ejecución

- Materialización de artefactos del piloto **solo** vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager` (sin bypass raw destructivo).
- KM / `docs/todos/`: solo `agent:cumulo` o evento `Kaizen_Alert_Required` (Tekton/Argos no escriben TODOs).
- No reabrir `L-SCOPE-HALT`…`L-SCOPE-OUT`.
- Oráculo mecánico en rojo en Ola 0 antes de cambios productivos (`KZ-PRM-01`).
- Reasons canónicos: `prior_aduana_not_ok:<phase_name>` (aduana previa ≠ suite) y `prior_push_not_ok` (suite/push).
- 0 push / PR / `PullRequest_Presented` tras corte por aduana previa.
- No reordenar fases del códice; no recalc `hash_signature` salvo que `phases` cambien (no deben).
