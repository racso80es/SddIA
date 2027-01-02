---
feature_name: aut-378-ai-infra-matriz-multiproveedor-2-0-0
created: "2027-01-02"
updated: "2027-01-02"
process: feature
purpose: Especificación técnica — matriz declarativa multi-proveedor esquema 2.0.0, puente antigravity headless y purga de fallbacks silenciosos cursor (AUT-378)
base: main
scope: >-
  sddia-aduana: módulo llm_runtime_resolver (puro, 5 niveles, v1/v2, deep_audit, effort, cuota);
  execute-process: cableado en agent_runtime.rs, effort en CLI, fallback de cuota de un salto,
  purga de fallbacks cursor, L-SWITCH; llm_interaction_audit.rs; bounded_agent_memory.rs L93;
  kalma2-interact.md L22; instance.llm_runtime_example a 2.0.0; P7; 0 crates/deps nuevas
branch_name: feat/aut-378-ai-infra-matriz-multiproveedor-2-0-0
persist_ref: docs/features/aut-378-ai-infra-matriz-multiproveedor-2-0-0
pbi_ref: AUT-378
tracker_ref: AUT-378
execution_id: "fbc1a690-1f20-4d88-a0e9-3f7168cc7e74"
refinement_execution_id: "0fe9ffce-555a-4a70-b761-20e7b7443518"
norm_ref: features-documentation-pattern
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
mayeuta_verdict: ok
laudo: 1A-2A-3A-4A-5A
dedalo_verdict: ok
depends_on: []
effort_est: M
value_class: INFRA
baseline_sha: 6ecdd4d5
---

# Especificación técnica — aut-378-ai-infra-matriz-multiproveedor-2-0-0 (`AUT-378`)

Entrada: `objectives.md` + `clarify.md` (laudos `L-*`, AC-1…AC-4) + cuerpo canónico `item.refined.md` del refine `0fe9ffce-555a-4a70-b761-20e7b7443518` (verdict `refined`, `open_questions: []`). Canal tracker: Linear **AUT-378** (issue; canal outbound de instancia). PersistKind::Feature → `docs/features/aut-378-ai-infra-matriz-multiproveedor-2-0-0`. Laudo vinculante `1A / 2A / 3A / 4A / 5A`.

Esta spec cierra las decisiones que Mayeuta delegó a Dedalo (D5): nombre del módulo en `sddia-aduana`; re-anclaje de líneas al HEAD; forma exacta del schema `2.0.0`; cableado de `effort`; comportamiento de `switch-llm-provider` sobre configs `2.0.0`; delta LOC P7. **No** reabre el laudo. Hay blueprint (`plan.md`) porque la forja toca dos crates (`sddia-aduana`, `execute-process`), exige Ola 0 y rebuild KA-TOR-01.

## 0. Inventario de evidencia (revalidado Dedalo, 2027-01-02)

Anclas locked del PBI sobre `6ecdd4d5` se conservan como trazas (**L-ANCHOR**). D1 cita el árbol **actual** leído por MCP en esta fase.

