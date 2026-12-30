---
feature_name: aut-361
created: "2026-12-30"
process: bug-fix
branch_name: fix/aut-361
persist_ref: docs/fixes/aut-361
tracker_ref: AUT-361
pbi_ref: AUT-361
agent: dedalo
phase: forja-cerrada
status: done
effort_est: S
value_class: BLINDAJE
norm_ref: features-documentation-pattern
purpose: Blueprint — -f headless sin MCP y --model de despacho en run_cli (AUT-361)
phases:
  - id: t0_ola0_red
    name: Ola 0 oraculos en rojo
    status: done
  - id: t1_force_flag_without_mcp
    name: Flag -f headless sin MCP
    status: done
  - id: t2_dispatch_model_flag
    name: Despacho --model desde payload
    status: done
  - id: t3_verify_close
    name: Vacunas y oraculos verdes
    status: done
execution_id: "0602923e-c337-4077-9139-0bbe644cb99f"
---
# Plan — AUT-361

Blueprint alineado a `spec.md`. Un commit por tarea vía `skill:git-manager`. Tekton marca forja en `execution.md`.

## Fases declarativas

```yaml
phases:
  - id: t0_ola0_red
    name: "Ola 0 — oráculos en rojo"
    intent: "Capturar oracle-red.log: run_cli use_mcp false sin -f; spawn CLI sin --model; resolve_phase_model ignora payload; phase_reports AUT-358/359 resolved_model composer-2.5; vacuna roja aut361_."
    delegates_to: ["agent:tekton", "skill:shell-executor"]
  - id: t1_force_flag_without_mcp
    name: "Flag -f headless sin MCP"
    intent: "D1–D3: helper _ensure_headless_force_flag; run_cli añade -f aunque use_mcp sea false; --approve-mcps y --workspace siguen solo con MCP."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: t2_dispatch_model_flag
    name: "Despacho --model desde payload"
    intent: "D4–D8: resolve_dispatch_model prefiere doc.resolved_model; run_cli pasa --model; sobre alineado; L-SEAL intacto; reescribir vacuna AUT-346 de argv."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: t3_verify_close
    name: "Vacunas y oráculos verdes"
    intent: "aut361_ verdes; regresión llm_usage + timeout + aut346; verify-compiled-capsules; implementation.md y execution.md."
    delegates_to: ["agent:tekton", "skill:shell-executor", "tool:sddia-qa"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0** | Baseline + `oracle-red.log` **antes** de mutar `run_cli` / `run_agent_phase` productivos. Evidencia: `fs_read` L1580-1591, L491-504, L2299-2314, L602-619; phase_reports AUT-358/359; vacuna roja `aut361_run_cli_use_mcp_false_adds_force` y ausencia de `--model`. | AC-1, AC-2 |
| **T1** | D1–D3: `-f` en todo AGENT_PHASE CLI `cursor-agent`/`agent`; MCP flags intactos. | AC-1 |
| **T2** | D4–D8: despacho `--model`; preferir payload; sobre = id despachado; L-SEAL; actualizar test AUT-346 de argv. | AC-2, AC-3, AC-4 |
| **T3** | Vacunas `aut361_` completas; regresión llm_usage, timeout, `aut346`; `verify-compiled-capsules`; `implementation.md` / `execution.md`. Git sólo git-manager. Cero `docs/todos/`. Cero mutación de `agent_runtime.rs` ni genoma. | AC-1..AC-5 |

## Orden

```text
T0 → T1 → T2 → T3
```

T1 asume el rojo de T0. T2 asume `-f` de T1. T3 exige T1–T2.

## Oráculos

| Momento | Comando | Expectativa |
|---------|---------|-------------|
| Ola 0 | `fs_read` sitios locked + phase_reports AUT-358/359 + unittest `aut361_` rojo | rojo documentado; vacuna nueva falla |
| Post T1 | `aut361_run_cli_use_mcp_false_adds_force` + `..._use_mcp_true_keeps_approve_and_force` | AC-1 |
| Post T2 | vacunas `--model` / payload / sobre / custom CLI + llm_usage D8 | AC-2, AC-3, AC-4 |
| Post T3 | unittest aut361 + llm_usage + timeout; `sddia-qa run-cargo-test --lib aut346`; `verify-compiled-capsules --json` | AC-5 |
| Post T3 | porcelain entrega vía git-manager | alcance touchpoints spec + docs persist |

Oráculos Python: `skill:shell-executor` (`python3 …`). MCP `run_check` deniega `python3` (Cerbero). Cargo/QA: `SddIA/target/release/sddia-qa`.

## Invariantes

- Artefactos del piloto sólo vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager`.
- KM / `docs/todos/`: sólo `agent:cumulo` o `Kaizen_Alert_Required`.
- L-SEAL AUT-346: no copiar id de despacho a `usage.model`.
- `agent_runtime.rs` fuera de alcance (payload ya trae `resolved_model`).
- `execution.md` cierra literalmente los slugs `t0_ola0_red`, `t1_force_flag_without_mcp`, `t2_dispatch_model_flag`, `t3_verify_close`.
