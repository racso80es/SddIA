---
feature_name: aut-230-signal-pgid-telemetry-foreground
created: "2026-12-12"
process: bug-fix
purpose: Blueprint de ejecución — señales async-safe, kill -pgid, telemetría foreground, timeouts MCP/stdin (AUT-230)
phases:
  - id: t0-baseline-red
    status: pending
  - id: t1-signals-wait
    status: pending
  - id: t2-io-timeouts
    status: pending
  - id: t3-terminal-dump
    status: pending
  - id: t4-verify-close
    status: pending
branch_name: fix/aut-230-signal-pgid-telemetry-foreground
persist_ref: docs/fixes/aut-230-signal-pgid-telemetry-foreground
tracker_ref: AUT-230
document_id: PBI-FIX-SIGNAL-PGID-TELEMETRY-FOREGROUND
execution_id: "376083b3-72e6-4548-b26a-6aa9e76fdf83"
agent: dedalo
phase: diseno-fix
status: blueprint-ready
effort_est: M
value_class: BLINDAJE
norm_ref: features-documentation-pattern
---

# Plan — AUT-230 signal / PGID / telemetría foreground

Blueprint alineado a `spec.md` y laudos `clarifications.md`. Esfuerzo **M**. Sin genoma nuevo. Una ola ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md` / `implementation.md`.

## Fases declarativas

```yaml
phases:
  - id: t0-baseline-red
    name: "T0 — baseline hermético + oráculos en rojo + vigilancia AUT-193"
    status: pending
    intent: >
      Evidencia skill:git-manager; capturar nombres exactos de las 2 vacunas rojas
      conocidas de linaje AUT-193 en execute-process --lib; materializar
      oracle-red.log / notas en execution.md para aut230_* (rojo esperado);
      no mutar productivos aún.
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: t1-signals-wait
    name: "T1 — process_signals + wait cooperativo"
    status: pending
    intent: >
      Módulo process_signals (sigaction + átomos); WaitChildOutcome;
      sondeo 50ms + kill_process_group; install en run_main; vacunas T-SIG-*.
    delegates_to: ["agent:tekton"]
  - id: t2-io-timeouts
    name: "T2 — timeouts MCP smoke + stdin CLI"
    status: pending
    intent: >
      smoke_mcp_stdio_server con setpgid + presupuesto + kill;
      stdin execute_cli_subcommand acotado; T-MCP-1 / T-STDIN-1.
    delegates_to: ["agent:tekton"]
  - id: t3-terminal-dump
    name: "T3 — executor + phase_terminal interrupted"
    status: pending
    intent: >
      Corte de fases; status interrupted + PROCESS_INTERRUPTED;
      flush_active ≠ running; peaje + execution_report; first_causal_failure;
      T-PT-1 / T-EX-1.
    delegates_to: ["agent:tekton"]
  - id: t4-verify-close
    name: "T4 — suite --lib + build release + KA-TOR-01 + docs"
    status: pending
    intent: >
      sddia-qa run-cargo-test filtros aut230_/módulos; cargo build --release
      -p execute-process -p sddia-qa; KA-TOR-01 write_genome=false
      write_witness=true; implementation/execution; Argos validacion;
      sin docs/todos/ desde Tekton/Argos; sin --workspace.
    delegates_to: ["agent:tekton", "agent:argos"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0** | Baseline + listar 2 vacunas rojas AUT-193 + `oracle-red.log` para `aut230_*` | AC-7 (vigilancia) |
| **T1** | `process_signals` + `wait_child` cooperativo + install `main` + T-SIG-* | AC-1, AC-2, AC-3 |
| **T2** | MCP smoke + stdin timeouts + kill `-pgid` + T-MCP/STDIN | AC-6 |
| **T3** | `executor` corte/flush + `phase_terminal` interrupted + T-PT/EX | AC-4, AC-5 |
| **T4** | `--lib` verde (nuevas); build release acotado; KA-TOR-01; docs cierre | AC-7, AC-8 |

## Oráculos por ola

| Momento | Comando | Expectativa |
|---------|---------|-------------|
| T0 | `sddia-qa run-cargo-test -- -p execute-process --lib aut230_` (si ya stub) o asserts documentados en rojo | rojo → `oracle-red.log`; anotar 2 rojos AUT-193 |
| Post T1 | `… --lib process_signals::` / `… agent_runtime::` filtro wait/interrupt | T-SIG-* verde |
| Post T2 | filtro smoke/stdin `aut230_` | T-MCP-1, T-STDIN-1 verde |
| Post T3 | `… --lib phase_terminal::` / `executor::` + `aut230_` | T-PT-1, T-EX-1 verde |
| T4 | filtros anteriores + `cargo build --release -p execute-process -p sddia-qa` + KA-TOR-01 | AC-7/8; `validacion.md` |

## Orden y dependencias

```text
T0 → T1 → T2 → T3 → T4
```

- **T2** puede solaparse con finales de T1 si wait API ya estable; preferencia serial M para un PR limpio.
- **T3** requiere API `Interrupted` de T1 y preferiblemente códigos de T2 para caminos stdin.
- Related AUT-154 / EV-AUD-005: no revertir; solo extender.
- AUT-193 vacunas rojas: **no** fix en este PR (L-AUT193-VIGILANCE).

## Fricciones conocidas (Tiempo 2)

| Fricción | Mitigación |
|----------|------------|
| 2 vacunas rojas preexistentes linaje AUT-193 en `execute-process --lib` | Nombrarlas en T0; excluir de veredicto AUT-230; no “arreglar” de pasada. |
| Shell/`cargo` crudo vs Cerbero | Solo `sddia-qa run-cargo-test` + build packages explícitos. |
| Señales reales en proceso de test | Inyectar `AtomicBool`; nunca `kill(getpid(), SIGINT)` en el harness. |
| `--workspace` / rebuild masivo | Prohibido; solo `-p execute-process -p sddia-qa`. |
| KM `docs/todos/` | Tekton/Argos no escriben; Cumulo / evento Kaizen. |

## Invariantes de ejecución

- Artefactos del piloto **solo** MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager`.
- No inventar éxito de oráculos sin stdout/evidencia.
- No reabrir laudos L-* sin `clarifications.md` actualizado.
- Fase design **cerrada**: esta ola Dedalo no edita `.rs` ni ejecuta `cargo`.
