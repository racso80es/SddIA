---
feature_name: aut-362
created: "2026-12-30"
process: bug-fix
phase: design
branch_name: fix/aut-362
persist_ref: docs/fixes/aut-362
pbi_ref: AUT-362
tracker_ref: AUT-362
execution_id: "a4f4394e-138a-4d8a-ab4b-5f5e34f26740"
priority: high
effort_est: S
value_class: BLINDAJE
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - AUT-122
  - AUT-346
  - AUT-354
  - AUT-361
impacts_doc: false
dedalo_verdict: ok
---

# Spec — AUT-362: Aislamiento de comando Antigravity, propagación dual de `resolved_model` y alineación `llm_provider` ↔ `usage.provider` en `agent_runtime.rs`

Entrada: `objectives.md` + semilla **BUG-RT-2 / AUT-362** + canal tracker `.SddIA/state/tracker-outbound/AUT-362.jsonl`. `PersistKind::Fix` → `docs/fixes/aut-362` (`sw_cycle_persist` `resolve_persist_ref` kind `bug-fix` slug `aut-362` → `canonical: docs/fixes/aut-362`, `legacy_alias: false`).
Este `spec.md` junto a `plan.md` son el contrato ejecutable de Tekton. Se emite blueprint (`plan.md`) porque el fix aborda tres defectos diferenciados en `agent_runtime.rs` más Ola 0 (`oracle-red.log`) y recompilación ELF KA-TOR-01 de `execute-process`.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `docs/fixes/aut-362/objectives.md` | OK — rama `fix/aut-362`, `persist_ref`, `execution_id`, misión completa. |
| Semilla runtime AUT-362 | OK — BUG-RT-2 (P7 `agent_runtime.rs`): (1) herencia indebida de `SDDIA_AGENT_RUNTIME_CMD` en `AntigravityAgentRuntimeAdapter`; (2) `build_agent_command`/`execute_cli_subcommand` omiten propagar `resolved_model` (`SDDIA_AGENT_RUNTIME_MODEL` y payload JSON); (3) `llm_provider` desalineado respecto a `usage.provider` del subproceso real. |
| Canal Linear AUT-362 | `.SddIA/state/tracker-outbound/AUT-362.jsonl` registra `refine-item` (2026-12-30T15:33Z) y lifecycle `bug-fix` (15:35Z). Cuerpo del issue **no** materializado como fichero local `AUT-362`. |
| MCP `sw_cycle_persist` | `persist_ref: docs/fixes/aut-362`, `canonical: docs/fixes/aut-362`, `legacy_alias: false`. |
| MCP `git_status` | `?? docs/fixes/aut-362/` |
| `SddIA/core/cumulo.paths.json` | OK — `fixPath: docs/fixes`, `instance.llm_runtime_local: .SddIA/llm-runtime.local.json`. |
| `.SddIA/project.md` | OK — `tracker.provider: linear`. |
| `.SddIA/llm-runtime.local.json` | OK — `active_provider: antigravity`, sin `providers.antigravity.command`; `models: { reasoning: gemini-4-neon, audit: gemini-4-neon, execution: gemini-4-hydrogen }`. |
| `SddIA/library/norms/capability-contracts/agent.runtime.schema.json` | OK — `llm_provider` string `minLength: 1`; `provider_mode` enum; `resolved_model` string\|null. |
| `docs/features/inyeccion-di-proveedores-llm/spec.md` (AUT-122 §3) | OK — `CursorAgentRuntimeAdapter` usa `SDDIA_AGENT_RUNTIME_COMMAND` o `providers.cursor.command`; `AntigravityAgentRuntimeAdapter` es `InteractiveRelay` por defecto salvo comando propio; `LocalLlmAgentRuntimeAdapter` usa `providers.local-llm` (`command`/`endpoint`). |
| `agent_runtime.rs` L23, L402 | OK — `const ENV_CMD: &str = "SDDIA_AGENT_RUNTIME_COMMAND";` (abreviada `SDDIA_AGENT_RUNTIME_CMD` en la semilla). No existe `const ENV_MODEL`; `"SDDIA_AGENT_RUNTIME_MODEL"` está hardcodeado solo en `env_model_override` L402. |
| `agent_runtime.rs` L1374-1410 | OK — `build_agent_command` inyecta `ENV_DEPTH`, `ENV_TIMEOUT`, `ENV_TIMEOUT_EXEC`; **omite** `SDDIA_AGENT_RUNTIME_MODEL`. |
| `agent_runtime.rs` L1489-1588 | OK — `execute_cli_subcommand` llama `build_agent_command` sin modelo (L1535) y escribe `&req.payload` en `stdin` (L1561) sin asegurar `resolved_model` desde `req.resolved_model`. |
| `agent_runtime.rs` L1763-1785 | OK — `execute_cli_subcommand` fija `provider_id: provider_id.into()` (L1772), ignorando `usage.provider` del JSON devuelto por el subproceso. |
| `agent_runtime.rs` L1849-1915, L1992-2132 | OK — `AgentRuntimeDiFactory::resolve` L2079-2085 aplica `.or(env_cmd)` incondicionalmente a **todos** los proveedores, inyectando `SDDIA_AGENT_RUNTIME_COMMAND` en `AntigravityAgentRuntimeAdapter`. |
| `agent_runtime.rs` L2456-2464 | OK — `invoke_agent_phase` asigna `entry["llm_provider"] = json!(result.provider_id)`. |
| `sddia-aduana/.../execution_telemetry_peaje.rs` L96-98 | OK — el peaje lee `/data/usage` y `/result/data/usage` para sellar `dto.llm_usage.provider`. |
| `llm_interaction_audit.rs` L406-425 | OK — auditoría lee `phase_entry["llm_provider"]` (quedaba desalineado vs peaje). |
| Evidencia viva AUT-361 `.SddIA/workspaces/bug-fix/0602923e-.../phase_reports.json` | OK — `design` y `execution` muestran `llm_provider: "antigravity"`, `provider_mode: "headless_cli"` mientras `runtime_response.data.usage.provider == "cursor"`. |
| Oráculos baseline en Diseño (`sddia-qa` vía MCP `run_check`) | `agent_runtime::tests` → 49 passed; `aut346` → 4 passed; `aut354_ac3_p7_line_budget` → 1 passed; `verify-compiled-capsules --json` → `success: true`, `binary_count: 42`, `crate_count: 42`, `stale_count: 0`, `missing_count: 0`. |

