---
feature_name: aut-378-ai-infra-matriz-multiproveedor-2-0-0
created: "2027-01-02"
updated: "2027-01-02"
process: feature
purpose: Estabilización Mayeuta — AUT-378 matriz declarativa multi-proveedor esquema 2.0.0, puente antigravity headless y purga de fallbacks silenciosos cursor
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/aut-378-ai-infra-matriz-multiproveedor-2-0-0
persist_ref: docs/features/aut-378-ai-infra-matriz-multiproveedor-2-0-0
pbi_ref: AUT-378
tracker_ref: AUT-378
execution_id: "fbc1a690-1f20-4d88-a0e9-3f7168cc7e74"
refinement_execution_id: "0fe9ffce-555a-4a70-b761-20e7b7443518"
norm_ref: features-documentation-pattern
value_class: INFRA
effort_est: M
priority: 2
parent_ref: AUT-121
mayeuta_verdict: ok
laudo: 1A-2A-3A-4A-5A
open_decisions: 0
depends_on: []
baseline_sha: 6ecdd4d5
---

# Clarificación — aut-378-ai-infra-matriz-multiproveedor-2-0-0

Transcript Mayeuta (2027-01-02). Fase **Estabilización de Requisitos** del proceso `feature`.
Semilla refinada: **AUT-378** `[FEATURE] AI Infra: matriz declarativa multi-proveedor (esquema 2.0.0), puente antigravity headless y purga de fallbacks "cursor"` (`refine-item` `0fe9ffce-555a-4a70-b761-20e7b7443518`, verdict `refined`, `open_questions: []`).
Provider Linear: sin copia bajo `docs/todos/`. Canal único pedido (`AUT-378`): `.SddIA/state/tracker-outbound/AUT-378.jsonl` (solo operaciones). Cuerpo canónico: `.SddIA/workspaces/refine-item/0fe9ffce-555a-4a70-b761-20e7b7443518/item.refined.md`.
Gate previo `04840592-3c62-41d7-ad33-8afc1dfce285` cerró `needs_clarification`; el laudo vinculante `1A / 2A / 3A / 4A / 5A` prevalece sobre formulaciones ambiguas del origen.
Anclaje: workspace-init recreó `feat/aut-378-ai-infra-matriz-multiproveedor-2-0-0` desde `main` (evidencia `phase_reports.json` del workspace `fbc1a690…`). Porcelain MCP: único `?? docs/features/aut-378-ai-infra-matriz-multiproveedor-2-0-0/`.
Esta parada: `clarify.md` + `objectives.md`; diseño Dedalo después (`stop_after: ["design"]`).

---

## D0 — Apertura formal

| Pregunta | Decisión |
|----------|----------|
| Proceso | `feature` |
| `feature_name` | `aut-378-ai-infra-matriz-multiproveedor-2-0-0` |
| Rama | `feat/aut-378-ai-infra-matriz-multiproveedor-2-0-0` |
| `persist_ref` | `docs/features/aut-378-ai-infra-matriz-multiproveedor-2-0-0` (`PersistKind::Feature`) |
| Tracker | **AUT-378** (Linear), `type: pbi`, `project_slug: core`, `parent_ref: AUT-121` |
| `execution_id` | `fbc1a690-1f20-4d88-a0e9-3f7168cc7e74` |
| Refine previo | `0fe9ffce-555a-4a70-b761-20e7b7443518` — DoR cerrado |
| Dependencias tracker | `depends_on: []` |
| Ancla locked | `baseline_sha` `6ecdd4d5` |
| Época de este expediente | Génesis **V2** (`objectives.md` + `objectives.json` ya presentes tras workspace-init) |
| Stop planning | esta parada: `clarify.md` + `objectives.md` |

**Peaje:** un `persist_ref`, un PR.

---

## D1 — Estado actual (Filtro A, no narrativa)

Las anclas de línea del PBI están locked sobre `6ecdd4d5`. D1 cita el árbol **actual** leído en esta fase. El contraste de líneas no reescribe tokens locked.