| Hecho | Evidencia viva (HEAD de diseño) |
|-------|-------------------------------|
| `ThinkingProfile` cerrado `deterministic\|execution\|audit\|reasoning` | `agent_runtime.rs` L58–L65 |
| `load_local_runtime_config` no lee `schema_version` | L368–L382 |
| `switch_llm_provider` estampa siempre `schema_version: "1.0.0"` | L446 |
| Fallback silencioso factory default `"cursor"` | `AgentRuntimeDiFactory::resolve` L2108–L2120 (`unwrap_or_else(|| "cursor")`) |
| Modelos por `thinking_profile.as_str()`; sin slot `deep_audit` | L2143–L2149 |
| `execute_cli_subcommand` propaga `resolved_model` al payload; **no** propaga `effort` | L1576–L1632 |
| `AntigravityAgentRuntimeAdapter` headless solo si `command` no vacío | L1923–L1988 |
| `resolve_provider_command`: `command` explícito gana; solo `cursor` hereda `SDDIA_AGENT_RUNTIME_COMMAND` | L2056–L2075 |
| `invoke_agent_phase` ya recibe `process_name` y `agents` | L2226–L2231 |
| `AgentRuntimeDiFactory::resolve` hoy solo `(repo, inputs, thinking_profile)` | L2083–L2087; llamadas L2264 y L2322 |
| Fallbacks silenciosos `"cursor"` vigentes | `enrich_simulated_agent_entry` L878; factory L2120; lab-relay L2273; reentry-guard L2283; persist-conflict L2314 |
| Error de factory ya usa neutro `"unresolved"` | L2328 |
| Test `aut362_antigravity_does_not_inherit_env_cmd_without_provider_command` | L4174–L4272 |
| Test `no_auto_failover_on_quota_timeout_or_unavailable_and_mock_injection` | L3749+ |
| `maybe_record_agent_phase_execution` `unwrap_or("cursor")` (ancla locked `llm_interaction_audit.rs:L409` ya no coincide) | `llm_interaction_audit.rs` L411–L415 |
| Comentario acoplado al script `*-cursor.py` | `bounded_agent_memory.rs` L93 |
| `CLI Cursor` en intent de clasificación | `SddIA/process/kalma2-interact.md` L22 |
| `antigravity-cli-executor` acepta `model` y `effort` (`low\|medium\|high`) y emite `usage` | `main.rs` L74–L79, L158–L178, L258 |
| `sddia-aduana` hoy: env/Cúmulo/KA-TOR/envelope/spawn; **no** enruta LLM | `src/lib.rs`; `src/engine/mod.rs` |
| `execute-process` ya depende de `sddia-aduana`; `Cargo.toml` sin deps nuevas exigidas | `execute-process/Cargo.toml` |
| `instance.llm_runtime_example` declara `schema_version` `1.0.0` (baseline pre-implementación) | lectura MCP |
| `instance.llm_runtime_local` vigente **no** declara `schema_version` | lectura MCP; v1 (**L-V1**) |
| `wave-zero-probe` y `system-deep-audit` delegan fase cognitiva a `agent:argos` (`thinking_profile` audit) | frontmatter de ambos procesos |
| Superficie a preservar | `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py` |
| P7 | `aut354_ac3_p7_line_budget`: techo `109_000` sobre `execute-process` (`walkdir_rs` excluye `tests/`). `sddia-aduana` **no** entra en ese recuento. |
| Porcelain | `git_status` MCP: untracked `docs/audits/AUT-378.md` y `docs/features/aut-378-ai-infra-matriz-multiproveedor-2-0-0/` |

Carga Dedalo: `clarify.md` D6 leído; restricciones no relajables asumidas. Requisitos mecanizables: no escala a Mayeuta.

Anclas locked PBI (trazas, no reescritas): `L1397-1401`, `L1551-1575`, `L1898-1964`, `L2045-2126`, `L2440`, `L878`, `L2095`, `L2248`, `L2258`, `L2289`, `llm_interaction_audit.rs:L409`, `L4140-4235`, `antigravity-cli-executor` `L77-79` / `L110-222`.

## 1. Problema

`execute-process` resuelve un único `active_provider` global. No hay matriz por proceso, agente o perfil; no hay slot `deep_audit`; `effort` no llega al CLI; la cuota no admite fallback explícito; `antigravity` queda en `interactive_relay` salvo `command`; y la capa genérica cae en silencio a `"cursor"` cuando falta proveedor.

## 2. Decisiones Dedalo

### 2.1 Hogar y API del resolver (**L-HOME** / laudo `1A`)