Carga Dedalo: `cumulo.paths.json` SSOT verificado; `features-documentation-pattern` v1.3.0 + proceso `bug-fix` v1.4.4 activos; RBAC Tekton cubre `filesystem-manager`, `git-manager`, `shell-executor` y `sddia-qa`. Requisitos mecanizables sin ambigüedad: no escala a Mayeuta.

## Problema

En `SddIA/engine/execute-process/src/engine/agent_runtime.rs` existen tres defectos acoplados en el ciclo DI → spawn CLI → telemetría de fase.

### Fuga 1 — `AntigravityAgentRuntimeAdapter` hereda `SDDIA_AGENT_RUNTIME_COMMAND` de otro proveedor

En `AgentRuntimeDiFactory::resolve` (L1992-1995, L2079-2085):

```text
env_cmd := env("SDDIA_AGENT_RUNTIME_COMMAND")   # en host: kalma2-agent-runtime-cursor.sh
cfg_command := providers[active_provider].command.or(env_cmd)
```

Cuando `.SddIA/llm-runtime.local.json` tiene `active_provider: "antigravity"` y **no** declara `providers.antigravity.command` (caso actual de la instancia y del contrato AUT-122 `transport_mode: "interactive_relay"`), `cfg_command` hereda `SDDIA_AGENT_RUNTIME_COMMAND` (el wrapper CLI de Cursor). `has_command` pasa a `true`, `AntigravityAgentRuntimeAdapter.mode()` pasa a `HeadlessCli`, y `invoke()` spawnea el runtime de Cursor etiquetado como `"antigravity"`, en lugar de operar en `InteractiveRelay` (`awaiting_agents` o `fail_fast` → `PROVIDER_UNATTENDED_UNSUPPORTED`). El mismo riesgo de herencia cruzada afecta a `local-llm` si falta `providers.local-llm.command`.

