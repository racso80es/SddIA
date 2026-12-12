---
feature_name: aut-233-process-guard-live-watchdog-proc
created: "2026-12-12"
process: bug-fix
purpose: Blueprint — watchdog vivo, sonda /proc, anti falsa fractura, telemetría (AUT-233)
phases:
  - id: t0-baseline-red
    status: done
  - id: t1-proc-probe-registry
    status: done
  - id: t2-live-watchdog
    status: done
  - id: t3-nofire-telemetry
    status: done
  - id: t4-verify-close
    status: done
branch_name: fix/aut-233-process-guard-live-watchdog-proc
persist_ref: docs/fixes/aut-233-process-guard-live-watchdog-proc
tracker_ref: AUT-233
document_id: PBI-FIX-PROCESS-GUARD-LIVE-WATCHDOG-PROC
execution_id: "4410d243-fb43-411b-9054-cc8dde57554b"
agent: dedalo
phase: diseno-fix
status: blueprint-ready
effort_est: M
value_class: BLINDAJE
norm_ref: features-documentation-pattern
---

# Plan — AUT-233 process-guard watchdog vivo + sonda /proc

Blueprint alineado a `spec.md`. Esfuerzo **M**. Sin genoma nuevo. Una ola ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md` / `implementation.md`.

## Fases declarativas

```yaml
phases:
  - id: t0-baseline-red
    name: "T0 — baseline hermético + oráculos en rojo + vigilancia buffer §3.4"
    status: pending
    intent: >
      Evidencia skill:git-manager (tip b73042b9); documentar estado suite
      execute-process/sddia-process-guard --lib; materializar oracle-red.log
      para aut233_* (rojo esperado pre-forja); verificar y listar explícitamente
      los 3 rojos preexistentes conocidos del buffer §3.4 en execute-process --lib
      (ac17_git_still_requires_pbi_archived, ac7_branch_pr_full_cycle_with_comments,
      promote_verdict_after_veredicto_enables_pre_handoff_attestation) sin
      atribuirlos a AUT-233 ni falsear oráculos.
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: t1-proc-probe-registry
    name: "T1 — LinuxProcTreeProbe + ActiveChildRegistry + cableo composition/agent_runtime"
    status: pending
    intent: >
      Implementar sonda /proc; registry PGID; build_productive_guard deja de
      inyectar Empty en Linux; vacunas T-PROC-1/2.
    delegates_to: ["agent:tekton"]
  - id: t2-live-watchdog
    name: "T2 — wrap execute_phase con watchdog periódico + cancel cooperativa"
    status: pending
    intent: >
      Worker+recv_timeout(heartbeat_interval); pulse_periodic/check_fracture
      en orquestador; request_cooperative_cancel + kill -pgid (AUT-230);
      T-WD-1 / T-CANCEL-1.
    delegates_to: ["agent:tekton"]
  - id: t3-nofire-telemetry
    name: "T3 — L-NOFIRE-SUCCESS + emisión Process_Fractured + telemetría en fractura"
    status: pending
    intent: >
      Renovar/nofire post-executed; sustituir SessionEventSink solo-RAM en
      adapters/event_sink.rs por EdaGuardEventSink que publica Process_Fractured
      real vía stamp_published_event + eda_port::publish_ecst; ejecutar siempre
      thermodynamic::run + try_persist_execution_report antes de retornar en
      camino process_fractured; vacunas T-NOFIRE-* / T-EVENT-1 / T-TEL-1.
    delegates_to: ["agent:tekton"]
  - id: t4-verify-close
    name: "T4 — suites --lib + build release -D warnings + KA-TOR-01 + docs"
    status: pending
    intent: >
      sddia-qa run-cargo-test (-p sddia-process-guard --lib, -p execute-process
      --lib execution_guard::, executor::, aut233_); build acotado
      RUSTFLAGS="-D warnings" CARGO_TARGET_DIR=SddIA/target cargo build --release
      -p sddia-process-guard -p execute-process -p sddia-qa (PROHIBIDO --workspace);
      --seal-capsules --inputs (write_genome:false, write_witness:true) y KA-TOR-01
      (binary_count == crate_count, stale_count: 0, missing_count: 0, success: true);
      implementation.md / execution.md (phases_closed 1:1); Argos validacion.md;
      sin docs/todos/ desde Tekton/Argos.
    delegates_to: ["agent:tekton", "agent:argos"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0** | Baseline + `oracle-red.log` + vigilancia rojos preexistentes | AC-8 (vigilancia) |
| **T1** | `/proc` probe + registry + composition/agent_runtime + T-PROC-* | AC-1, AC-2 |
| **T2** | Watchdog wrap + cancel cooperativa + T-WD/CANCEL | AC-3, AC-6 |
| **T3** | Nofire success + `EdaGuardEventSink` (`Process_Fractured`) + peaje/report en fractura + T-NOFIRE/EVENT/TEL | AC-4, AC-5, AC-7 |
| **T4** | `--lib` verde (`sddia-process-guard`, `execution_guard::`, `executor::`, `aut233_`); build release `-D warnings` acotado; `--seal-capsules` + KA-TOR-01; docs cierre | AC-8 |

## Oráculos por ola

| Momento | Comando | Expectativa |
|---------|---------|-------------|
| T0 | `sddia-qa run-cargo-test -- -p execute-process --lib aut233_` + baseline buffer §3.4 | rojo → `oracle-red.log`; documentar 3 rojos preexistentes §3.4 sin atribuir |
| Post T1 | `sddia-qa run-cargo-test -- -p execute-process --lib execution_guard::` + `aut233_proc` | T-PROC-* verde |
| Post T2 | `sddia-qa run-cargo-test -- -p execute-process --lib aut233_` (watchdog/cancel) | T-WD-1, T-CANCEL-1 verde |
| Post T3 | `sddia-qa run-cargo-test -- -p execute-process --lib execution_guard::` + `executor::` + `aut233_` | T-NOFIRE-*, T-EVENT-1, T-TEL-1 verde |
| T4 | `sddia-qa run-cargo-test -- -p sddia-process-guard --lib` + filtros anteriores + `RUSTFLAGS="-D warnings" CARGO_TARGET_DIR=SddIA/target cargo build --release -p sddia-process-guard -p execute-process -p sddia-qa` + `--seal-capsules` (`write_genome:false, write_witness:true`) + `sddia-qa verify-compiled-capsules --json` | AC-8 (`binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`); `validacion.md` |

## Orden y dependencias

```text
T0 → T1 → T2 → T3 → T4
```

- **T2** requiere registry/probe de T1 (pids reales en heartbeat).
- **T3** puede solaparse con finales de T2 si la API de fractura en vivo ya emite; preferencia serial M.
- **AUT-230** debe permanecer verde en caminos interrupt; no revertir.
- **AUT-154** floor 2400 intacto.

## Fricciones conocidas (Tiempo 2)

| Fricción | Mitigación |
|----------|------------|
| `/proc/.../io` EACCES | Fallback CPU stat; IO=0 sin panic (spec L1). |
| Buffer §3.4: 3 rojos preexistentes en `execute-process --lib` (`ac17_git_still_requires_pbi_archived`, `ac7_branch_pr_full_cycle_with_comments`, `promote_verdict_after_veredicto_enables_pre_handoff_attestation`) | Verificar y listar literalmente en T0 / `execution.md`; excluir del veredicto AUT-233 sin falsear oráculos ni editar código ajeno. |
| Shell/`cargo` crudo vs Cerbero | Solo `sddia-qa run-cargo-test` + build packages explícitos. |
| Tests que suicidan el proceso | Inyectar átomo cancel; hijo dedicado; no `kill(getpid())`. |
| `--workspace` / rebuild masivo | Prohibido; `RUSTFLAGS="-D warnings" CARGO_TARGET_DIR=SddIA/target cargo build --release -p sddia-process-guard -p execute-process -p sddia-qa`. |
| KM `docs/todos/` | Tekton/Argos no escriben; Cumulo / evento Kaizen. |

## Invariantes de ejecución

- Artefactos del piloto **solo** MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager`.
- No inventar éxito de oráculos sin stdout/evidencia.
- Fase design **cerrada**: esta ola Dedalo no edita `.rs` ni ejecuta `cargo`.