| ID | Decisión |
|----|----------|
| **D-MOD** | Módulo `SddIA/engine/sddia-aduana/src/engine/llm_runtime_resolver.rs`. `pub mod llm_runtime_resolver` en `engine/mod.rs`. Reexport en `lib.rs`: `pub use engine::llm_runtime_resolver::{resolve_llm_runtime, LlmResolveQuery, LlmRuntimeResolution, LlmSchemaKind, QuotaPolicy, EffortLevel, LlmResolveError}`. |
| **D-PURE** | El resolver es puro: entrada `&serde_json::Value` + `LlmResolveQuery`; **0** I/O de fichero, HTTP o SDK. `execute-process` sigue cargando la config local de runtime (`instance.llm_runtime_local` / `load_local_runtime_config`) y pasa el `Value`. |
| **D-QUERY** | `LlmResolveQuery { process_name: &str, agent_ids: &[String], thinking_profile: &str, active_provider_env: Option<&str> }`. `thinking_profile` es el `as_str()` ya calculado (`execution\|audit\|reasoning\|deterministic`). |
| **D-OUT** | `LlmRuntimeResolution { schema: LlmSchemaKind, provider_id: String, model: Option<String>, effort: Option<EffortLevel>, model_slot: String, quota: QuotaPolicy, matched_level: &'static str }`. `matched_level` ∈ `{by_process_agent, by_process, by_agent, by_profile, active_provider, v1_active_provider}`. |
| **D-ERR** | `LlmResolveError { code, message }`. Códigos: `LLM_RUNTIME_SCHEMA_UNSUPPORTED`, `LLM_RUNTIME_PROVIDER_UNCONFIGURED`, `LLM_RUNTIME_EFFORT_INVALID`, `LLM_RUNTIME_QUOTA_FALLBACK_INVALID`, `LLM_RUNTIME_PROFILE_KEY_INVALID`. Fail-closed; sin fallback silencioso. |

### 2.2 Schema `2.0.0` (**L-V2**)

Documento raíz (claves nuevas; las de v1 se conservan):

```json
{
  "schema_version": "2.0.0",
  "active_provider": "cursor",
  "unattended_policy": "pause_awaiting_agents",
  "on_quota_exceeded": "fail_closed",
  "fallback_provider": "",
  "fallback_model": "",
  "providers": {
    "cursor": {
      "transport_mode": "headless_cli",
      "models": {
        "reasoning": "reasoning-tier-default",
        "audit": "audit-tier-default",
        "execution": "execution-tier-default",
        "deep_audit": "deep-audit-tier-default"
      }
    },
    "antigravity": {
      "transport_mode": "interactive_relay",
      "models": {
        "reasoning": "reasoning-tier-default",
        "audit": "audit-tier-default",
        "execution": "execution-tier-default",
        "deep_audit": "deep-audit-tier-default"
      }
    },
    "local-llm": {
      "transport_mode": "headless_api",
      "endpoint": "",
      "models": {
        "reasoning": "local-reasoning-default",
        "audit": "local-audit-default",
        "execution": "local-execution-default",
        "deep_audit": "local-deep-audit-default"
      }
    }
  },
  "by_profile": {
    "execution": { "provider": "cursor", "effort": "low" },
    "audit": { "provider": "cursor", "effort": "medium" },
    "reasoning": { "provider": "cursor", "effort": "high" }
  },
  "by_agent": {},
  "by_process": {
    "wave-zero-probe": { "provider": "cursor", "model_slot": "deep_audit" },
    "system-deep-audit": { "provider": "cursor", "model_slot": "deep_audit" }
  },
  "by_process_agent": {},
  "by_role": {
    "deep_audit": { "model_slot": "deep_audit" }
  }
}
```

| ID | Decisión |
|----|----------|
| **D-ENTRY** | Cada entrada de matriz (`by_*`) admite: string de `provider_id`, **o** objeto `{ provider?, model?, effort?, model_slot? }`. `provider` vacío en un nivel = ese nivel no declara proveedor (se sigue al siguiente). `model` si presente gana sobre `providers[provider].models[slot]`. |
| **D-KEYS** | `by_process_agent`: objeto anidado `{ "<process>": { "<agent>": Entry } }`. `by_process` / `by_agent` / `by_profile` / `by_role`: mapa plano. Claves de agente = slug sin prefijo `agent:` (`mayeuta`, `dedalo`, `tekton`, `argos`, …). |
| **D-PROF** | `by_profile` admite **estrictamente** `execution\|audit\|reasoning`. Cualquier otra clave (incl. `deep_audit`, `deterministic`) → `LLM_RUNTIME_PROFILE_KEY_INVALID` fail-closed. |
| **D-SLOT** | Slot de modelo: si `process_name` ∈ `{wave-zero-probe, system-deep-audit}` **o** la entrada ganadora declara `model_slot: "deep_audit"` **o** `by_role.deep_audit.model_slot == "deep_audit"` cuando el proceso es uno de esos dos → slot `deep_audit`. En otro caso, slot = `thinking_profile` (`audit` estándar). `ThinkingProfile` **no** gana variante `deep_audit` (**L-PROFILE** / laudo `3A`). |
| **D-EFFORT** | `effort` opcional en la entrada ganadora, o en `providers[provider].effort`. Enum `low\|medium\|high`. Ausente = `None` (no se inventa). Valor fuera de enum → `LLM_RUNTIME_EFFORT_INVALID`. |
| **D-NOSLUG** | El example y el resolver usan identificadores genéricos (`reasoning-tier-default`, …). `0` slugs comerciales hardcodeados en Rust. Roles `cursor`, `antigravity`, `local-llm`, `test` no se renombran. |