*Nota terminológica:* la semilla refiere la variable como `SDDIA_AGENT_RUNTIME_CMD`; la constante real en `agent_runtime.rs` L23 es `ENV_CMD = "SDDIA_AGENT_RUNTIME_COMMAND"`.

### Fuga 2 — `build_agent_command` y `execute_cli_subcommand` omiten propagar `resolved_model`

1. `build_agent_command` (L1374-1410) solo exporta `ENV_DEPTH`, `ENV_TIMEOUT` y `ENV_TIMEOUT_EXEC`. No recibe `resolved_model` ni exporta `SDDIA_AGENT_RUNTIME_MODEL` al entorno del subproceso hijo (ni limpia un valor stale heredado del padre cuando el modelo efectivo es `None`).
2. `execute_cli_subcommand` (L1489-1588) llama a `build_agent_command` sin modelo (L1535) y escribe `&req.payload` directo en `stdin` (L1561) sin asegurar que el objeto JSON incluya `"resolved_model"` a partir de `req.resolved_model`. Cualquier invocación directa a `execute_cli_subcommand` / adaptadores donde `req.resolved_model` es `Some(m)` y `req.payload` no lo contiene (o lo trae `null`/vacío) deja al CLI sin modelo tanto en env como en JSON `stdin`.

### Fuga 3 — Telemetría `llm_provider` desalineada respecto a `usage.provider`

En `execute_cli_subcommand` (L1763-1785), el resultado construye `provider_id: provider_id.into()` (el proveedor configurado del adaptador) sin inspeccionar `usage.provider` en el JSON `body` emitido por el subproceso (`/data/usage/provider` o `/result/data/usage/provider`). `invoke_agent_phase` L2458 escribe `entry["llm_provider"] = json!(result.provider_id)`.

Consecuencia observable en `phase_reports.json` de AUT-361: `entry["llm_provider"] == "antigravity"` mientras `runtime_response.data.usage.provider == "cursor"` y el peaje `sddia-aduana` sella `dto.llm_usage.provider == Some("cursor")`. `llm_interaction_audit.rs` L407 registra `"antigravity"` contradiciendo al subproceso real y al ledger de peaje.

## Reproducción (locked)

1. `fs_read` `agent_runtime.rs` L2079-2112: `.or(env_cmd)` incondicional para `antigravity` y `local-llm`.
2. `fs_read` `agent_runtime.rs` L1374-1410 y L1535-1563: `build_agent_command` sin `resolved_model`/`SDDIA_AGENT_RUNTIME_MODEL`; `execute_cli_subcommand` serializa `&req.payload` sin sincronizar `req.resolved_model`.
3. `fs_read` `agent_runtime.rs` L1763-1785 y L2456-2464: `provider_id: provider_id.into()` ignora `body.pointer("/data/usage/provider")`.
4. `fs_read` `.SddIA/workspaces/bug-fix/0602923e-c337-4077-9139-0bbe644cb99f/phase_reports.json`: `llm_provider: "antigravity"` vs `usage.provider: "cursor"`.
5. Vacunas rojas Ola 0 (`aut362_*`): añadidas en `agent_runtime::tests` y ejecutadas **antes** de mutar código productivo, capturando el fallo real en `docs/fixes/aut-362/oracle-red.log`.

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| Herencia `ENV_CMD` | `AgentRuntimeDiFactory::resolve` L2085 aplica `.or(env_cmd)` a todos los proveedores en lugar de acotarlo a `cursor`. |
| Env hijo | `build_agent_command` L1374 no tiene parámetro `resolved_model` ni exporta `SDDIA_AGENT_RUNTIME_MODEL`. |
| Payload `stdin` | `execute_cli_subcommand` L1561 serializa `&req.payload` sin inyectar/sincronizar `req.resolved_model`. |
| Proveedor efectivo | `execute_cli_subcommand` L1772 ignora `/data/usage/provider` y `/result/data/usage/provider` al rellenar `AgentExecutionResult.provider_id`. |