| Hecho | Evidencia |
|-------|-----------|
| `AgentRuntimeDiFactory::resolve` lee solo `active_provider` global de `.SddIA/llm-runtime.local.json` (o `SDDIA_LLM_ACTIVE_PROVIDER`) y, si falta, cae a `"cursor"` | `agent_runtime.rs` `resolve` L2108–L2120 |
| No hay lectura de `schema_version` en la resolución; `switch-llm-provider` estampa `schema_version: "1.0.0"` | `load_local_runtime_config` L374–L382; `switch_llm_provider` L446 |
| `.SddIA/llm-runtime.example.json` declara `schema_version` `1.0.0` y `active_provider: "cursor"` | lectura MCP del example |
| `.SddIA/llm-runtime.local.json` vigente **no** declara `schema_version`; solo `active_provider` global | lectura MCP del local |
| `ThinkingProfile` permanece cerrado `deterministic\|execution\|audit\|reasoning`; no existe variante `deep_audit` | `agent_runtime.rs` L58–L65 |
| Modelos se resuelven por `thinking_profile.as_str()` (`reasoning\|audit\|execution`); no hay slot `deep_audit` | `resolve` L2143–L2149 |
| `execute_cli_subcommand` propaga `resolved_model` al payload; **no** propaga `effort` | L1576–L1632 |
| `antigravity-cli-executor` ya acepta `model` y `effort` (`low\|medium\|high`) y emite `usage` | `SddIA/skills/antigravity-cli-executor/src/main.rs` |
| `AntigravityAgentRuntimeAdapter` entra en headless solo si `command` no vacío; si no, `interactive_relay` | L1923–L1980 |
| `resolve_provider_command`: `command` explícito gana; solo `cursor` hereda `SDDIA_AGENT_RUNTIME_COMMAND`; `antigravity` sin `command` no hereda env | L2056–L2075 |
| Test `aut362_antigravity_does_not_inherit_env_cmd_without_provider_command` sigue cubriendo el aislamiento | L4173–L4272 |
| Cuota: `PROVIDER_QUOTA_EXCEEDED` sin conmutar proveedor; test `no_auto_failover_on_quota_timeout_or_unavailable_and_mock_injection` | L3749+ |
| Fallbacks silenciosos `"cursor"` vigentes en capa genérica: `enrich_simulated_agent_entry` L878; factory default L2120; lab-relay L2273; reentry-guard L2283; persist-conflict L2314 | `agent_runtime.rs` |
| Fallback silencioso `"cursor"` en auditoría: `maybe_record_agent_phase_execution` `unwrap_or("cursor")` (ancla locked `llm_interaction_audit.rs:L409` ya no coincide) | `llm_interaction_audit.rs` |
| Mención acoplada: comentario `kalma2-agent-runtime-cursor.py` | `bounded_agent_memory.rs` L93 |
| Mención acoplada: `CLI Cursor` en intent de clasificación | `SddIA/process/kalma2-interact.md` L22 |
| `sddia-aduana` hoy es env/Cúmulo/KA-TOR/envelope/spawn; **no** enruta LLM; `execute-process` ya depende de `sddia-aduana` | `sddia-aduana/src/lib.rs`; `execute-process/Cargo.toml` |
| `wave-zero-probe` y `system-deep-audit` delegan la fase cognitiva a `agent:argos` (`thinking_profile` audit estándar) | frontmatter de ambos procesos |
| Superficie a preservar: `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py` | PBI + test que referencia el script |

---

## D2 — Fisuras / tentaciones (triadas)

