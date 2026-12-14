---
feature_name: aut-232-terminal-verdict-telemetry-relay
created: "2026-12-14"
process: bug-fix
purpose: Blueprint — AwaitingAgents telemetría + active-executions + exit pre-DCC (AUT-232)
phases:
  - id: t0-baseline-red
    status: done
  - id: t1-telemetry-contract
    status: done
  - id: t2-executor-active
    status: done
  - id: t3-exit-rollup
    status: done
  - id: t4-verify-seal
    status: done
branch_name: fix/aut-232-terminal-verdict-telemetry-relay
persist_ref: docs/fixes/aut-232-terminal-verdict-telemetry-relay
tracker_ref: AUT-232
document_id: PBI-FIX-TERMINAL-VERDICT-TELEMETRY-RELAY
execution_id: "40d05fd6-d6cf-43e7-bdf8-05e9e85d444c"
agent: dedalo
phase: diseno-fix
status: blueprint-ready
effort_est: M
value_class: BLINDAJE
depends_on:
  - AUT-229
norm_ref: features-documentation-pattern
---

# Plan — AUT-232 terminal verdict / telemetry relay

Blueprint alineado a `spec.md`. Esfuerzo **M**. Sin genoma nuevo. Una ola ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md` / `implementation.md`.

## Fases declarativas

```yaml
phases:
  - id: t0-baseline-red
    name: "T0 — baseline hermético + oráculos en rojo (KZ-PRM-01)"
    status: done
    intent: >
      Evidencia tip (baseline 7717948c / HEAD de rama); porcelain limpio de
      ruido no-AUT-232; materializar oracle-red.log bajo persist_ref con fallos
      esperados de vacunas aut232_* / asserts AwaitingAgents aún ausentes;
      correr oráculos listados en rojo sin mutar producto.
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: t1-telemetry-contract
    name: "T1 — DTO AwaitingAgents + schema + map/derive"
    status: done
    intent: >
      Añadir ProcessExecutionStatusDto::AwaitingAgents; actualizar
      sddia.process.execution-telemetry.schema.json; implementar D2–D3 en
      execution_telemetry_build; vacunas T-MAP-* / T-DER-*.
    delegates_to: ["agent:tekton"]
  - id: t2-executor-active
    name: "T2 — active-executions awaiting_agents ante prior_agent_phase_not_executed"
    status: done
    intent: >
      Corregir idx_status/final_status (D4); vacuna T-ACT-1; no romper
      stop_after ni interrupted.
    delegates_to: ["agent:tekton"]
  - id: t3-exit-rollup
    name: "T3 — L-EXIT (D5) + consumidores sddia-telemetry-rollup"
    status: done
    intent: >
      Preservar t2_* neutrales; cubrir unattended/validacion exit!=0;
      fixtures AwaitingAgents en rollup (D6); suites --lib verdes.
    delegates_to: ["agent:tekton"]
  - id: t4-verify-seal
    name: "T4 — build release -D warnings + seal LIVE_ORGANS + KA-TOR-01 + docs"
    status: done
    intent: >
      Build acotado (sddia-io, rollup, execute-process, sddia-qa + órganos
      stale); seal write_genome:false write_witness:true; verify-compiled-capsules
      --json (AC-6); implementation.md + execution.md.
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
```

## Orden

**T0 → T1 → T2 → T3 → T4**. No adelantar producto antes de `oracle-red.log`.

## Oráculos por ola

| Ola | Comando / check |
|-----|-----------------|
| T0 | `sddia-qa run-cargo-test -- -p sddia-io --lib execution_telemetry_build::` (+ asserts rojos documentados); tip git vía `skill:git-manager` |
| T1 | mismos tests → verde en T-MAP/T-DER |
| T2 | `sddia-qa run-cargo-test -- -p execute-process --lib executor::` |
| T3 | `phase_terminal::` + `sddia-telemetry-rollup --lib` |
| T4 | build release acotado; `--seal-capsules`; `verify-compiled-capsules --json` |

## RBAC / delegación

Fases delegan en `agent:tekton` y `tool:sddia-qa` bajo contextos `ecosystem-evolution` / `filesystem-ops` / `quality-assurance` del proceso `bug-fix`. Sin cápsulas fuera de índice.

## Entregables documentales (post-diseño)

| Artefacto | Responsable |
|-----------|-------------|
| `implementation.md` | Tekton (T1–T4) |
| `execution.md` | Tekton (oráculos + commits) |
| `validacion.md` | Argos |
| `oracle-red.log` | Tekton T0 |