## Directrices (D1–D10)

| ID | Decisión |
|----|----------|
| **D1** | Extraer helper puro `resolve_provider_command(active_provider: &str, provider_cfg: Option<&Value>, env_cmd: Option<String>) -> Option<String>`. Precedencia: (1) `provider_cfg["command"]` string no vacío tras `trim()`; (2) si falta y `active_provider == "cursor"`, fallback a `env_cmd` (`SDDIA_AGENT_RUNTIME_COMMAND`); (3) para `"antigravity"` y `"local-llm"` sin `providers.<p>.command`, devolver `None` (`has_command = false`). Así `AntigravityAgentRuntimeAdapter` permanece en `InteractiveRelay` salvo `providers.antigravity.command` explícito; `cursor` conserva compatibilidad total. |
| **D2** | Declarar `const ENV_MODEL: &str = "SDDIA_AGENT_RUNTIME_MODEL";` (reutilizar en `env_model_override` L402 y `clear_agent_env` en tests). Añadir parámetro `resolved_model: Option<&str>` a `build_agent_command`: si `Some(m)` no vacío tras `trim()`, ejecutar `cmd.env(ENV_MODEL, m)`; si `None`/vacío, ejecutar `cmd.env_remove(ENV_MODEL)` para impedir herencia stale del padre. |
| **D3** | En `execute_cli_subcommand`, resolver `effective_model`: `req.resolved_model` (trim, no vacío) → fallback `req.payload.get("resolved_model")` (string trim, no vacío). Pasar `effective_model.as_deref()` a `build_agent_command`. Antes de escribir en `stdin`, clonar `req.payload` y, si `effective_model` es `Some(m)` y el payload es objeto JSON, insertar `payload["resolved_model"] = json!(m)`. |
| **D4** | Extraer helper puro `extract_observed_usage_provider(body: &Value) -> Option<String>` que consulta `body.pointer("/data/usage/provider").or_else(|| body.pointer("/result/data/usage/provider"))`, recorta whitespace y descarta vacíos/no-strings (paridad exacta con `sddia-aduana::provider_usage_from_state` L96-98). En `execute_cli_subcommand` L1772, asignar `provider_id: extract_observed_usage_provider(&body).unwrap_or_else(|| provider_id.to_string())`. |
| **D5** | Fallbacks seguros: si el subproceso falla antes de devolver JSON (spawn, stdin, timeout, interrupted, stdout vacío, JSON inválido) o devuelve JSON sin `usage.provider` no vacío, `provider_id` conserva el `provider_id` del adaptador. Nunca emite `null` ni string vacío (`agent.runtime.schema.json`). |
| **D6** | L-SEAL (`AUT-346`) y `AUT-361` intactos: `effective_model` es despacho; prohibido copiarlo a `usage.model`. Cero cambios en `sddia-aduana`, `sddia-io` o `kalma2-agent-runtime-cursor.py`. Suite `aut346` debe seguir verde. |
| **D7** | Presupuesto P7 (`AUT-354`): mantener el cambio conciso y compacto para que `aut354_ac3_p7_line_budget` (`<= 107_988` líneas en `execute-process`) siga verde. |
| **D8** | Vacunas unitarias en `agent_runtime::tests` con prefijo `aut362_` (nombres ≤ 128 B, herméticas con `env_lock()` + `clear_agent_env()` + `mock_script`, 0 red): ver tabla L4. Actualizar `clear_agent_env()` para limpiar también `ENV_MODEL` y `SDDIA_LLM_ACTIVE_PROVIDER`. |
| **D9** | KA-TOR-01: al mutar Rust en `execute-process`, Tekton debe recompilar el binario release (`cd SddIA && CARGO_TARGET_DIR=$PWD/target cargo build --release -p execute-process`, verificando `protoc` en PATH si hace falta) y pasar `verify-compiled-capsules --json` con `success: true`, `stale_count: 0`, `missing_count: 0`. |
| **D10** | Radio cerrado: solo `SddIA/engine/execute-process/src/engine/agent_runtime.rs` (+ ELF release gitignored) y artefactos bajo `docs/fixes/aut-362/`. **0 B** en scripts Python, `sddia-aduana`, genoma `SddIA/*` ni `docs/todos/`. `impacts_doc: false`. Git exclusivamente vía `skill:git-manager`. |