### 2.3 Precedencia y v1 (**L-PREC** / **L-V1** / laudo `5A`)

Algoritmo locked:

```text
schema ← cfg.schema_version
si ausente o vacío → V1 (legado)
si "1.0.0" → V1
si "2.0.0" → V2
si otro → Err(LLM_RUNTIME_SCHEMA_UNSUPPORTED)

si V1:
  provider ← cfg.active_provider | env SDDIA_LLM_ACTIVE_PROVIDER | Err(UNCONFIGURED)
  model ← providers[provider].models[thinking_profile]   # sin deep_audit, sin effort, sin matriz
  quota ← fail_closed
  return

si V2, primer nivel que declare provider no vacío gana:
  1. by_process_agent[process][cada agent_id en orden de agent_ids; primer hit]
  2. by_process[process]
  3. by_agent[cada agent_id; primer hit]
  4. by_profile[thinking_profile]   # solo si profile ∈ {execution,audit,reasoning}
  5. active_provider | env | Err(UNCONFIGURED)
```

| ID | Decisión |
|----|----------|
| **D-V1-LOCAL** | `instance.llm_runtime_local` vigente (sin `schema_version`) sigue resolviendo **solo** `active_provider`. La matriz, si alguien la pegara en un legado, se ignora. |
| **D-ENV** | `SDDIA_LLM_ACTIVE_PROVIDER` solo aplica cuando ni matriz ni `active_provider` del documento aportan valor. |
| **D-NOUNCONF** | Ausencia total de proveedor → fail-closed `LLM_RUNTIME_PROVIDER_UNCONFIGURED`. Queda prohibido el default silencioso `"cursor"` (**L-PURGE**). El laboratorio y CI que hoy dependen del default deben declarar `active_provider` o la env. |
| **D-DET** | `ThinkingProfile::Deterministic` sigue cortocircuitando **antes** de llamar al resolver (invariante AUT-122). |

### 2.4 Cuota (**L-QUOTA** / laudo `2A`)

| ID | Decisión |
|----|----------|
| **D-QDEF** | `on_quota_exceeded` ausente o `fail_closed` → no hay salto. Preserva `no_auto_failover_on_quota_timeout_or_unavailable_and_mock_injection`. Timeout y unavailable **nunca** saltan. |
| **D-QFB** | Solo si `on_quota_exceeded == "fallback"`: `fallback_provider` obligatorio, trim no vacío, distinto del provider origen; si falta o coincide → `LLM_RUNTIME_QUOTA_FALLBACK_INVALID` **en resolución** (antes de invocar). `fallback_model` opcional. |
| **D-QHOP** | Máximo **1** salto, y solo ante `PROVIDER_QUOTA_EXCEEDED` del origen. El destino se invoca una vez; si agota cuota o falla → fail-closed inmediato. Sin segundo salto. Sin conmutación silenciosa de `active_provider` en disco. |
| **D-QWHERE** | El salto vive en `invoke_agent_phase` (execute-process), no en el resolver puro. El resolver solo valida y expone `QuotaPolicy`. |

### 2.5 Cableado execute-process (**L-WIRE** / **L-EFFORT**)

