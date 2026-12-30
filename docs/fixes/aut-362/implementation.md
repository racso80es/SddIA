---
feature_name: aut-362
created: "2026-12-30"
process: bug-fix
branch_name: fix/aut-362
persist_ref: docs/fixes/aut-362
tracker_ref: AUT-362
pbi_ref: AUT-362
execution_id: "a4f4394e-138a-4d8a-ab4b-5f5e34f26740"
agent: tekton
phase: Ejecución
status: forge-complete
norm_ref: features-documentation-pattern
related:
  - AUT-122
  - AUT-346
  - AUT-354
  - AUT-361
items:
  - SddIA/engine/execute-process/src/engine/agent_runtime.rs
  - docs/fixes/aut-362/oracle-red.log
  - docs/fixes/aut-362/oracle-green.log
  - docs/fixes/aut-362/implementation.md
  - docs/fixes/aut-362/execution.md
---

# Implementación — AUT-362

PBI: fichero local `AUT-362` ausente; canal `.SddIA/state/tracker-outbound/AUT-362.jsonl`. Contrato: `docs/fixes/aut-362/spec.md` + `docs/fixes/aut-362/plan.md` + semilla BUG-RT-2.

## T0 — Ola 0 oráculos en rojo

Evidencia en `docs/fixes/aut-362/oracle-red.log`. Antes de mutar código productivo se capturó el baseline (`agent_runtime::tests` 49 passed, `aut346` 4 passed, `aut354_ac3_p7_line_budget` 1 passed, `verify-compiled-capsules` `stale_count: 0`), se añadieron las 5 vacunas `aut362_*` (y limpieza de `ENV_MODEL` / `SDDIA_LLM_ACTIVE_PROVIDER` en `clear_agent_env`) y se ejecutó `sddia-qa run-cargo-test --lib aut362_` en rojo (`2 passed; 3 failed`) reproduciendo las 3 fugas.

## T1 — Aislamiento de `SDDIA_AGENT_RUNTIME_COMMAND` (D1, AC-1)

- Extraído helper puro `resolve_provider_command(active_provider: &str, provider_cfg: Option<&Value>, env_cmd: Option<String>) -> Option<String>`.
- Precedencia: (1) `providers.<active_provider>.command` no vacío tras `trim()`; (2) fallback a `ENV_CMD` (`SDDIA_AGENT_RUNTIME_COMMAND`) **solo** si `active_provider == "cursor"`; (3) `None` para `antigravity` y `local-llm` sin comando propio (`has_command = false`).
- `AgentRuntimeDiFactory::resolve` reemplaza `.or(env_cmd)` por `resolve_provider_command(&active_provider, provider_cfg, env_cmd)`.

## T2 — Propagación dual de `resolved_model` (D2–D3, AC-2)

- Declarada `const ENV_MODEL: &str = "SDDIA_AGENT_RUNTIME_MODEL";` reutilizada en `env_model_override` y `clear_agent_env`.
- `build_agent_command` recibe `resolved_model: Option<&str>`: exporta `ENV_MODEL` si es no vacío tras `trim()`, o ejecuta `cmd.env_remove(ENV_MODEL)` si es `None`/vacío (evitando herencia stale del padre).
- `execute_cli_subcommand` calcula `effective_model` (`req.resolved_model` → fallback `req.payload.get("resolved_model")`), lo pasa a `build_agent_command` y, si es `Some(m)` y `req.payload` es objeto JSON, clona e inserta `payload["resolved_model"] = json!(m)` antes de escribir en `stdin`.

## T3 — Alineación `llm_provider` ↔ `usage.provider` (D4–D5, AC-3)

- Extraído helper puro `extract_observed_usage_provider(body: &Value) -> Option<String>` que consulta `/data/usage/provider` y fallback `/result/data/usage/provider` (paridad con `sddia-aduana::provider_usage_from_state`), recortando whitespace y descartando vacíos/no-strings.
- `execute_cli_subcommand` asigna `provider_id: extract_observed_usage_provider(&body).unwrap_or_else(|| provider_id.to_string())`, conservando el `provider_id` del adaptador en errores tempranos o ausencia de `usage.provider`.

## T4 — Regresión, KA-TOR-01 y touchpoints (AC-4, AC-5)

- Host IDE `[BYPASS_PROVISIONAL_IDE]`: `cargo test --lib` (`1416` + `180` passed, `-Dwarnings`), `cargo build` debug+release `-p execute-process -p sddia-qa`, `--seal-capsules` multiperfil (`42/42` release y debug).
- `verify-compiled-capsules --json`: `success: true`, `binary_count: 42`, `crate_count: 42`, `stale_count: 0`, `missing_count: 0`.

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/agent_runtime.rs` | D1–D5 + D8 (`aut362_*` y `clear_agent_env`) |
| `docs/fixes/aut-362/oracle-red.log` | Evidencia Ola 0 rojo + baseline |
| `docs/fixes/aut-362/oracle-green.log` | Evidencia post-fix y estado KA-TOR-01 |
| `docs/fixes/aut-362/implementation.md` | Este registro |
| `docs/fixes/aut-362/execution.md` | Estado de fases y oráculos |