| ID | Tentación | Clasificación | Resolución |
|----|-----------|---------------|------------|
| L-01 | Alojar el resolver en crate satélite nuevo | *Laudo 1A / P7 / 0 crates* | **L-HOME** — módulo dedicado en `SddIA/engine/sddia-aduana/`. |
| L-02 | Engordar `sddia-core` o `sddia-io` | *Barrera P7* | **L-P7**. |
| L-03 | Convertir `deep_audit` en variante nueva de `ThinkingProfile` | *Laudo 3A / taxonomía AUT-122* | **L-PROFILE** — enum cerrado; `deep_audit` es slot. |
| L-04 | Fallback silencioso al siguiente nivel o a `cursor` cuando hay cuota | *Laudo 2A / test no_auto_failover* | **L-QUOTA** — default `fail_closed`; `fallback` solo explícito. |
| L-05 | Arrancar `agy` por defecto si `active_provider=antigravity` sin `command` | *Laudo 4A / AUT-362* | **L-AGY** — headless solo con `providers.antigravity.command`. |
| L-06 | Tratar ausencia de `schema_version` como error o como 2.0.0 | *Laudo 5A* | **L-V1** — legado `1.0.0` que solo resuelve `active_provider`. |
| L-07 | Reescribir anclas de línea locked porque el HEAD derivó | *Evidencia locked* | **L-ANCHOR** — se purgan los fallbacks **semánticos** vigentes; las anclas locked se conservan como trazas. |
| L-08 | Mutar `kalma2-agent-runtime-cursor.py` | *Fuera de alcance explícito* | **L-KEEP-PY**. |
| L-09 | Hardcodear slugs comerciales de modelo en Rust | *PBI* | **L-NOSLUG**. |
| L-10 | Que `switch-llm-provider` degrade un local `2.0.0` a `1.0.0` al estampar schema | *Regresión de matriz* | **L-SWITCH** — no degradar un documento `2.0.0` vigente. |
| L-11 | Materializar semilla en `docs/todos/` | *Provider Linear / KM* | **L-TRACKER**. |
| L-12 | Relajar tests `--lib` con red o procesos externos | *PBI* | **L-TEST**. |

---

## D3 — Decisiones estabilizadas