| ID | Decisión |
|----|----------|
| **D-SIG** | `AgentRuntimeDiFactory::resolve(repo, inputs, thinking_profile, process_name, agent_ids)`. Las dos llamadas vivas (lab-relay L2264 y camino principal L2322) pasan `process_name` y `&agents`. |
| **D-CALL** | Tras cargar `local_cfg`, `resolve` llama a `sddia_aduana::resolve_llm_runtime`. Si `local_cfg` es `None`, se construye un objeto vacío `{}` (legado V1) y se aplica D-ENV / D-NOUNCONF. |
| **D-MODEL** | Orden de modelo: env `SDDIA_LLM_MODEL_{PROVIDER}_{SLOT}` (slot `DEEP_AUDIT` cuando aplique) → env legacy tier **solo** si slot ≠ `deep_audit` → `resolution.model` → `providers[provider].models[slot]`. `ENV_MODEL` (`SDDIA_AGENT_RUNTIME_MODEL`) permanece como último override global, igual que hoy. |
| **D-CTX** | `ResolvedRuntimeContext` gana `effort: Option<String>` y `quota: QuotaPolicy` (provider/model de fallback ya validados). |
| **D-PAY** | Payload `AGENT_PHASE` incluye `effort` (string o se omite si `None`). `execute_cli_subcommand` copia `effort` al JSON stdin junto a `resolved_model`. `antigravity-cli-executor` ya lee `request.effort`; **0** diff en ese skill salvo que un test de regresión lo exija. |
| **D-AGY** | Headless de antigravity sigue exigiendo `providers.antigravity.command`. Sin `command`: `interactive_relay`, **no** hereda `SDDIA_AGENT_RUNTIME_COMMAND`. Test aut362 intacto. `runtime_response` conserva `/result/usage` (o `data.usage`) y `(provider, model)`. `0` eventos extra en `events.redb`. |

### 2.6 Purga y saneado (**L-PURGE** / **L-SANITIZE** / **L-KEEP-PY**)

Sustituir fallbacks silenciosos `"cursor"` de capa genérica por proveedor resuelto o neutro:

| Superficie HEAD | Hoy | Destino |
|-----------------|-----|---------|
| `enrich_simulated_agent_entry` L878 | `json!("cursor")` | intentar `resolve`; si falla, `"unconfigured"` |
| factory L2120 | `unwrap_or_else(|| "cursor")` | D-NOUNCONF |
| lab-relay L2273 | `json!("cursor")` | `"unconfigured"` |
| reentry-guard L2283 | `json!("cursor")` | `"unconfigured"` |
| persist-conflict L2314 | `json!("cursor")` | `"unconfigured"` |
| `llm_interaction_audit.rs` L414 | `unwrap_or("cursor")` | `unwrap_or("unconfigured")` |

Literales de adaptador `CursorAgentRuntimeAdapter` / `provider_id: "cursor"` **no** son fallbacks silenciosos y permanecen.

| ID | Decisión |
|----|----------|
| **D-L93** | `bounded_agent_memory.rs` L93: el comentario deja de citar `kalma2-agent-runtime-cursor.py`; pasa a «espejo de la fase de ejecución Tekton del runtime de agentes». |
| **D-L22** | `kalma2-interact.md` L22: `CLI Cursor o heurística` → `CLI del runtime LLM activo o heurística`. Frontmatter `hash_signature` se recalcula en forja si el índice lo exige; Dedalo no inventa el hash. |
| **D-PY** | `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py` **sin diff**. |

### 2.7 `switch-llm-provider` (**L-SWITCH**)

| ID | Decisión |
|----|----------|
| **D-SWITCH** | Si el documento vigente (local o example de partida) tiene `schema_version == "2.0.0"`: **no** estampar `1.0.0`. Mutar solo `active_provider`, `unattended_policy` y, si vienen en inputs, `models`/`endpoint` del provider indicado. Conservar matriz, `on_quota_exceeded`, `fallback_*` y `providers.*.models.deep_audit`. |
| **D-SWITCH-V1** | Si schema ausente o `1.0.0`: comportamiento actual (estampa `1.0.0`). No promover solo a `2.0.0` en este PBI. |
| **D-SWITCH-NEW** | Si no hay local y el example ya es `2.0.0`, el esqueleto de partida hereda `2.0.0` (D-SWITCH aplica). |

### 2.8 P7 y crates (**L-P7** / AC-4)

