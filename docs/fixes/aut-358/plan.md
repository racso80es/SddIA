---
feature_name: aut-358
created: "2026-12-30"
process: bug-fix
branch_name: fix/aut-358
persist_ref: docs/fixes/aut-358
tracker_ref: AUT-358
pbi_ref: AUT-358
agent: dedalo
phase: design
status: blueprint-ready
effort_est: S
value_class: BLINDAJE
norm_ref: features-documentation-pattern
purpose: Blueprint — mapear fallos reales de atoms.upsert a CognitiveMemoryError::Storage con contexto DA-2 (AUT-358)
phases:
  - id: t0_ola0_red
    name: Ola 0 oraculos en rojo
    status: done
  - id: t1_upsert_storage_map
    name: upsert_atom a Storage DA-2
    status: done
  - id: t2_verify_close
    name: Vacunas, rebuild y oraculos verdes
    status: done
execution_id: "fa04abf6-ca22-4d3e-93b7-5591f337f2be"
---
# Plan — AUT-358

Blueprint alineado a `spec.md`. Un commit por tarea vía `skill:git-manager`. Tekton marca forja en `execution.md`.

## Fases declarativas

```yaml
phases:
  - id: t0_ola0_red
    name: "Ola 0 — oráculos en rojo"
    intent: "Capturar oracle-red.log: upsert_atom L149-155 InjectedFault; aut358_ 0 tests; regresión AUT-305 verde; vacuna roja aut358_upsert_missing_capsule_maps_storage."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: t1_upsert_storage_map
    name: "upsert_atom a Storage DA-2"
    intent: "D1–D7: Err(e) y exit_code != 0 → Storage; tool_invoke_error_message; sanitize_da2; mock fail_write sigue InjectedFault; handshake intacto."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: t2_verify_close
    name: "Vacunas, rebuild y oráculos verdes"
    intent: "aut358_ verdes; regresión D7; rebuild execute-process debug+release; KA-TOR-01; implementation.md y execution.md."
    delegates_to: ["agent:tekton", "skill:shell-executor", "tool:sddia-qa", "action:execute-process"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0** | Baseline + `oracle-red.log` **antes** de mutar `upsert_atom` productivo. Evidencia: `fs_read` L149-155; mock `fail_write`; Lance `Storage`; `tool_invoke_error_message`; `aut358_` 0 tests; regresión D7. Añadir primero la vacuna roja de spec Ola 0. | AC-1 |
| **T1** | D1–D7: helpers de mapeo; import del extractor; sanitizado DA-2; serde sigue `InvalidRequest`; handshake y query bounded intactos. | AC-1, AC-2, AC-3, AC-4 |
| **T2** | Vacunas `aut358_` completas; regresión D7; rebuild `execute-process` debug+release; KA-TOR-01; `implementation.md` / `execution.md`. Git sólo git-manager. Cero `docs/todos/`. Cero mutación de genoma ni del adaptador Lance. | AC-1..AC-5 |

## Orden

```text
T0 → T1 → T2
```

T1 asume el rojo de T0. T2 exige T1.

## Oráculos

| Momento | Comando | Expectativa |
|---------|---------|-------------|
| Ola 0 | `fs_read` L149-155 + `sddia-qa run-cargo-test --lib aut358_` / regresión D7 | rojo documentado; vacuna nueva falla |
| Post T1 | vacunas invoke Storage + exit con extractor + DA-2 + mock InjectedFault | AC-1..AC-4 |
| Post T2 | `aut358_` + regresión D7; rebuild; `verify-compiled-capsules --json` | AC-5 / KA-TOR-01 |
| Post T2 | porcelain entrega vía git-manager | alcance touchpoints spec + docs persist |

## Invariantes

- Artefactos del piloto sólo vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager`.
- KM / `docs/todos/`: sólo `agent:cumulo` o `Kaizen_Alert_Required`.
- Mock `InjectedFault` y fail-soft de `run_close_projections` intactos.
- Handshake del puerto cápsula y `bounded_agent_memory` fuera de alcance.
- `execution.md` cierra literalmente los slugs `t0_ola0_red`, `t1_upsert_storage_map`, `t2_verify_close`.
