---
feature_name: aut-290-canal-1-async-lifecycle
created: "2026-12-18"
updated: "2026-12-18"
process: feature
purpose: Blueprint de ejecución — Canal 1 Async status/resume/cancel por execution_id (AUT-290)
phases:
  - id: ola0_red_oracles_aut290
    status: done
  - id: registry_lock_lookup_pid_pgid
    status: done
  - id: async_boot_execute_process
    status: done
  - id: lifecycle_status_resume_cancel
    status: done
  - id: f5_manifest_vaccines_gates
    status: done
branch_name: feat/aut-290-canal-1-async-lifecycle
persist_ref: docs/features/aut-290-canal-1-async-lifecycle
tracker_ref: AUT-290
document_id: AUT-290
related:
  - AUT-230
  - AUT-268
  - AUT-279
  - AUT-254
execution_id: "180e9db9-e714-43ff-a02a-556c63f7f58a"
refine_execution_id: "e811899e-48e3-4c0c-8c4d-c9a0bb4e31c8"
anchor_sha: "432a194e"
effort_est: M
value_class: CAPACIDAD
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
dedalo_verdict: ok
---

# Plan — aut-290-canal-1-async-lifecycle (`AUT-290`)

Blueprint alineado a `spec.md` y laudos `L-ASYNC`…`L-NON-GOALS`. Esfuerzo **M**. Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md`.

## Fases declarativas

```yaml
phases:
  - id: ola0_red_oracles_aut290
    name: "Ola 0 — oráculos en rojo + baseline hermético"
    status: pending
    intent: "Evidencia skill:git-manager (status); demostrar ausencia de execution-status / flags --async|--resume-execution|--cancel-execution y de aut290_ --lib; capturar oracle-red.log antes de genoma productivo (KZ-PRM-01 / KZ-PRM-03)."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: registry_lock_lookup_pid_pgid
    name: "Índice seguro + shape pid/pgid"
    status: pending
    intent: "Endurecer atomic_write_json (lock exclusivo + tmp único); lookup .get(eid) validado; extender entry/bootstrap con pid/pgid/status/process_name/persist_ref/workspace_path relativo/updated_at (L-LOCK/L-LOOKUP/L-REG-BOOT)."
    delegates_to: ["agent:tekton"]
  - id: async_boot_execute_process
    name: "Despacho --async no bloqueante"
    status: pending
    intent: "Flag --async en execute-process: spawn con process_group(0), upsert fail-closed antes del ack JSON (execution_id/pid/pgid), sin bloquear al invocador; coexistir con --detach legado sin usarlo como cierre de AC-1 (L-ASYNC/L-PGID)."
    delegates_to: ["agent:tekton"]
  - id: lifecycle_status_resume_cancel
    name: "Ciclo de vida status/resume/cancel"
    status: pending
    intent: "sddia-qa execution-status fail-closed DA-2; execute-process --resume-execution (estados reanudables + hydrate AUT-279); --cancel-execution SIGTERM→gracia→SIGKILL a -pgid + ledger terminal (L-STATUS/L-RESUME/L-CANCEL)."
    delegates_to: ["agent:tekton"]
  - id: f5_manifest_vaccines_gates
    name: "F5 + vacunas Cerbero + KA-TOR-01 + cierre doc"
    status: pending
    intent: "Proyectar slug/flags/io_contracts; vacunas aut290_* TempDir; run-cargo-test --lib; verify-compiled-capsules; implementation/execution; Argos validacion; Git skill:git-manager; sin docs/todos/ desde Tekton/Argos."
    delegates_to: ["agent:tekton", "agent:argos", "tool:sddia-qa"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0 (Ola 0)** | Baseline hermético; `oracle-red.log`: sin `execution-status` / sin flags Canal 1 / filtro `aut290_` ausente o rojo. | AC-* (rojo documentado) |
| **T1** | `atomic_write_json` lock+tmp único; `lookup` `.get(eid)`; shape `pid`/`pgid`; tests concurrencia índice. | AC-5 (+ base AC-1) |
| **T2** | `--async` + bootstrap registro antes del return; ack JSON; tests boot. | AC-1 |
| **T3** | `execution-status`; `--resume-execution`; `--cancel-execution`; vacunas ciclo de vida. | AC-2, AC-3, AC-4 |
| **T4** | F5 manifiesto; Cerbero `--lib`; KA-TOR-01; `implementation.md` / `execution.md`; Argos `validacion.md`; commits `skill:git-manager`; **no** semillas `docs/todos/`. | AC-6, AC-7 (+ AC-1…AC-5 verdes) |

## Oráculos por ola

| Momento | Comando / prueba | Expectativa |
|---------|------------------|-------------|
| Ola 0 (rojo) | usage/`--help` sin Canal 1; `cargo test … aut290_`; `capabilities-manifest --json` sin `execution-status` | rojo → `oracle-red.log` |
| Post T1 | `aut290_registry_concurrency_*` + `aut290_registry_lookup_*` + aserción `file_name.len() <= 128` B (`ecryptfs`) | AC-5 |
| Post T2 | `aut290_async_boot_*` (orden upsert→ACK, `async_inputs.json`, DA-2, exclusión `--async`/`--detach`) | AC-1 |
| Post T3 | `aut290_execution_status_*` / `aut290_resume_*` / `aut290_cancel_*` (idempotencia `cancelled`, terminales fail-closed, `-pgid` sin huérfanos) | AC-2…AC-4 |
| Post T4 (secuencia obligatoria Tekton) | 1) `cargo clippy --manifest-path SddIA/Cargo.toml -p execute-process -p sddia-qa --all-targets -- -D warnings`; 2) `CARGO_TARGET_DIR=$PWD/SddIA/target cargo build --release --manifest-path SddIA/Cargo.toml -p execute-process -p sddia-qa` (NO `--workspace`); 3) `execute-process --seal-capsules --inputs '{"names":["execute-process","sddia-qa"],"write_genome":false,"write_witness":true}'` **antes** de `--lib` en paralelo; 4) `sddia-qa run-cargo-test --json -- -p execute-process --lib aut290_` + `-p sddia-qa --lib aut290_` + suites `--lib` completas de ambos crates; 5) `sddia-qa gate-eda-unit-no-real-backend --json`; 6) `sddia-qa verify-compiled-capsules --json` (`KA-TOR-01`) + `sddia-qa capabilities-manifest --json` (`45/45` `cli_flags` + `io_contracts`) | AC-6, AC-7; `0` cambios en `sddia-io`; validacion solo con evidencia |