| ID | Decisión |
|----|----------|
| **D-P7** | `0` cambios en `SddIA/sddia-core/`; `0 B` en `SddIA/sddia-io/`; techo `109,000` LOC de `execute-process`. El resolver y sus tests `--lib` viven en `sddia-aduana` (fuera del walkdir P7). En `execute-process` el delta es cableado + purga + tests `--lib` imprescindibles. Tekton mide `aut354_ac3_p7_line_budget` en Ola 0 y al cierre; Dedalo no inventa el recuento vivo (`sddia-qa` no está en PATH del MCP). |
| **D-CRATE** | `0` crates nuevos. `0` deps/handlers nuevos en `execute-process/Cargo.toml`. `serde_json` ya está en `sddia-aduana`. |

## 3. Contratos

### 3.1 Resolución V2 (ejemplo)

Query: `process=feature`, `agents=[dedalo]`, `profile=reasoning`, config 2.0.0 con `by_agent.dedalo.provider=antigravity` y `active_provider=cursor` → `provider_id=antigravity`, `matched_level=by_agent`.

Query: `process=system-deep-audit`, `agents=[argos]`, `profile=audit` → slot `deep_audit`; modelo `providers[provider].models.deep_audit`.

### 3.2 Fail-closed

| Caso | `error_code` |
|------|----------------|
| `schema_version: "3.0.0"` | `LLM_RUNTIME_SCHEMA_UNSUPPORTED` |
| sin provider en V1/V2 | `LLM_RUNTIME_PROVIDER_UNCONFIGURED` |
| `effort: "ultra"` | `LLM_RUNTIME_EFFORT_INVALID` |
| `fallback` sin destino o destino = origen | `LLM_RUNTIME_QUOTA_FALLBACK_INVALID` |
| `by_profile.deep_audit` | `LLM_RUNTIME_PROFILE_KEY_INVALID` |

### 3.3 Phase entry (neutros)

Cuando no hay proveedor resuelto en caminos simulados/guardas: `llm_provider: "unconfigured"` (nunca `"cursor"` por defecto).

## 4. Algoritmos (pseudocódigo locked)

### 4.1 `resolve_llm_runtime`

```text
parse schema (D-V1/D-V2)
si V1: resolver solo active_provider; slot = thinking_profile; effort = None; quota = fail_closed
si V2:
  validar by_profile keys
  elegir entry por precedencia D-PREC
  provider ← entry.provider | active_provider | env | Err
  slot ← deep_audit si D-SLOT; si no thinking_profile
  model ← entry.model | providers[provider].models[slot]
  effort ← parse entry.effort | providers[provider].effort | None
  quota ← parse on_quota_exceeded (default fail_closed); si fallback validar D-QFB
return resolution
```

### 4.2 `invoke_agent_phase` (tramo cuota)

```text
ctx ← factory.resolve(..., process_name, agents)
result ← ctx.port.invoke(req con effort)
si result.error_code == PROVIDER_QUOTA_EXCEEDED
   y ctx.quota == Fallback
   y aún no hubo salto:
     re-resolver comando/modelo del fallback_provider (un hop)
     result ← invoke destino
     si destino falla: fail-closed (sin segundo hop)
proyectar result (usage y provider/model intactos)
```

## 5. Touchpoints (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/sddia-aduana/src/engine/llm_runtime_resolver.rs` | **nuevo**. Resolver + tests `--lib` `aut378_*`. |
| `SddIA/engine/sddia-aduana/src/engine/mod.rs` | `pub mod llm_runtime_resolver;` |
| `SddIA/engine/sddia-aduana/src/lib.rs` | `pub use` D-MOD |
| `SddIA/engine/execute-process/src/engine/agent_runtime.rs` | D-SIG…D-PAY, D-QHOP, D-PURGE, D-SWITCH; tests `--lib` de cableado/regresión |
| `SddIA/engine/execute-process/src/engine/llm_interaction_audit.rs` | L414 neutro `unconfigured` |
| `SddIA/engine/execute-process/src/engine/bounded_agent_memory.rs` | L93 comentario |
| `SddIA/process/kalma2-interact.md` | L22 mención |
| `instance.llm_runtime_example` | schema `2.0.0` genérico (§2.2) |
| `docs/features/aut-378-…/` | `oracle-red.log` (Ola 0); `implementation.md` / `execution.md` en fases posteriores |

