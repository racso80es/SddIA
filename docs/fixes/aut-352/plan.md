---
feature_name: aut-352
created: "2026-12-29"
process: bug-fix
branch_name: fix/aut-352
persist_ref: docs/fixes/aut-352
tracker_ref: AUT-352
pbi_ref: AUT-352
agent: dedalo
phase: design
status: blueprint-ready
effort_est: M
value_class: BLINDAJE
norm_ref: features-documentation-pattern
purpose: Blueprint — hidratar resume desde --inputs-file, usage --help con --resume-execution y persistir PROVIDER_TIMEOUT como interrupted reanudable (AUT-352)
phases:
  - id: t0_ola0_red
    name: Ola 0 oraculos en rojo
    status: done
  - id: t1_cli_resume_help
    name: CLI resume inputs-file y help
    status: done
  - id: t2_timeout_interrupted
    name: PROVIDER_TIMEOUT a interrupted
    status: done
  - id: t3_verify_close
    name: Vacunas, rebuild y oraculos verdes
    status: done
execution_id: "43b68764-5bdc-41b0-9df3-3fd3ce78e126"
---
# Plan — AUT-352

Blueprint alineado a `spec.md`. Un commit por tarea vía `skill:git-manager`. Tekton marca forja en `execution.md`.

## Fases declarativas

```yaml
phases:
  - id: t0_ola0_red
    name: "Ola 0 — oráculos en rojo"
    intent: "Capturar oracle-red.log: --help argumento desconocido; resume --inputs-file con execution_id en JSON → INVALID_INPUT falta --execution-id; timeout mapped failed en agent_runtime L1562/L1589; aut352_ 0 tests; vacunas rojas aut352_resume_hydrates_execution_id_from_inputs_file y aut352_provider_timeout_maps_interrupted."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: t1_cli_resume_help
    name: "CLI resume --inputs-file y --help"
    intent: "D1–D4: --help/-h con --resume-execution; hidratar execution_id desde overlay; --inputs-file sin ruta fail-closed; cancel sigue exigiendo flag."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: t2_timeout_interrupted
    name: "PROVIDER_TIMEOUT a interrupted"
    intent: "D5–D9: stdin/wait/JSON timeout → interrupted + PROVIDER_TIMEOUT; ledger reanudable; quota/unavailable siguen failed; PPR fail-soft intacto; no reescribir error_code a PROCESS_INTERRUPTED."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: t3_verify_close
    name: "Vacunas, rebuild y oráculos verdes"
    intent: "aut352_ verdes; regresión D10; rebuild execute-process debug+release; KA-TOR-01; implementation.md y execution.md."
    delegates_to: ["agent:tekton", "skill:shell-executor", "tool:sddia-qa", "action:execute-process"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0** | Baseline + `oracle-red.log` **antes** de mutar CLI/runtime. Evidencia: `fs_read` `main.rs` / `cli_async.rs` / `agent_runtime.rs` L1562 y L1589; CLI `--help` y resume `--inputs-file` locked; `aut352_` 0 tests; regresión D10 verde; `aut230_sig2` aislado. Añadir primero las dos vacunas rojas de spec Ola 0. | AC-1, AC-2, AC-4 |
| **T1** | D1–D4: usage; hidratar id; `--inputs-file` requiere valor; reutilizar `read_inputs_file`. No tocar allowlist resume ni `run_cancel`. | AC-1, AC-2, AC-3 |
| **T2** | D5–D9: mapping timeout → `interrupted`; normalize JSON; fail-soft PPR; executor conserva `PROVIDER_TIMEOUT`. Quota intacta. | AC-4, AC-5 |
| **T3** | Vacunas `aut352_` completas; regresión D10; rebuild `execute-process` debug+release; KA-TOR-01; `implementation.md` / `execution.md`. Git sólo git-manager. Cero `docs/todos/`. Cero mutación de genoma. `sddia-run.sh` sin diff salvo que T1 demuestre lo contrario (hoy el wrapper solo hace exec). | AC-1..AC-6 |

## Orden

```text
T0 → T1 → T2 → T3
```

T1 asume el rojo de T0. T2 es independiente de T1 en código, pero posterior en el plan para no mezclar commits. T3 exige T1 y T2. Tras T2, resume de un ledger timeout ya no debe caer en `ILLEGAL_STATE_TRANSITION` por `failed`.

## Oráculos

| Momento | Comando | Expectativa |
|---------|---------|-------------|
| Ola 0 | `fs_read` fuentes + CLI `--help` / resume `--inputs-file` + `sddia-qa run-cargo-test --lib aut352_` / regresión D10 | rojo documentado; vacunas nuevas fallan |
| Post T1 | vacunas help + hydrate + `--inputs-file` requiere valor | AC-1, AC-2, AC-3 |
| Post T2 | vacunas timeout interrupted + ledger resumable + quota failed + PPR fail-soft | AC-4, AC-5 |
| Post T3 | `aut352_` + regresión D10; rebuild; `verify-compiled-capsules --json` | AC-6 / KA-TOR-01 |
| Post T3 | porcelain entrega vía git-manager | alcance touchpoints spec + docs persist |

## Invariantes

- Artefactos del piloto sólo vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager`.
- KM / `docs/todos/`: sólo `agent:cumulo` o `Kaizen_Alert_Required`.
- Allowlist resume AUT-321 y lector F1 AUT-330 intactos.
- Timeout permanece no-soft (L-TIMEOUT parcial).
- `WaitChildOutcome::Timeout` AUT-230 intacto.
- Cero backfill de ledgers `failed` históricos.
- `execution.md` cierra literalmente los slugs `t0_ola0_red`, `t1_cli_resume_help`, `t2_timeout_interrupted`, `t3_verify_close`.
