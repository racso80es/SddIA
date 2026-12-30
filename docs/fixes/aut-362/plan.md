---
feature_name: aut-362
created: "2026-12-30"
process: bug-fix
branch_name: fix/aut-362
persist_ref: docs/fixes/aut-362
tracker_ref: AUT-362
pbi_ref: AUT-362
agent: dedalo
phase: design
status: design-ready
effort_est: S
value_class: BLINDAJE
norm_ref: features-documentation-pattern
purpose: Blueprint — aislamiento comando Antigravity, propagacion resolved_model y alineacion llm_provider en agent_runtime.rs (AUT-362)
phases:
  - id: t0_ola0_red
    name: Ola 0 oraculos en rojo
    status: done
  - id: t1_antigravity_cmd_isolation
    name: Aislamiento SDDIA_AGENT_RUNTIME_COMMAND por proveedor
    status: done
  - id: t2_propagate_resolved_model
    name: Propagacion dual resolved_model en build_agent_command y execute_cli_subcommand
    status: done
  - id: t3_align_llm_provider_usage
    name: Alineacion llm_provider con usage.provider del subproceso
    status: done
  - id: t4_verify_rebuild_close
    name: Regresion, rebuild ELF KA-TOR-01 y cierre de forja
    status: done
execution_id: "a4f4394e-138a-4d8a-ab4b-5f5e34f26740"
---
# Plan — AUT-362

Blueprint alineado a `spec.md`. Un commit por tarea vía `skill:git-manager`. Tekton registra progreso y cierre en `execution.md` usando literalmente los slugs de `phases`.

## Fases declarativas

```yaml
phases:
  - id: t0_ola0_red
    name: "Ola 0 — oráculos en rojo"
    intent: "Capturar baseline hermético y oracle-red.log añadiendo primero las vacunas aut362_* en agent_runtime::tests y ejecutando sddia-qa run-cargo-test --lib aut362_ en rojo antes de mutar código productivo."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: t1_antigravity_cmd_isolation
    name: "Aislamiento SDDIA_AGENT_RUNTIME_COMMAND por proveedor"
    intent: "D1: extraer resolve_provider_command en AgentRuntimeDiFactory::resolve; solo cursor hereda ENV_CMD; antigravity y local-llm requieren providers.<p>.command explícito o quedan en None."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: t2_propagate_resolved_model
    name: "Propagación dual resolved_model"
    intent: "D2–D3: declarar ENV_MODEL; extender build_agent_command con resolved_model (env/env_remove SDDIA_AGENT_RUNTIME_MODEL); sincronizar payload['resolved_model'] en execute_cli_subcommand."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: t3_align_llm_provider_usage
    name: "Alineación llm_provider ↔ usage.provider"
    intent: "D4–D5: extraer extract_observed_usage_provider (/data/usage/provider y /result/data/usage/provider) y alinear AgentExecutionResult.provider_id en execute_cli_subcommand con fallback seguro al adaptador."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: t4_verify_rebuild_close
    name: "Regresión, rebuild ELF KA-TOR-01 y cierre de forja"
    intent: "D6–D10: correr aut362_, agent_runtime::tests, aut346, aut354_ac3_p7_line_budget; recompilar execute-process --release (KA-TOR-01); validar verify-compiled-capsules stale_count=0; materializar oracle-green.log, implementation.md y execution.md."
    delegates_to: ["agent:tekton", "skill:shell-executor", "tool:sddia-qa"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0** | Baseline hermético + añadir vacunas `aut362_*` (y limpiar `ENV_MODEL`/`SDDIA_LLM_ACTIVE_PROVIDER` en `clear_agent_env`) + ejecutar `sddia-qa run-cargo-test --json -- -p execute-process --lib aut362_` en rojo y guardar `docs/fixes/aut-362/oracle-red.log` **antes** de mutar producción. | AC-1, AC-2, AC-3 |
| **T1** | D1: `resolve_provider_command` en `AgentRuntimeDiFactory::resolve`; verificar `aut362_antigravity_does_not_inherit_env_cmd_without_provider_command` y `aut362_cursor_still_inherits_env_cmd_without_provider_command` en verde. | AC-1 |
| **T2** | D2–D3: `ENV_MODEL`, `build_agent_command(..., resolved_model: Option<&str>)`, propagación dual env + JSON `stdin` en `execute_cli_subcommand`; verificar `aut362_execute_cli_propagates_resolved_model_env_and_payload` en verde. | AC-2 |
| **T3** | D4–D5: `extract_observed_usage_provider(&body)` y alineación de `provider_id` en `execute_cli_subcommand`; verificar `aut362_llm_provider_aligns_with_subprocess_usage_provider` y `aut362_llm_provider_falls_back_to_adapter_without_usage_provider` en verde. | AC-3 |
| **T4** | Regresión completa (`agent_runtime::tests`, `aut346`, `aut354_ac3_p7_line_budget`), rebuild release `execute-process` (KA-TOR-01), `verify-compiled-capsules --json` (`success: true`, `stale_count: 0`), `oracle-green.log`, `implementation.md` y `execution.md`. Git solo vía `skill:git-manager`. | AC-1..AC-5 |

## Orden

```text
T0 → T1 → T2 → T3 → T4
```

T1–T3 consumen las vacunas en rojo de T0. T4 requiere T1–T3 cerradas antes de recompilar el ELF release.

## Oráculos

| Momento | Comando | Expectativa |
|---------|---------|-------------|
| Ola 0 (T0) | `SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut362_` | Rojo en los 3 frentes capturado en `oracle-red.log` |
| Post T1 | `SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut362_antigravity` y `aut362_cursor` | AC-1 verde |
| Post T2 | `SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut362_execute_cli_propagates_resolved_model` | AC-2 verde |
| Post T3 | `SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut362_llm_provider` | AC-3 verde |
| Post T4 | `sddia-qa run-cargo-test --json -- -p execute-process --lib agent_runtime::tests` + `aut346` + `aut354_ac3_p7_line_budget` | AC-4 verde |
| Post T4 (KA-TOR-01) | `cd SddIA && CARGO_TARGET_DIR=$PWD/target cargo build --release -p execute-process` + `SddIA/target/release/sddia-qa verify-compiled-capsules --json` | AC-5 (`success: true`, `stale_count: 0`, `missing_count: 0`) |
| Post T4 | `git_status` vía `skill:git-manager` | Solo `agent_runtime.rs` + `docs/fixes/aut-362/*` |

Nota operativa: todos los `run-cargo-test` y `verify-compiled-capsules` corren vía `SddIA/target/release/sddia-qa` (autorizado por MCP `run_check` / Cerbero). El rebuild `cargo build --release -p execute-process` corre vía `skill:shell-executor` (verificar `protoc` en PATH si `lance-encoding` lo exige).

## Invariantes

- Artefactos bajo `docs/fixes/aut-362` y mutaciones del piloto solo vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager`.
- KM / `docs/todos/`: solo `agent:cumulo` o `Kaizen_Alert_Required`.
- L-SEAL (`AUT-346`): no copiar `resolved_model` a `usage.model`; no mutar `sddia-aduana` ni `kalma2-agent-runtime-cursor.py`.
- Presupuesto P7 (`AUT-354`): `aut354_ac3_p7_line_budget` debe permanecer verde (`<= 107_988` líneas).
- `execution.md` cierra literalmente los slugs `t0_ola0_red`, `t1_antigravity_cmd_isolation`, `t2_propagate_resolved_model`, `t3_align_llm_provider_usage`, `t4_verify_rebuild_close`.