**Sin diff (conservar):** `SddIA/sddia-core/`; `SddIA/sddia-io/`; `execute-process/Cargo.toml`; `sddia-aduana/Cargo.toml`; `kalma2-agent-runtime-cursor.py`; `ThinkingProfile`; test aut362; test `no_auto_failover_*`; `antigravity-cli-executor` (contrato ya cubre `effort`); `instance.llm_runtime_local` (gitignored; no se versiona).

## 6. Criterios de aceptación ↔ oráculos mecánicos (KZ-PRM-01)

| AC | Oráculo mecánico | Expectativa verde |
|----|------------------|-------------------|
| **AC-1** | `sddia-qa run-cargo-test --json -- -p sddia-aduana --lib aut378_` (precedencia, v1, schema desconocido, deep_audit, effort, cuota). Cableado: `-p execute-process --lib aut378_`. | Verde; `< 1 ms`; sin red. |
| **AC-2** | `-p execute-process --lib aut362_antigravity_does_not_inherit_env_cmd_without_provider_command` intacto; `aut378_effort_propagates_to_cli_payload`; usage/`(provider, model)` en tests aut362 existentes. | Headless solo con `command`; effort en stdin; usage preservado. |
| **AC-3** | `aut378_no_silent_cursor_fallback` + lectura de las 6 superficies; `kalma2-agent-runtime-cursor.py` sin diff (`git-manager`). | 0 `unwrap_or("cursor")` / default factory `"cursor"` en D1; L93 y L22 saneados. |
| **AC-4** | example `schema_version == "2.0.0"`; `aut354_ac3_p7_line_budget`; diff P7 `sddia-core`/`sddia-io`; `Cargo.toml` execute-process sin deps nuevas; grep de slugs comerciales en `.rs` tocados = 0. | Barrera P7 verde. |

Regresión obligatoria: `no_auto_failover_on_quota_timeout_or_unavailable_and_mock_injection`, `aut362_*`, `switch_llm_provider_persists_local_config_and_rejects_unknown_provider` (este último se amplía con caso 2.0.0, sin perder el caso v1).

### 6.1 Vacunas `--lib` (deterministas; TempDir `file_name.len() <= 128`)

**`sddia-aduana`** (`llm_runtime_resolver.rs`):

| Vacuna | Oráculo |
|--------|---------|
| `aut378_precedence_process_agent_wins` | `by_process_agent` gana a `by_process` y al resto |
| `aut378_precedence_five_levels` | cada nivel gana cuando los superiores faltan |
| `aut378_v1_missing_schema_only_active_provider` | legado sin `schema_version` ignora matriz |
| `aut378_v1_explicit_schema` | `1.0.0` = mismo V1 |
| `aut378_unknown_schema_fail_closed` | `3.0.0` → `LLM_RUNTIME_SCHEMA_UNSUPPORTED` |
| `aut378_deep_audit_slot_on_system_deep_audit` | proceso `system-deep-audit` + profile `audit` → slot `deep_audit` |
| `aut378_deep_audit_slot_on_wave_zero_probe` | idem `wave-zero-probe` |
| `aut378_audit_standard_keeps_audit_slot` | `feature` + `argos` → slot `audit` |
| `aut378_by_profile_rejects_deep_audit_key` | clave `deep_audit` en `by_profile` → fail-closed |
| `aut378_effort_enum_and_invalid` | `high` ok; `ultra` fail-closed |
| `aut378_quota_default_fail_closed` | ausente → `fail_closed` |
| `aut378_quota_fallback_requires_distinct_provider` | falta / coincide → fail-closed |
| `aut378_thinking_profile_untouched` | parse de perfiles sigue sin `deep_audit` (el enum vive en execute-process; aquí se afirma que el resolver no exige esa variante) |

**`execute-process`**:

| Vacuna | Oráculo |
|--------|---------|
| `aut378_factory_uses_matrix_not_only_active_provider` | config 2.0.0 `by_agent` → provider distinto de `active_provider` |
| `aut378_legacy_local_without_schema_keeps_active_provider` | JSON como el local vigente |
| `aut378_effort_propagates_to_cli_payload` | mock CLI ve `effort` en stdin |
| `aut378_quota_fallback_one_hop` | origen quota + fallback explícito → un salto; segundo fallo cierra |
| `aut378_quota_timeout_does_not_fallback` | timeout no salta aunque `fallback` esté declarado |
| `aut378_no_silent_cursor_fallback` | sin provider → `unconfigured` / error; superficies D1 sin default `cursor` |
| `aut378_switch_preserves_schema_2_0_0` | local 2.0.0 + switch → sigue `2.0.0` y conserva matriz |
| `aut378_switch_v1_still_stamps_1_0_0` | legado → `1.0.0` |

