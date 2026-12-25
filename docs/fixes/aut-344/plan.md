---
feature_name: aut-344
created: "2026-12-25"
process: bug-fix
branch_name: fix/aut-344
persist_ref: docs/fixes/aut-344
tracker_ref: AUT-344
pbi_ref: AUT-344
execution_id: "0551f3c4-4c4f-463a-88f5-cb00961e0e86"
agent: dedalo
phase: design
status: blueprint-ready
effort_est: M
value_class: BLINDAJE
norm_ref: features-documentation-pattern
purpose: Blueprint — persistir/hidratar project_slug en resume síncrono y frenar delivery_close si validacion NO_APTO (AUT-344)
phases:
  - id: t0_ola0_red
    name: Ola 0 oráculos en rojo
    status: done
  - id: t1_slug_persist_hydrate
    name: Persistencia e hidratación de project_slug
    status: done
  - id: t2_resume_exempt_seeds
    name: Waiver de semillas y precuela en ambos run_generic
    status: done
  - id: t3_no_apto_blocks_dcc
    name: Freno ValidationNoApto antes de delivery_close
    status: done
  - id: t4_verify_close
    name: Vacunas, rebuild y oráculos verdes
    status: done
---

# Plan — AUT-344

Blueprint alineado a `spec.md`. Un commit por tarea vía `skill:git-manager`. Tekton marca forja en `execution.md`.

## Fases declarativas

```yaml
phases:
  - id: t0_ola0_red
    name: "Ola 0 — oráculos en rojo"
    intent: "Capturar oracle-red.log: resume sync sin project_slug ni async_inputs; índice 0 slugs; feature/refactor INPUT_VALIDATION; NO_APTO sigue a DCC y commitea antes del sello."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: t1_slug_persist_hydrate
    name: "Persistir e hidratar project_slug + snapshot sync"
    intent: "flush/entry guardan project_slug; sync escribe async_inputs.json; run_resume y ambos run_generic hidratan slug blank."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: t2_resume_exempt_seeds
    name: "Ampliar resume_exempt_required_keys"
    intent: "Waiver feature_name y refactor_goal/refined_constraints con workspace init; fail-closed sin evidencia; hidratación slug antes de defaults."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: t3_no_apto_blocks_dcc
    name: "Freno NO_APTO → no delivery_close"
    intent: "Predicado D7; barrera executor validation_no_apto (P7 sin phase_capsules.rs); Cierre de entrega blocked validacion_not_apto sin snapshot/evolution."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: t4_verify_close
    name: "Vacunas, rebuild y oráculos verdes"
    intent: "aut344_ verdes; regresión aut237/aut279/aut75; rebuild execute-process; KA-TOR-01; implementation.md y execution.md."
    delegates_to: ["agent:tekton", "skill:shell-executor", "tool:sddia-qa", "action:execute-process"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0** | Baseline + `oracle-red.log` **antes** de editar `.rs`. Evidencia: `fs_read` de `cli_async.rs` `run_resume`, `execution_registry.rs` (exempt/flush/entry), ambos `run_generic`, `lifecycle_phase_action.rs`, invoke DCC; índice sin `project_slug`; workspace sync sin `async_inputs.json`; tests `aut237_`/`aut279_`/`aut75_argos` verdes y 0 `aut344_`. | AC-1, AC-4, AC-5 |
| **T1** | D1–D4: persistir slug, snapshot sync, hydrate en `run_resume` + ambos `run_generic`. Vacunas flush/hydrate/snapshot. | AC-1, AC-2, AC-3 |
| **T2** | D5–D6: ampliar `resume_exempt_required_keys`; call-sites executor/residual; regresión AUT-237. | AC-4 |
| **T3** | D7–D8 + D10 (P7: D9 descartado). Vacunas NO_APTO / APTO (`aut344_` ×11). | AC-5, AC-6 |
| **T4** | Vacunas `aut344_` completas; regresión citada; rebuild `execute-process` debug+release; KA-TOR-01; `implementation.md` / `execution.md`. Git sólo git-manager. Cero `docs/todos/`. Cero mutación de genoma. | AC-1..AC-7 |

## Orden

```text
T0 → T1 → T2 → T3 → T4
```

T1 y T2 tocan `execution_registry.rs` y las precuelas de `run_generic`; T2 asume hydrate de T1. T3 es independiente en DCC pero cierra después de T0. T4 exige T1–T3.

## Oráculos

| Momento | Comando | Expectativa |
|---------|---------|-------------|
| Ola 0 | `fs_read` fuentes + índice + `sddia-qa run-cargo-test --lib aut237_` / `aut279_` / `aut75_argos` | rojo documentado; regresión actual verde; 0 `aut344_` |
| Post T1 | `SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut344_flush` + `aut344_hydrate` + `aut344_sync_resume` | slug persistido/hidratado; snapshot sync |
| Post T2 | mismo binario, filtro `aut344_resume_exempt` + `aut237_` | waiver feature/refactor; AUT-237 intacto |
| Post T3 | filtro `aut344_no_apto` + `aut344_apto` + `aut75_argos` | DCC no invocado si NO_APTO; APTO no frena |
| Post T4 | `aut344_` completo + regresión; rebuild; `verify-compiled-capsules --json` | AC-7 / KA-TOR-01 |
| Post T4 | porcelain entrega vía git-manager | alcance P7 motor + docs persist |

## Invariantes

- Artefactos del piloto sólo vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager`.
- KM / `docs/todos/`: sólo `agent:cumulo` o `Kaizen_Alert_Required`.
- Hydrate `persist_ref` AUT-279 y waiver `bug_summary` AUT-237 intactos.
- `project_slug` sigue DEFAULTABLE; no se inventa si el índice no lo tiene.
- DCC no se reordena; con `NO_APTO` no se invoca.
- `execution.md` cierra literalmente los slugs `t0_ola0_red`, `t1_slug_persist_hydrate`, `t2_resume_exempt_seeds`, `t3_no_apto_blocks_dcc`, `t4_verify_close`.
