---
feature_name: aut-359
created: "2026-12-30"
process: bug-fix
branch_name: fix/aut-359
persist_ref: docs/fixes/aut-359
tracker_ref: AUT-359
pbi_ref: AUT-359
agent: dedalo
phase: design
status: blueprint-ready
effort_est: S
value_class: BLINDAJE
norm_ref: features-documentation-pattern
purpose: Blueprint — degradar Verificación a blocked tras ValidationNoApto y relanzar resume (AUT-359)
phases:
  - id: t0_ola0_red
    name: Ola 0 oraculos en rojo
    status: done
  - id: t1_degrade_verification_persist
    name: Degradar Verificacion al persistir
    status: done
  - id: t2_resume_belts
    name: Cinturones de resume Verificacion y doc_closure
    status: done
  - id: t3_verify_close
    name: Vacunas, rebuild y oraculos verdes
    status: done
execution_id: "f73bce0e-1b52-43e6-8c1a-1eba9b440de9"
---
# Plan — AUT-359

Blueprint alineado a `spec.md`. Un commit por tarea vía `skill:git-manager`. Tekton marca forja en `execution.md`.

## Fases declarativas

```yaml
phases:
  - id: t0_ola0_red
    name: "Ola 0 — oráculos en rojo"
    intent: "Capturar oracle-red.log: Verificación L1505-1539 executed tras NO_APTO; resume L619-638 skip resume_already_executed; workspace 0551f3c4 Verificación executed; aut359_ 0 tests; regresión D8 verde; vacuna roja."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: t1_degrade_verification_persist
    name: "Degradar Verificación al persistir"
    intent: "D1–D3: helper degrade; call-site después de armar validation_no_apto y antes de flush_reports; APTO no degrada; no degradar antes de barrier_from_phase_entry."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: t2_resume_belts
    name: "Cinturones de resume"
    intent: "D4–D6: resume Verificación executed+NO_APTO relanza; doc_closure global=≠APTO relanza; lab skip y APTO intactos; delivery blocked intacto."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: t3_verify_close
    name: "Vacunas, rebuild y oráculos verdes"
    intent: "aut359_ verdes; regresión D8; rebuild execute-process debug+release; KA-TOR-01; implementation.md y execution.md."
    delegates_to: ["agent:tekton", "skill:shell-executor", "tool:sddia-qa", "action:execute-process"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0** | Baseline + `oracle-red.log` **antes** de mutar `run_generic` / `resume_skip_or_block` productivos. Evidencia: `fs_read` L1505-1539, L619-638, L662-706; workspace `0551f3c4-…`; `aut359_` 0 tests; regresión D8. Añadir primero la vacuna roja de spec Ola 0. | AC-1 |
| **T1** | D1–D3: helper; degradar solo `executed`; persist `blocked`/`validation_no_apto`/`validacion_not_apto`; `APTO` intacto; orden locked respecto a `barrier_from_phase_entry`. | AC-1, AC-2 |
| **T2** | D4–D6: cinturones resume Verificación histórica y doc_closure `global=`; lab skip y skip `APTO` conservados. | AC-3, AC-4, AC-5 |
| **T3** | Vacunas `aut359_` completas; regresión D8; rebuild `execute-process` debug+release; KA-TOR-01; `implementation.md` / `execution.md`. Git sólo git-manager. Cero `docs/todos/`. Cero mutación de genoma, `residual_runner.rs` ni `phase_capsules.rs`. | AC-1..AC-6 |

## Orden

```text
T0 → T1 → T2 → T3
```

T1 asume el rojo de T0. T2 asume persist degradado de T1. T3 exige T1–T2.

## Oráculos

| Momento | Comando | Expectativa |
|---------|---------|-------------|
| Ola 0 | `fs_read` L1505-1539 + workspace `0551f3c4-…` + `sddia-qa run-cargo-test --lib aut359_` / regresión D8 | rojo documentado; vacuna nueva falla |
| Post T1 | vacunas degrade `NO_APTO` / no-degrade `APTO` / `failed` intacto | AC-1, AC-2, AC-5 |
| Post T2 | vacunas resume blocked / histórico executed+NO_APTO / doc_closure `global=` / lab skip / APTO skip | AC-3, AC-4 |
| Post T3 | `aut359_` + regresión D8; rebuild; `verify-compiled-capsules --json` | AC-6 / KA-TOR-01 |
| Post T3 | porcelain entrega vía git-manager | alcance touchpoints spec + docs persist |

## Invariantes

- Artefactos del piloto sólo vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager`.
- KM / `docs/todos/`: sólo `agent:cumulo` o `Kaizen_Alert_Required`.
- Barrera AUT-344 y delivery `blocked` intactos.
- Degradar Verificación **después** de armar `validation_no_apto`.
- `residual_runner.rs` y `phase_capsules.rs` fuera de alcance.
- `execution.md` cierra literalmente los slugs `t0_ola0_red`, `t1_degrade_verification_persist`, `t2_resume_belts`, `t3_verify_close`.