## 7. Secuencia de compilación y sellado (Tekton, host autorizado)

1. Ola 0: capturar `oracle-red.log` **antes** de cambios productivos (resolver ausente; factory solo `active_provider`; fallbacks `cursor`; example `1.0.0`; `execute_cli_subcommand` sin `effort`).
2. `RUSTFLAGS="-Dwarnings"` clippy `-p sddia-aduana -p execute-process --all-targets -- -D warnings`.
3. Build debug+release `-p sddia-aduana -p execute-process` (y dependientes stale que liste `verify-compiled-capsules`). **Prohibido** `--workspace` como cierre por defecto.
4. Seal de las cápsulas del blast radius; `sddia-qa verify-compiled-capsules --json` → `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`.
5. `--lib` `aut378_` en ambos crates; regresión aut362 / no_auto_failover / switch.
6. `aut354_ac3_p7_line_budget`. Barrera P7.

Si `sddia-qa` no es invocable, Tekton lo declara en `execution.md` y **no** marca AC verdes.

## 8. Fuera de alcance

- `kalma2-agent-runtime-cursor.py`.
- `sddia-core/`, `sddia-io/`.
- Crates nuevos; deps/handlers nuevos en `execute-process/Cargo.toml`.
- Ampliar `ThinkingProfile` con `deep_audit`.
- Auto-failover silencioso; saltos por timeout/unavailable.
- Promover configs v1 a 2.0.0 de oficio.
- Semillas en `docs/todos/`.
- Reescribir `{persist}/_agent_handoff.md`.
- Hardcodear slugs comerciales en Rust.

## 9. Riesgos

| Riesgo | Mitigación |
|--------|------------|
| Tests CI sin `active_provider` ni env dejan de caer a cursor | D-NOUNCONF; vacunas; Tekton actualiza fixtures `--lib` que dependían del default |
| P7 se come el margen al meter tests en `agent_runtime.rs` | tests gordos en `sddia-aduana`; execute-process mínimo; medir Ola 0 |
| `switch-llm-provider` degrada 2.0.0 | D-SWITCH + vacuna |
| Fallback de cuota se vuelve auto-failover | D-QDEF/D-QHOP; regresión `no_auto_failover_*` |
| `deep_audit` tienta a ampliar el enum | D-SLOT; vacuna `by_profile_rejects_deep_audit_key` |
| Headless antigravity por env | D-AGY; aut362 intacto |
| Example con slugs comerciales | D-NOSLUG; example genérico |

## 10. Remisiones

| Ítem | Destino |
|------|---------|
| Clarificaciones / objetivos | `clarify.md`, `objectives.md`, `objectives.json` |
| Semilla refine | execution `0fe9ffce-555a-4a70-b761-20e7b7443518` / `item.refined.md` en workspace de instancia |
| Tracker | **AUT-378** (Linear) |
| Custodia DI | `docs/features/inyeccion-di-proveedores-llm/` (**AUT-122**) |
| Aislamiento antigravity | test aut362 (**AUT-362**) |
| Proceso | `SddIA/library/codexes/codex-software-engineering/process/feature.md` |
| Patrón | `SddIA/library/norms/features-documentation-pattern.md` |

## 11. Ley de ejecución

- Git solo `skill:git-manager`.
- Persistencia del piloto solo MCP `sddia-workspace-server` / cápsulas autorizadas.
- KM / `docs/todos/`: solo `agent:cumulo` o `Kaizen_Alert_Required`.
- Oráculo primero (`KZ-PRM-01`); baseline hermético Ola 0 (`KZ-PRM-03`) en `execution.md` por Tekton.
- Verdad objetiva: sin corrida autorizada → no inventar APTO.

## Veredicto Dedalo

`dedalo_verdict: ok` — blueprint mecanizable (talla M, dos crates); handoff a Tekton vía `plan.md`.
