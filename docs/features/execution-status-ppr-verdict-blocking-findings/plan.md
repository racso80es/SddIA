---
feature_name: execution-status-ppr-verdict-blocking-findings
created: "2026-12-23"
updated: "2026-12-23"
process: feature
purpose: Blueprint de ejecución — proyectar verdict, blocked_phase y blocking_findings en execution-status (AUT-336)
branch_name: feat/execution-status-ppr-verdict-blocking-findings
persist_ref: docs/features/execution-status-ppr-verdict-blocking-findings
pbi_ref: AUT-336
tracker_ref: AUT-336
document_id: PBI-CORE-QA-PPR-BLOCKING-FINDINGS
execution_id: "11980d40-d770-4e6f-9fe2-7b04f4035b53"
refinement_execution_id: "2c196db6-26f5-4753-8f16-a29b27108877"
norm_ref: features-documentation-pattern
agent: dedalo
agent_planificador: dedalo
target_executor: tekton
phase: diseno-blueprint
status: blueprint-ready
dedalo_verdict: ok
rbac_ok: true
effort_est: S
value_class: CAPACIDAD
phases:
  - id: T0
    name: Ola 0 oráculos en rojo
    status: done
    intent: Capturar oracle-red.log con payload execution-status sin las tres claves y PPR 007d8393 blocked sin verdict.json
  - id: T1
    name: Proyección aditiva de diagnóstico
    status: done
    intent: Resolver workspace, cargar allowlist de reportes, proyectar verdict/blocked_phase/blocking_findings con centinelas y DA-2
  - id: T2
    name: Vacunas aut336_ y regresión
    status: done
    intent: Vacunas --lib aut336_ TempDir; regresión aut290_execution_status y aut330_
  - id: T3
    name: Rebuild sddia-qa, KA-TOR-01 y bitácora
    status: done
    intent: clippy, build debug/release -p sddia-qa, seal, verify-compiled-capsules, implementation.md y execution.md
depends_on:
  - AUT-335
---

# Plan — execution-status-ppr-verdict-blocking-findings (`AUT-336`)

