---
feature_name: aut-351
created: "2026-12-29"
process: bug-fix
branch_name: fix/aut-351
persist_ref: docs/fixes/aut-351
tracker_ref: AUT-351
pbi_ref: AUT-351
agent: dedalo
phase: design
status: blueprint-ready
effort_est: M
value_class: BLINDAJE
norm_ref: features-documentation-pattern
purpose: Blueprint — indexar refine-item y DCC en F1, propagar blocking_findings del hijo DCC al padre y preservar execution_id y open_questions en errores refine-item (AUT-351)
phases:
  - id: t0_ola0_red
    name: Ola 0 oraculos en rojo
    status: done
  - id: t1_f1_index_direct
    name: Indice F1 refine-item y DCC
    status: done
  - id: t2_parent_blocking_findings
    name: Propagar blocking_findings al padre
    status: done
  - id: t3_refine_error_envelope
    name: Envelope error refine-item
    status: done
  - id: t4_verify_close
    name: Vacunas, rebuild y oraculos verdes
    status: done
execution_id: "d460862a-1850-4a1a-8963-5089d5da6764"
---
# Plan — AUT-351

Blueprint alineado a `spec.md`. Un commit por tarea vía `skill:git-manager`. Tekton marca forja en `execution.md`.

## Fases declarativas

```yaml
phases:
  - id: t0_ola0_red
    name: "Ola 0 — oráculos en rojo"
    intent: "Capturar oracle-red.log: run_process despacha refine-item y DCC sin flush F1; F1 NOT_FOUND en 2c196db6… y e9cae919…; índice 0+0; cápsula padre Err(err); mayeuta_failure L134 Err; aut335_ 8 passed; vacuna aut351_refine_item_indexes_f1 en rojo."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: t1_f1_index_direct
    name: "Índice F1 refine-item y DCC"
    intent: "flush_active_execution running+cierre en refine_item::run y delivery_close::run (incl. trunk_direct); persist phase_reports y execution_report; paths relativos; helper AUT-335."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: t2_parent_blocking_findings
    name: "Propagar blocking_findings al padre"
    intent: "DCC emite blocked_phase y blocking_findings; cápsula padre copia findings, blocked_phase y child_execution_id; hard-fail deja de colapsar a Err(string)."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: t3_refine_error_envelope
    name: "Envelope error refine-item"
    intent: "mayeuta_failure y demás errores post-execution_id emiten Ok(envelope) con data.execution_id y open_questions[] completo; cero Err hacia failure() sin data."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: t4_verify_close
    name: "Vacunas, rebuild y oráculos verdes"
    intent: "aut351_ verdes; regresión aut335_ (8); rebuild execute-process debug+release; KA-TOR-01; implementation.md y execution.md."
    delegates_to: ["agent:tekton", "skill:shell-executor", "tool:sddia-qa", "action:execute-process"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0** | Baseline + `oracle-red.log` **antes** de mutar handlers. Evidencia: `fs_read` `mod.rs` / `run.rs` L132-138 / `delivery_close.rs` / `phase_capsules.rs` L2337; F1 `NOT_FOUND` ids citados; índice 0 refine-item y 0 DCC; `aut335_` 8 passed; 0 `aut351_` verdes. Añadir primero `aut351_refine_item_indexes_f1` y capturar el rojo. | AC-1 |
| **T1** | D1–D4: flush F1 + persist reports en refine-item y DCC; mapa de estados D3. No tocar lector `execution-status`. | AC-1, AC-2 |
| **T2** | D5–D7: findings en envelope DCC; padre copia array completo; fail-soft intacto con findings si existen. | AC-3 |
| **T3** | D8–D10: envelope de error con `execution_id` y `open_questions[]` completos; caminos Ok refine intactos. | AC-4 |
| **T4** | Vacunas `aut351_` completas; regresión `aut335_`; rebuild `execute-process` debug+release; KA-TOR-01; `implementation.md` / `execution.md`. Git sólo git-manager. Cero `docs/todos/`. Cero mutación de genoma. | AC-1..AC-5 |

## Orden

```text
T0 → T1 → T2 → T3 → T4
```

T1 asume el rojo de T0. T2 exige T1 (el padre diagnostica un hijo ya indexable). T3 es independiente de T2 pero posterior a T1 (errores refine también flushean F1). T4 exige T1–T3.

## Oráculos

| Momento | Comando | Expectativa |
|---------|---------|-------------|
| Ola 0 | `fs_read` fuentes + F1 ids históricos + `sddia-qa run-cargo-test --lib aut335_` / `aut351_` | rojo documentado; aut335_ 8 verdes; vacuna F1 refine falla |
| Post T1 | TempDir / vacunas index + lookup | AC-1, AC-2 |
| Post T2 | vacunas findings padre/hijo | AC-3 |
| Post T3 | vacunas envelope error refine | AC-4 |
| Post T4 | `aut351_` + `aut335_`; rebuild; `verify-compiled-capsules --json` | AC-5 / KA-TOR-01 |
| Post T4 | porcelain entrega vía git-manager | alcance touchpoints spec + docs persist |

## Invariantes

- Artefactos del piloto sólo vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager`.
- KM / `docs/todos/`: sólo `agent:cumulo` o `Kaizen_Alert_Required`.
- Lector F1 y schema AUT-336 intactos.
- Fail-soft DCC y `normalize_dcc_execution_identity` intactos.
- AUT-135 / AUT-175 intactos.
- Cero backfill de ids históricos.
- `execution.md` cierra literalmente los slugs `t0_ola0_red`, `t1_f1_index_direct`, `t2_parent_blocking_findings`, `t3_refine_error_envelope`, `t4_verify_close`.