| ID | Decisión |
|----|----------|
| **L-MISSION** | `execute-process` deja de resolver un único `active_provider` global y pasa a una matriz declarativa esquema `2.0.0` con precedencia `by_process_agent > by_process > by_agent > by_profile > active_provider`, slot `deep_audit`, `effort` (`low\|medium\|high`) y `on_quota_exceeded`, con retrocompatibilidad v1. En el mismo incremento: puente headless antigravity condicionado a `command`, y purga de fallbacks silenciosos `"cursor"` en capa genérica. |
| **L-HOME** | Resolver puro y determinista, sin I/O HTTP/SDK, en módulo dedicado de `SddIA/engine/sddia-aduana/`. `0` crates nuevos. `0` deps/handlers nuevos en `execute-process/Cargo.toml`. Dedalo nombra el módulo y el punto de `pub use`. |
| **L-PREC** | Precedencia estricta de 5 niveles. El primer nivel que declare proveedor gana. Ausencia de matriz (v1) = solo `active_provider`. |
| **L-V1** | Ausencia de `schema_version` = legado `1.0.0` (solo `active_provider` global; preserva `.SddIA/llm-runtime.local.json` vigente). `schema_version` explícito `1.0.0` = mismo comportamiento v1. Cualquier otro valor distinto de `1.0.0` o `2.0.0` falla fail-closed. |
| **L-V2** | Esquema `2.0.0` admite la matriz, `effort` opcional por entrada, slot `deep_audit` y `on_quota_exceeded`. `.SddIA/llm-runtime.example.json` se actualiza a `2.0.0` con identificadores genéricos (sin slugs comerciales). |
| **L-PROFILE** | `ThinkingProfile` permanece `deterministic\|execution\|audit\|reasoning`. `by_profile` admite estrictamente `execution\|audit\|reasoning`. `deep_audit` es clave de slot/rol/proceso (en `models` y/o `by_process` / `by_role`), seleccionada en `wave-zero-probe` y `system-deep-audit` frente a `audit` estándar. |
| **L-EFFORT** | `effort` es campo tipado opcional (`low\|medium\|high`). Si está resuelto, se propaga a adaptadores CLI. Valor fuera de enum = fail-closed. `execute_cli_subcommand` hoy solo propaga `model`; Dedalo cierra el cableado hacia el payload/`antigravity-cli-executor`. |
| **L-QUOTA** | Default `on_quota_exceeded: fail_closed` (preserva `no_auto_failover_on_quota_timeout_or_unavailable_and_mock_injection`). Si `fallback`: `fallback_provider` obligatorio, no vacío y distinto del origen (fail-closed si falta o coincide); `fallback_model` opcional; máximo **1** salto; fail-closed inmediato si el destino agota cuota o falla. Sin conmutación silenciosa. |
| **L-AGY** | Headless de `AntigravityAgentRuntimeAdapter` exige `providers.antigravity.command` explícito, compatible con `skill:antigravity-cli-executor`. Sin ese `command` permanece `interactive_relay` y **no** hereda `SDDIA_AGENT_RUNTIME_COMMAND`. Test `aut362_antigravity_does_not_inherit_env_cmd_without_provider_command` intacto. `runtime_response` conserva `/result/usage` (o `data.usage`) y el par `(provider, model)` efectivo. `0` eventos extra en `events.redb`. |
| **L-WIRE** | Conectar el resolver en `agent_runtime.rs` (anclas locked `L1397-1401`, `L1551-1575`, `L1898-1964`, `L2045-2126`, `L2440`; Dedalo re-ancla al HEAD). La factory deja de ser el único punto de verdad del proveedor. |
| **L-PURGE** | Sustituir fallbacks silenciosos `"cursor"` de capa genérica por el proveedor resuelto o un neutro explícito (`"unconfigured"` / `None`). Superficies vigentes: `agent_runtime.rs` L878, L2120, L2273, L2283, L2314 y `llm_interaction_audit.rs` `unwrap_or("cursor")`. Los literales de adaptador `CursorAgentRuntimeAdapter` / roles canónicos `cursor` **no** son fallbacks silenciosos. |
| **L-SANITIZE** | Sanear mención acoplada `bounded_agent_memory.rs` L93 (comentario al script `*-cursor.py`) y `kalma2-interact.md` L22 (`CLI Cursor`). El script `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py` permanece intacto (**L-KEEP-PY**). |
| **L-SWITCH** | `switch-llm-provider` no degrada un `.SddIA/llm-runtime.local.json` con `schema_version: "2.0.0"` a `1.0.0`. Dedalo fija si la acción solo muta `active_provider` o también entradas de matriz. |
| **L-NOSLUG** | `0` slugs comerciales de modelo hardcodeados en Rust. Identificadores de rol de proveedor ya existentes (`cursor`, `antigravity`, `local-llm`, `test`) no se renombran en este PBI. |
| **L-P7** | `0` cambios en `SddIA/sddia-core/`, `0 B` en `SddIA/sddia-io/`, techo `109,000` LOC. |
| **L-DA2** | `0` rutas absolutas de host y `0` secretos en artefactos y salidas. |
| **L-TEST** | Tests `--lib` deterministas, `< 1 ms`, sin red ni procesos externos, cubriendo AC-1..AC-4. `--lib` de `execute-process` filtrado. `RUSTFLAGS="-Dwarnings"`. |
| **L-CAPSULE** | `verify-compiled-capsules`: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. Sin número mágico. Barrera P7 verde. |
| **L-GIT** | Git solo vía `skill:git-manager`. Esta fase Mayeuta no muta git. No invocar la cápsula `git-manager` como tool del agente. |
| **L-TRACKER** | Canal AUT-378; sin fichero nuevo en `docs/todos/`. KM solo `agent:cumulo` / `Kaizen_Alert_Required`. |
| **L-STOP** | Esta invocación cierra estabilización; handoff a Dedalo. |

---

## D4 — Criterios de aceptación (contrato de Done)