Mapa locked post-fix:

| Escenario | Resultado esperado |
|-----------|--------------------|
| `active_provider: "antigravity"`, sin `providers.antigravity.command`, `ENV_CMD` apuntando a script de otro proveedor, `pause_awaiting_agents` | `status: "awaiting_agents"`, `provider_mode: "interactive_relay"`, `llm_provider: "antigravity"`, `ENV_CMD` **no** se ejecuta |
| Idem con `unattended_policy: "fail_fast"` | `status: "failed"`, `error_code: "PROVIDER_UNATTENDED_UNSUPPORTED"`, `ENV_CMD` **no** se ejecuta |
| `active_provider: "antigravity"`, **con** `providers.antigravity.command` explícito | `provider_mode: "headless_cli"`, ejecuta el comando propio de `antigravity` |
| `active_provider: "cursor"` (o sin `.SddIA/llm-runtime.local.json`), sin `providers.cursor.command`, con `ENV_CMD` | `provider_mode: "headless_cli"`, ejecuta `ENV_CMD` (sin regresión) |
| `execute_cli_subcommand` con `req.resolved_model = Some("claude-opus-5-5")` y `req.payload` sin `"resolved_model"` (o `null`) | Subproceso recibe `SDDIA_AGENT_RUNTIME_MODEL=claude-opus-5-5` **y** `stdin` JSON con `"resolved_model": "claude-opus-5-5"` |
| `execute_cli_subcommand` con `resolved_model = None` y `SDDIA_AGENT_RUNTIME_MODEL=stale` en padre | Subproceso **no** ve `SDDIA_AGENT_RUNTIME_MODEL` (`env_remove`) |
| Subproceso devuelve `data.usage.provider = "cursor"` (o `result.data.usage.provider = "cursor"`) en adaptador `"antigravity"` | `result.provider_id == "cursor"` y `entry["llm_provider"] == "cursor"` |
| Subproceso omite `usage.provider` o emite `"   "` | `result.provider_id` y `entry["llm_provider"]` conservan el `provider_id` del adaptador |

## Solución

### Ola 0 — oráculo en rojo (antes de mutar producto)

Tekton materializa `docs/fixes/aut-362/oracle-red.log` con evidencia **real** antes de tocar código productivo:
1. Baseline hermético: `git_status`, `agent_runtime::tests` (49 passed), `aut346` (4 passed), `aut354_ac3_p7_line_budget` (1 passed).
2. Añadir primero los tests `aut362_*` en `agent_runtime::tests` y ejecutar `SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut362_` capturando el rojo en los tres frentes:
   - `antigravity` hereda `ENV_CMD` y ejecuta el mock script en vez de `awaiting_agents`/`interactive_relay`;
   - el mock CLI no recibe `SDDIA_AGENT_RUNTIME_MODEL` ni `payload.resolved_model`;
   - `entry["llm_provider"]` queda `"antigravity"` en vez de `"cursor"` reportado en `usage.provider`.

Prohibido mutar `AgentRuntimeDiFactory::resolve`, `build_agent_command` o `execute_cli_subcommand` antes de capturar ese rojo.

### L1 — Aislamiento de comando en `AgentRuntimeDiFactory::resolve` (AC-1)

Implementar D1 (`resolve_provider_command`) y sustituir `.or(env_cmd)` en L2079-2085. Verificar que `has_command` deriva del `cfg_command` ya aislado.

### L2 — Propagación dual de `resolved_model` (AC-2)

Implementar D2 (`ENV_MODEL`, parámetro `resolved_model: Option<&str>` en `build_agent_command`) y D3 (`effective_model`, env + JSON `stdin` sincronizado en `execute_cli_subcommand`).

### L3 — Alineación `llm_provider` ↔ `usage.provider` (AC-3)