## Orden y dependencias

```text
T0 → T1 → T2 → T3 → T4
```

- Frontera de crates innegociable: **0 cambios en `SddIA/sddia-io`** (evita fan-out `38/41`).
- Guardrails de tests: `0` literales prohibidos por `gate-eda-unit-no-real-backend` en `#[cfg(test)]`; aserción `file_name.len() <= 128` B (`ecryptfs` `143` B) en todo test que escriba ficheros de runtime/lock/tmp/telemetría.
- Reuso obligatorio: AUT-279 (hydrate), AUT-230 (señales), AUT-254 (`sanitize_value` como base RO).
- AUT-268 colateral no bloqueante.
- T2 depende de T1 (bootstrap usa escritura segura + shape pid/pgid).
- T3 depende de T1/T2 (status lee índice; cancel necesita pgid registrado).
- Nota operativa `AUT-286` / `AUT-278`: `objectives.md` en el worktree conserva el stub de `workspace_init` y `clarify.md` quedó solo en la proyección MCP; antes de `verification` / `doc_closure`, sincronizar/validar `objectives.md` en el worktree para evitar fallo en la derivación de `acceptance_criteria` de Argos.

## Invariantes de ejecución

- Materialización de artefactos del piloto **solo** vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git de proceso/ecosistema exclusivamente `skill:git-manager` (sin bypass raw destructivo).
- KM / `docs/todos/`: solo `agent:cumulo` o evento `Kaizen_Alert_Required`.
- No reabrir `L-ASYNC`…`L-NON-GOALS`.
- Oráculo mecánico en rojo en Ola 0 antes de cambios productivos (`KZ-PRM-01`).
- Verdad objetiva: sin corrida autorizada → no inventar APTO.
- Ancla: `432a194e`; DA-2 en todo JSON Canal 1; `--detach` legado no cierra AC-1 solo.

## Veredicto Dedalo

`dedalo_verdict: ok` — plan listo para instanciación Tekton.