| ID | Criterio |
|----|----------|
| **AC-1** | Resolver 5 niveles en módulo dedicado de `sddia-aduana`, esquema `2.0.0`, cubierto por `--lib`: v1 (sin `schema_version` = solo `active_provider`; schema distinto de `1.0.0`/`2.0.0` fail-closed); `ThinkingProfile` cerrado; `by_profile` solo `execution\|audit\|reasoning`; slot `deep_audit` en `wave-zero-probe` y `system-deep-audit`; `effort`; `on_quota_exceeded` default `fail_closed`; si `fallback`, destino obligatorio distinto, un salto, fail-closed si el destino falla. Default `fail_closed` preserva `no_auto_failover_on_quota_timeout_or_unavailable_and_mock_injection`. |
| **AC-2** | `AntigravityAgentRuntimeAdapter` entra en headless solo con `providers.antigravity.command`, propaga `model` y `effort` compatible con `antigravity-cli-executor`, y mantiene intacto `aut362_antigravity_does_not_inherit_env_cmd_without_provider_command`. Sin `command`: `interactive_relay`, sin herencia de `SDDIA_AGENT_RUNTIME_COMMAND`. `runtime_response` conserva usage y `(provider, model)` efectivo; `0` eventos extra en `events.redb`. |
| **AC-3** | Fallbacks silenciosos `"cursor"` de capa genérica (D1/L-PURGE) sustituidos por proveedor resuelto o neutro (`"unconfigured"` / `None`); menciones L93 y L22 saneadas; `kalma2-agent-runtime-cursor.py` intacto. |
| **AC-4** | `.SddIA/llm-runtime.example.json` en `2.0.0` con identificadores genéricos; `0` cambios en `sddia-core/`; `0 B` en `sddia-io/`; techo P7 `109,000`; `0` slugs comerciales en Rust; `0` crates nuevos; `0` deps/handlers nuevos en `execute-process/Cargo.toml`. |

---

## D5 — Preguntas abiertas

Ninguna bloqueante (`open_decisions: 0`). Las cinco preguntas del gate `04840592…` quedaron cerradas por el laudo `1A / 2A / 3A / 4A / 5A` y el refine `0fe9ffce…` (`verdict: refined`).

Dedalo fija: nombre del módulo en `sddia-aduana`; re-anclaje de líneas al HEAD; forma exacta del schema `2.0.0` (claves `by_*`, `models.deep_audit`, `effort`); cableado de `effort` en `execute_cli_subcommand`; comportamiento de `switch-llm-provider` sobre configs `2.0.0` (**L-SWITCH**); delta LOC P7.

Limitación de evidencia: `sddia-qa` no está en el PATH de `run_check` del MCP; no se ejecutaron `repo-baseline-status`, `verify-compiled-capsules` ni `--lib` en esta fase. HEAD SHA no lo devolvió `git_status` (solo porcelain). El contraste de líneas se hizo por lectura MCP de fuentes.

---

## D6 — Handoff a Dedalo

Entradas: `item.refined.md` (AUT-378, refine `0fe9ffce…`), este `clarify.md`, `objectives.md`, `objectives.json`, laudo `1A–5A`, `agent_runtime.rs`, `llm_interaction_audit.rs`, `bounded_agent_memory.rs`, `sddia-aduana/`, `.SddIA/llm-runtime.example.json`, `.SddIA/llm-runtime.local.json`, `kalma2-interact.md`, `antigravity-cli-executor/src/main.rs`, `wave-zero-probe.md`, `system-deep-audit.md`, `execute-process/Cargo.toml`, custodia AUT-122 (`docs/features/inyeccion-di-proveedores-llm`) y AUT-362 (test de aislamiento).

Restricciones no relajables: hogar `sddia-aduana`; `ThinkingProfile` cerrado; default `fail_closed`; headless antigravity solo con `command`; v1 sin `schema_version`; purga de fallbacks genéricos; script cursor intacto; P7; 0 crates/deps nuevas; 0 slugs comerciales; tests `--lib` sin red.

Continúa en `spec.md` / `plan.md`.

## Ley aplicada

- `features-documentation-pattern` (un `.md` por fase + frontmatter; `objectives` es slot pareado v2)
- `CONSTITUTION_CORE` — Triaje C/A/B; Verdad Objetiva
- Proceso `feature`; Git vía `skill:git-manager`
- Tracker Linear: sin materializar PBI en `docs/todos/`
- Aduana MCP `sddia-workspace-server` exclusiva para artefactos del piloto