Implementar D4 (`extract_observed_usage_provider`) y D5 (fallback seguro) en `execute_cli_subcommand` L1770-1784.

### L4 — Vacunas y regresión (AC-4, AC-5)

| Vacuna (`agent_runtime::tests`) | Oráculo |
|---------------------------------|---------|
| `aut362_antigravity_does_not_inherit_env_cmd_without_provider_command` | `antigravity` sin `providers.antigravity.command` + `ENV_CMD` → `awaiting_agents`/`interactive_relay` (y `fail_fast` → `PROVIDER_UNATTENDED_UNSUPPORTED`), sin spawnear `ENV_CMD`; con `providers.antigravity.command` explícito → `headless_cli` ejecuta |
| `aut362_cursor_still_inherits_env_cmd_without_provider_command` | `cursor` sin `providers.cursor.command` + `ENV_CMD` → `executed` / `headless_cli` |
| `aut362_execute_cli_propagates_resolved_model_env_and_payload` | `req.resolved_model = Some("claude-opus-5-5")` con `payload` sin clave → mock CLI afirma `env["SDDIA_AGENT_RUNTIME_MODEL"] == "claude-opus-5-5"` y `stdin["resolved_model"] == "claude-opus-5-5"`; y `resolved_model = None` limpia env stale del padre |
| `aut362_llm_provider_aligns_with_subprocess_usage_provider` | subproceso retorna `data.usage.provider = "cursor"` (y caso `result.data.usage.provider = "cursor"`) → `entry["llm_provider"] == "cursor"` |
| `aut362_llm_provider_falls_back_to_adapter_without_usage_provider` | subproceso sin `usage.provider` o con `"   "` → `entry["llm_provider"]` conserva el `provider_id` del adaptador |

Comandos de verificación (vía MCP `run_check` / `sddia-qa`):

```text
SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut362_
SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib agent_runtime::tests
SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut346
SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut354_ac3_p7_line_budget
SddIA/target/release/sddia-qa verify-compiled-capsules --json
```

Recompilación ELF release (KA-TOR-01, vía `skill:shell-executor` antes de `verify-compiled-capsules`):

```text
cd SddIA && CARGO_TARGET_DIR=$PWD/target cargo build --release -p execute-process
```

## Criterios de aceptación

| ID | Criterio | Oráculo mecánico |
|----|----------|------------------|
| **AC-1** | Sin `providers.antigravity.command`, `AntigravityAgentRuntimeAdapter` no hereda `SDDIA_AGENT_RUNTIME_COMMAND` (opera en `interactive_relay`: `awaiting_agents` o `fail_fast` → `PROVIDER_UNATTENDED_UNSUPPORTED`, sin spawnear `ENV_CMD`). Con `providers.antigravity.command` explícito, ejecuta en `headless_cli`. `cursor` conserva herencia de `ENV_CMD`. | `aut362_antigravity_does_not_inherit_env_cmd_without_provider_command` + `aut362_cursor_still_inherits_env_cmd_without_provider_command`. |
| **AC-2** | `build_agent_command` y `execute_cli_subcommand` propagan el modelo efectivo tanto en env `SDDIA_AGENT_RUNTIME_MODEL` como en `payload["resolved_model"]` en `stdin` (y limpian `SDDIA_AGENT_RUNTIME_MODEL` heredado cuando el modelo efectivo es `None`). | `aut362_execute_cli_propagates_resolved_model_env_and_payload`. |
| **AC-3** | `execute_cli_subcommand` alinea `AgentExecutionResult.provider_id` (y por tanto `entry["llm_provider"]`) con `usage.provider` (`/data/usage/provider` o `/result/data/usage/provider`) reportado por el subproceso real, con fallback determinista al `provider_id` del adaptador cuando falta o es blanco. | `aut362_llm_provider_aligns_with_subprocess_usage_provider` + `aut362_llm_provider_falls_back_to_adapter_without_usage_provider`. |
| **AC-4** | Sin regresiones en `agent_runtime::tests`, peaje L-SEAL `aut346` y techo de líneas P7 `aut354_ac3_p7_line_budget`. | `sddia-qa run-cargo-test` en `agent_runtime::tests`, `aut346`, `aut354_ac3_p7_line_budget`. |
| **AC-5** | Radio cerrado (solo `agent_runtime.rs` + `docs/fixes/aut-362/`), cero `docs/todos/`, cero mutación genómica, y `execute-process` recompilado en release (KA-TOR-01) con `verify-compiled-capsules --json` → `success: true`, `stale_count: 0`, `missing_count: 0`. | `git_status` vía `git-manager` + `sddia-qa verify-compiled-capsules --json`. |