Blueprint alineado a `spec.md` y laudos `L-*` de `clarify.md`. Esfuerzo **S**. Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md`.

`target_executor_rbac.allowed_policies` de Tekton: `ecosystem-evolution`, `filesystem-ops`, `source-control`, `system-operations`.

## Viabilidad RBAC

| Cápsula | Contexto | Tekton |
|---------|----------|--------|
| `skill:filesystem-manager` | `filesystem-ops` | permitido |
| `skill:git-manager` | `source-control` | permitido — única vía Git (**L-GIT**) |
| `skill:shell-executor` | `system-operations` | permitido (`cargo` / `sddia-qa` en host) |
| `action:execute-process` → seal-capsules | runtime | post-forja (**L-CAPSULE**) |

**Prohibido:** reabrir AUT-335; mutar `runtime-proofs-status`; leer `detached.log`; TODOs bajo `docs/todos/`; `--workspace` como cierre de este PBI; rutas absolutas de host en JSON.

## Fases declarativas

```yaml
phases:
  - id: ola0_red
    name: "Ola 0 — oráculos en rojo"
    intent: "Capturar oracle-red.log: execution_status.rs emite entry+lifecycle sin verdict/blocked_phase/blocking_findings; CLI 007d8393 blocked; workspace solo execution_report.json."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: project_diagnosis
    name: "Proyección aditiva de diagnóstico"
    intent: "D-WS/D-FILES/D-REPORT/D-DTO/D-PHASE/D-VERDICT/D-FINDINGS/D-DA2/D-KEYS en execution_status.rs; helper testeable; lifecycle intacto; schema 1.0.0."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: vaccines
    name: "Vacunas aut336_"
    intent: "Vacunas TempDir L-TEST; regresión aut290_execution_status y aut330_."
    delegates_to: ["agent:tekton", "skill:shell-executor"]
  - id: rebuild_close
    name: "Rebuild y oráculos verdes"
    intent: "clippy; build debug+release -p sddia-qa; seal; AC-1..AC-6; implementation.md / execution.md."
    delegates_to: ["agent:tekton", "skill:shell-executor", "skill:git-manager", "action:execute-process"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0 (Ola 0)** | Baseline hermético. `oracle-red.log`: `fs_read` payload L105–L119; CLI `SddIA/target/release/sddia-qa execution-status --json --execution-id 007d8393-a74b-43f0-85e0-ed771efcd3cd` (stdout sin las tres claves, `status: blocked`); `fs_list` workspace rector (solo `execution_report.json`). Vacuna `aut336_` en rojo permitida **antes** del parche. | AC-* (rojo documentado) |
| **T1** | Implementar D-* en `execution_status.rs`. Extraer helper de payload (D-TEST). Conservar `lifecycle_flags` y schema 1.0.0. | AC-1, AC-2, AC-3, AC-4 |
| **T2** | Vacunas `aut336_*` de spec §6.1; regresión `aut290_execution_status*` y `aut330_*`. | AC-1..AC-5 |
| **T3** | Rebuild `sddia-qa`; seal; KA-TOR-01; `capabilities-manifest --json` (`$id` 1.0.0); humo CLI si el PPR sigue indexado; `implementation.md` / `execution.md`. Git sólo git-manager. Cero `docs/todos/`. Cero diffs en `execute-process` escritores, `runtime_proofs_status.rs`, `cli_async.rs`. | AC-1..AC-6 |

## Orden

```text
T0 → T1 → T2 → T3
```

T0 es puerta. T1 exige rojo capturado. T2 puede solaparse con T1 si la vacuna se añadió en T0; el verde solo cuenta tras T1. T3 cierra.

## Oráculos por ola

| Momento | Comando / prueba | Expectativa |
|---------|------------------|-------------|
| Ola 0 | `fs_read` `execution_status.rs` + CLI 007d8393 + `fs_list` workspace | rojo → `oracle-red.log` |
| Post T2 | `sddia-qa run-cargo-test --json -- -p sddia-qa --lib aut336_` | verde |
| Post T2 | `sddia-qa run-cargo-test --json -- -p sddia-qa --lib aut290_execution_status` | regresión verde |
| Post T2 | `sddia-qa run-cargo-test --json -- -p sddia-qa --lib aut330_` | flags blocked intactos |
| Post T3 | clippy `-p sddia-qa`; build debug+release `-p sddia-qa`; seal `sddia-qa`; `verify-compiled-capsules --json` | KA-TOR-01: igualdad binarios/crates, stale/missing 0, success true |
| Post T3 | `capabilities-manifest --json` | slug `execution-status`; `io_contracts` `sddia.qa.execution-status.output/1.0.0` |
| Post T3 | CLI 007d8393 si sigue `blocked` en índice | `verdict: null`, `blocked_phase: Pre-check CI remoto`, `blocking_findings: ["friction_id:remote_ci_checks_pending"]`; 0 abs host. Si el id ya no está, vacunas TempDir cierran; no inventar CLI. |

### Secuencia de build obligatoria (T3)

1. Congelar `--lib` + `cargo clippy --manifest-path SddIA/Cargo.toml -p sddia-qa --all-targets -- -D warnings`.
2. `CARGO_TARGET_DIR=$PWD/SddIA/target cargo build --manifest-path SddIA/Cargo.toml -p sddia-qa` y el mismo con `--release`. **Prohibido `--workspace`** en este PBI.
3. Resellar JSON inline: `execute-process --seal-capsules --inputs '{"names":["sddia-qa"],"write_genome":false,"write_witness":true}'`.
4. KA-TOR-01 + `--lib` post-seal.
5. Docs forja. `execution.md` sin literales prohibidos de cierre documental. `validacion.md` lo escribe Argos (`AC-n: APTO`).

## Invariantes de ejecución

- Materialización de artefactos del piloto **solo** vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git de proceso/ecosistema exclusivamente `skill:git-manager`.
- KM / `docs/todos/`: solo `agent:cumulo` o evento `Kaizen_Alert_Required`.
- No reabrir `L-MISSION`…`L-STOP`.
- Oráculo mecánico en rojo en Ola 0 antes de cambios productivos (`KZ-PRM-01`).
- Baseline hermético Ola 0 (`KZ-PRM-03`) en `execution.md`.
- Verdad objetiva: sin corrida autorizada → no inventar APTO.
- Solo lectura del workspace; allowlist de tres ficheros; centinelas `null`/`[]`; DA-2; schema 1.0.0 aditivo.
- `file_name.len() <= 128` B (`ecryptfs`) en tests que escriben ficheros.

## Riesgos y mitigaciones

| Riesgo | Mitigación |
|--------|------------|
| Diagnosticar solo con `verdict.json` | D-REPORT + caso rector sin DTO (**L-SOURCE**) |
| Emitir `[]` pese a `friction_id` | D-FINDINGS keyed (**L-FINDINGS**) |
| Volcar `remote_ci_checks` / `body_markdown` | Allowlist de campos (**L-MIN**) |
| Path traversal del `workspace_path` | D-WS fail-soft a centinelas |
| Romper consumidores quitando `entry`/`lifecycle` | D-KEYS aditivo (**L-ADD**) |
| Bump de schema innecesario | D-SCHEMA 1.0.0 |
| `process::exit` impide tests de payload | D-TEST helper |
| CLI vivo desaparece del índice | Vacunas TempDir cierran AC; no backfill |

## Veredicto Dedalo

`dedalo_verdict: ok` — plan listo para instanciación Tekton.
