---
feature_name: aut-243-execute-process-lib-test-isolation
created: "2026-12-14"
process: bug-fix
purpose: Blueprint — aislamiento --lib execute-process (AUT-243)
phases:
  - id: t0-baseline-red
    status: pending
  - id: t1-persist-report-anchor
    status: pending
  - id: t2-telemetry-domain-tempdir
    status: pending
  - id: t3-lab-env-guards
    status: pending
  - id: t4-verify-close
    status: pending
branch_name: fix/aut-243-execute-process-lib-test-isolation
persist_ref: docs/fixes/aut-243-execute-process-lib-test-isolation
tracker_ref: AUT-243
document_id: PBI-CORE-EXECUTE-PROCESS-LIB-TEST-ISOLATION
execution_id: "cdd6b078-4e43-44a4-af0a-b55ef7c16b9d"
agent: dedalo
phase: diseno-fix
status: blueprint-ready
effort_est: M
value_class: HIGIENE
norm_ref: features-documentation-pattern
baseline_sha: "9768138e"
---

# Plan — AUT-243 aislamiento `--lib` execute-process

Blueprint alineado a `spec.md`. Esfuerzo **M**. Sin genoma nuevo. Una ola ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md` / `implementation.md`.

## Fases declarativas

```yaml
phases:
  - id: t0-baseline-red
    name: "T0 — baseline hermético + oracle-red + porcelain sucio"
    status: pending
    intent: >
      Evidencia skill:git-manager (tip ~9768138e); materializar oracle-red.log
      con execute-process --lib (o filtros ac7/ac_session); listar residuos
      porcelain (.SddIA/lab-linear-store.json, eda-coverage.json,
      docs/fixes/aut-233/ws/execution_report.json, .SddIA/telemetry/) sin
      atribuir fallos ajenos AUT-236 como propios.
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: t1-persist-report-anchor
    name: "T1 — anclar try_persist_execution_report a repo + vacuna path"
    status: pending
    intent: >
      Cambiar firma/resolución path (relativo→repo.join); actualizar
      executor.rs y residual_runner.rs; test módulo + aut233_tel_1 assert
      bajo TempDir (AC-1).
    delegates_to: ["agent:tekton"]
  - id: t2-telemetry-domain-tempdir
    name: "T2 — TempDir telemetry_reactive + domain_mutation"
    status: pending
    intent: >
      Hermetizar tests FS de telemetry_reactive (AC-2/AC-3 parcial) y
      emit_domain_mutation_create_writes_pending (AC-4) con layout mínimo.
    delegates_to: ["agent:tekton"]
  - id: t3-lab-env-guards
    name: "T3 — ParallelLabGuard + LabEnvGuard en e2e/lifecycle/mutadores"
    status: pending
    intent: >
      linear_direct_cycle_e2e (slug UUID/cleanup/TempDir laudo D4);
      tracker_lifecycle_port same_verb; mutadores tracker_stamp,
      tracker_sync_replay, materialize_fracture_pbi, done_gate,
      notify_humanized_pr_merged, aiua_stimulus (AC-5/AC-6).
    delegates_to: ["agent:tekton"]
  - id: t4-verify-close
    name: "T4 — --lib paralelo verde + porcelain limpio + build -p + sellado KA-TOR-01 + docs cierre"
    status: pending
    intent: >
      Ejecutar cargo test -p execute-process --lib en paralelo sin --test-threads=1
      al 100 % en verde (y vía sddia-qa run-cargo-test -- -p execute-process --lib)
      verificando git status --porcelain limpio (0 colaterales); compilar selectivamente
      con RUSTFLAGS="-D warnings" CARGO_TARGET_DIR=SddIA/target cargo build --release
      -p execute-process -p sddia-qa (prohibido --workspace); resellar cápsulas vía
      execute-process --seal-capsules --inputs con JSON literal ("names",
      write_genome: false, write_witness: true) y exigir paridad KA-TOR-01 por invariante
      (binary_count == crate_count, stale_count: 0, missing_count: 0); purgar
      _agent_handoff.md pre-DCC sin git push manual; cerrar implementation.md,
      execution.md (con phases_closed exactos a plan.md:phases) y validacion.md sin docs/todos/.
    delegates_to: ["agent:tekton", "agent:argos"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0** | Baseline + `oracle-red.log` + inventario residuos | vigilancia |
| **T1** | Persist report anclado a `repo` + vacunas path | AC-1, AC-7 |
| **T2** | TempDir telemetría + domain_mutation | AC-2, AC-3, AC-4 |
| **T3** | Guards env/e2e/lifecycle/mutadores | AC-3, AC-5, AC-6 |
| **T4** | Suite `--lib` + porcelain + docs | AC-7, AC-8 |

## Oráculos por ola

| Momento | Comando | Expectativa |
|---------|---------|-------------|
| T0 | `sddia-qa run-cargo-test -- -p execute-process --lib` (+ filtros ac7/ac_session) | evidencia → `oracle-red.log`; documentar porcelain |
| Post T1 | `--lib execution_workspace_report::` + `aut233_tel_1` | verde; sin report bajo CWD crate |
| Post T2 | `--lib telemetry_reactive::` + `domain_mutation::` | verde; sin mutar telemetry/coverage Core |
| Post T3 | `--lib linear_direct_cycle_e2e::` + `tracker_lifecycle_port::` + handlers tocados | verde; store/env limpios |
| T4 | `cargo test -p execute-process --lib` en paralelo **sin** `--test-threads=1` (y `sddia-qa run-cargo-test -- -p execute-process --lib`) + `git status --porcelain` + build selectivo `-p execute-process -p sddia-qa` + `--seal-capsules` + `KA-TOR-01` | 100 % verde paralelo, `0` colaterales porcelain, paridad `KA-TOR-01` (`binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`), `_agent_handoff.md` purgado pre-DCC, `0` push manual, `validacion.md` APTO |

## Orden y dependencias

```text
T0 → T1 → T2 → T3 → T4
```

- **T2** independiente de T3 en código, pero T1 primero (productivo + vacuna T-TEL).
- **T3** puede reutilizar helper RAII introducido en T2/T1.
- No mezclar limpieza masiva de residuos históricos ajenos con el diff del fix.

## Fricciones conocidas (Tiempo 2)

| Fricción | Mitigación |
|----------|------------|
| TempDir rompe invoke cápsula Linear | Laudo D4 en `implementation.md`; priorizar porcelain-clean + guard |
| Residuos preexistentes en worktree | Documentar en T0; no fingir que el fix los creó |
| Rojos AUT-236 ajenos si reaparecen | Buffer: listar sin atribuir a AUT-243 |
| Shell/`cargo` crudo vs Cerbero | Solo `sddia-qa run-cargo-test` + build `-p` explícito |
| KM `docs/todos/` | Tekton/Argos no escriben; Cumulo / evento Kaizen |

## Invariantes de ejecución

- Coherencia `plan.md:phases` ↔ `execution.md:phases_closed` (anti `apto_coherence_open_phases`): `execution.md` debe cerrar literalmente los 5 slugs `t0-baseline-red`, `t1-persist-report-anchor`, `t2-telemetry-domain-tempdir`, `t3-lab-env-guards`, `t4-verify-close`.
- Artefactos del piloto **solo** MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager` (`0` `git push` manual; purga pre-DCC de `_agent_handoff.md`).
- No inventar éxito de oráculos sin stdout/evidencia.
- Fase design **cerrada**: esta ola Dedalo no edita `.rs` ni ejecuta `cargo`.