## Fuera de alcance

- Modificar `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py` (cubierto en AUT-361).
- Modificar `sddia-aduana/src/engine/execution_telemetry_peaje.rs`, `sddia-io` o relajar L-SEAL (`AUT-346`).
- Introducir nuevas variables de entorno por proveedor fuera de `SDDIA_AGENT_RUNTIME_COMMAND` y `SDDIA_AGENT_RUNTIME_MODEL`.
- Cambiar `.SddIA/llm-runtime.local.json` o `capability-bindings.md` o genoma `SddIA/process|agents|skills`.
- Crear ficheros en `docs/todos/` o editar `{persist}/_agent_handoff.md`.
- Bypass `SDDIA_SKIP_HOOKS` / `SDDIA_LAB_ALLOW_DIRTY` / git crudo fuera de `skill:git-manager`.

## Touchpoints (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/agent_runtime.rs` | D1–D5 (`resolve_provider_command`, `ENV_MODEL`, `build_agent_command`, `execute_cli_subcommand`, `extract_observed_usage_provider`) + D8 (vacunas `aut362_*` + `clear_agent_env`) |
| `SddIA/target/release/execute-process` | Rebuild release KA-TOR-01 (gitignored; requerido para `stale_count: 0`) |
| `docs/fixes/aut-362/` | `oracle-red.log` (Ola 0), `oracle-green.log`, `implementation.md`, `execution.md` |

**Conservar:** evaluación perezosa `ThinkingProfile::Deterministic`, inyección mock `with_mock_agent_runtime`, sin auto-failover (`ERR_PROVIDER_QUOTA_EXCEEDED`, `ERR_PROVIDER_TIMEOUT`, `ERR_PROVIDER_UNAVAILABLE`), suelo de timeout `MIN_EXECUTION_TIMEOUT_SECS`, MCP smoke, L-SEAL `aut346`, y presupuesto de líneas `aut354_ac3_p7_line_budget`.

## Impacto en Documentación

- `impacts_doc: false`. El comportamiento restaurado en D1 coincide con el contrato ya publicado en AUT-122 (`inyeccion-di-proveedores-llm/spec.md` §3) y `agent.runtime.schema.json`.

## Remisiones

| Ítem | Destino |
|------|---------|
| Semilla | **AUT-362** / BUG-RT-2 |
| Contrato DI proveedores LLM | **AUT-122** (`docs/features/inyeccion-di-proveedores-llm/spec.md`) |
| Sello telemetría L-SEAL | **AUT-346** (`execution_telemetry_peaje.rs`) |
| Presupuesto de líneas P7 | **AUT-354** (`aut354_oracles.rs`) |
| Bug hermano prótesis Cursor | **AUT-361** / BUG-RT-1 (`docs/fixes/aut-361/spec.md`) |
| Oráculo primero | `KZ-PRM-01` / `features-documentation-pattern` v1.3.0 |

## Nota canal Linear

Cuerpo del issue **AUT-362** no materializado como fichero local en la raíz ni bajo `docs/todos/`. El canal único verificado es `.SddIA/state/tracker-outbound/AUT-362.jsonl`. Diseño anclado en `objectives.md`, semilla BUG-RT-2, código vivo de `agent_runtime.rs`, evidencia viva de `phase_reports.json` (AUT-361) y baseline ejecutado con `sddia-qa`.

## Veredicto Dedalo

`dedalo_verdict: ok` — blueprint mecanizable (talla S); handoff a Tekton vía `plan.md`.
