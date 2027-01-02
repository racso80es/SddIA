---
feature_name: aut-378-ai-infra-matriz-multiproveedor-2-0-0
created: "2027-01-02"
updated: "2027-01-02"
process: feature
purpose: Objetivos estabilizados AUT-378 — matriz declarativa multi-proveedor 2.0.0, puente antigravity headless y purga de fallbacks cursor
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/aut-378-ai-infra-matriz-multiproveedor-2-0-0
persist_ref: docs/features/aut-378-ai-infra-matriz-multiproveedor-2-0-0
pbi_ref: AUT-378
tracker_ref: AUT-378
refinement_execution_id: "0fe9ffce-555a-4a70-b761-20e7b7443518"
norm_ref: features-documentation-pattern
value_class: INFRA
effort_est: M
priority: 2
parent_ref: AUT-121
mayeuta_verdict: ok
laudo: 1A-2A-3A-4A-5A
depends_on: []
baseline_sha: 6ecdd4d5
execution_id: "fbc1a690-1f20-4d88-a0e9-3f7168cc7e74"
---

# Objetivos — aut-378-ai-infra-matriz-multiproveedor-2-0-0

## Misión

Dotar a `execute-process` de enrutamiento declarativo multi-proveedor: sustituir el `active_provider` global (esquema `1.0.0` o legado sin `schema_version`) por una matriz `2.0.0` con precedencia `by_process_agent > by_process > by_agent > by_profile > active_provider`, slot `deep_audit`, `effort` y `on_quota_exceeded`, manteniendo v1. En el mismo incremento: puente headless antigravity solo con `providers.antigravity.command`, y purga de fallbacks silenciosos `"cursor"` en capa genérica.

## Objetivos

| ID | Objetivo | Métrica |
|----|----------|---------|
| O-1 | Resolver puro de 5 niveles en módulo dedicado de `sddia-aduana`, esquema `2.0.0`, retrocompatible con v1 | Tests `--lib` de precedencia, legado sin `schema_version`, schema desconocido fail-closed, `deep_audit`, `effort` y cuota |
| O-2 | Default de cuota `fail_closed`; `fallback` solo explícito, un salto, destino distinto | `no_auto_failover_on_quota_timeout_or_unavailable_and_mock_injection` sigue verde; casos `fallback` cubiertos |
| O-3 | Headless antigravity solo con `command`; propaga `model` y `effort`; no hereda `SDDIA_AGENT_RUNTIME_COMMAND` | `aut362_antigravity_does_not_inherit_env_cmd_without_provider_command` intacto; usage y `(provider, model)` preservados |
| O-4 | Purga de fallbacks silenciosos `"cursor"` en capa genérica y saneado de menciones acopladas | 0 `unwrap_or("cursor")` / default factory `"cursor"` en las superficies D1; script `kalma2-agent-runtime-cursor.py` intacto |
| O-5 | Example `2.0.0` genérico y Barrera P7 | example actualizado; `0` cambios `sddia-core/`; `0 B` `sddia-io/`; `0` crates/deps nuevas; techo `109,000` |

## Alcance

Dentro:

- Módulo resolver en `SddIA/engine/sddia-aduana/` (laudo `1A`).
- Conexión en `SddIA/engine/execute-process/src/engine/agent_runtime.rs` y propagación de `effort`.
- `llm_interaction_audit.rs`, `bounded_agent_memory.rs` L93, `SddIA/process/kalma2-interact.md` L22.
- `.SddIA/llm-runtime.example.json` a `2.0.0`.
- Lectura de `.SddIA/llm-runtime.local.json` (legado sin `schema_version` sigue resolviendo solo `active_provider`).

Fuera:

- `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py`.
- `SddIA/sddia-core/`, `SddIA/sddia-io/`.
- Crates nuevos; deps/handlers nuevos en `execute-process/Cargo.toml`.
- Ampliar `ThinkingProfile` con `deep_audit`.
- Auto-failover silencioso.
- Semillas en `docs/todos/`.

## Criterios (v2)

| id | nombre | estado |
|----|--------|--------|
| AC-1 | Resolver 5 niveles en sddia-aduana, schema 2.0.0, v1, deep_audit, effort y cuota fail_closed/fallback | closed |
| AC-2 | Antigravity headless solo con command; model+effort; test aut362 intacto; usage preservado | closed |
| AC-3 | Purga fallbacks silenciosos cursor en capa generica; L93 y L22 saneados; script cursor intacto | closed |
| AC-4 | example.json 2.0.0 generico; P7 intacta; 0 crates/deps nuevas; 0 slugs comerciales en Rust | closed |

## Criterios de aceptación

AC-1 a AC-4 en `clarify.md` (D4).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
- `features-documentation-pattern`; tracker Linear sin copia en `docs/todos/`.
- Laudo vinculante `1A / 2A / 3A / 4A / 5A`.
