---
feature_name: aut-350
created: "2026-12-27"
process: bug-fix
branch_name: fix/aut-350
persist_ref: docs/fixes/aut-350
tracker_ref: AUT-350
pbi_ref: AUT-350
agent: dedalo
phase: design
status: blueprint-ready
effort_est: S
value_class: BLINDAJE
norm_ref: features-documentation-pattern
purpose: Blueprint — eximir local_qa truthy del pre-check CI remoto pre-LLM y vacunar regresión AUT-331 (AUT-350)
phases:
  - id: t0_ola0_red
    name: Ola 0 oraculos en rojo
    status: done
  - id: t1_exempt_local_qa
    name: Exencion local_qa en pre-check
    status: done
  - id: t2_verify_close
    name: Vacunas, rebuild y oraculos verdes
    status: done
execution_id: "b880ec55-d798-4ad4-8f96-3f2f6ce24457"
---
# Plan — AUT-350

Blueprint alineado a `spec.md`. Un commit por tarea vía `skill:git-manager`. Tekton marca forja en `execution.md`.

## Fases declarativas

```yaml
phases:
  - id: t0_ola0_red
    name: "Ola 0 — oráculos en rojo"
    intent: "Capturar oracle-red.log: pre-check L943-982 sin local_qa; Local QA pre-PR inyecta local_qa true; assess sin PR emite remote_pr_unresolvable; aut331_ y aut295_ verdes; vacuna aut350_precheck_skips_when_local_qa_true en rojo."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: t1_exempt_local_qa
    name: "Exención local_qa en pre-check"
    intent: "Tras docs-only/merge_already_done, truthy local_qa en inputs o state → None. local_qa false/ausente sigue assess_for_accept_merge. Handoff intacto."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: t2_verify_close
    name: "Vacunas, rebuild y oráculos verdes"
    intent: "aut350_ verdes; regresión aut331_ (11) y aut295_ (5); rebuild execute-process debug+release; KA-TOR-01; implementation.md y execution.md."
    delegates_to: ["agent:tekton", "skill:shell-executor", "tool:sddia-qa", "action:execute-process"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0** | Baseline + `oracle-red.log` **antes** de editar el cuerpo del pre-check. Evidencia: `fs_read` L943-982; inyección `local_qa` en `route_domain_core.rs`; Local QA pre-DCC en `pre_push_gate.sh`; peaje/halt en `residual_runner.rs`; `aut331_` 11 passed; `aut295_` 5 passed; 0 `aut350_` verdes. Añadir primero `aut350_precheck_skips_when_local_qa_true` y capturar el rojo. | AC-1 |
| **T1** | D1–D5: exención `truthy_flag` inputs/state; comentario L943; vacunas skip true/state y block false/absent. No tocar handoff, assessment, residual, genoma, hooks. | AC-1, AC-2, AC-3 |
| **T2** | Vacunas `aut350_` completas; regresión citada; rebuild `execute-process` debug+release; KA-TOR-01; `implementation.md` / `execution.md`. Git sólo git-manager. Cero `docs/todos/`. Cero mutación de genoma. | AC-1..AC-4 |

## Orden

```text
T0 → T1 → T2
```

T1 asume el rojo de T0. T2 exige T1.

## Oráculos

| Momento | Comando | Expectativa |
|---------|---------|-------------|
| Ola 0 | `fs_read` fuentes + `sddia-qa run-cargo-test --lib aut331_` / `aut295_` / `aut350_` | rojo documentado; regresión actual verde; vacuna skip local_qa falla |
| Post T1 | `SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut350_` | skip si local_qa truthy; block si false/ausente |
| Post T1 | mismo binario, filtro `aut331_` + `aut295_` | 11 + 5 verdes; handoff sigue assessment |
| Post T2 | `aut350_` + regresión; rebuild; `verify-compiled-capsules --json` | AC-4 / KA-TOR-01 |
| Post T2 | porcelain entrega vía git-manager | alcance `pull_request_review.rs` + docs persist |

## Invariantes

- Artefactos del piloto sólo vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager`.
- KM / `docs/todos/`: sólo `agent:cumulo` o `Kaizen_Alert_Required`.
- Gate remoto intacto cuando `local_qa` es false o ausente.
- Handoff AUT-146 / AUT-331 L-KEEP-HANDOFF intacto.
- AUT-295 bootstrap local_qa intacto.
- `execution.md` cierra literalmente los slugs `t0_ola0_red`, `t1_exempt_local_qa`, `t2_verify_close`.
