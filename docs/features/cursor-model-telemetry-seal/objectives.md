---
feature_name: cursor-model-telemetry-seal
created: "2026-12-29"
updated: "2026-12-29"
process: feature
branch_name: feat/cursor-model-telemetry-seal
persist_ref: docs/features/cursor-model-telemetry-seal
pbi_ref: AUT-346
execution_id: "7df7c609-4c64-475b-a2ee-b42f9aa6ff9a"
refinement_execution_id: "a3532db5-0c94-427e-80f7-b83c3b7ca468"
document_id: PBI-CORE-UBUF-4-CURSOR-MODEL-TELEMETRY-SEAL
refinement: refined
project_slug: core
norm_ref: features-documentation-pattern
status: requisitos-estabilizados
mayeuta_verdict: ok
laudo: aut-346-cursor-model-telemetry-seal
phase: Estabilización de Requisitos
agents: mayeuta
baseline_sha: 857d7cf2
depends_on: []
related:
  - AUT-169
  - AUT-353
---

# Objetivos — cursor-model-telemetry-seal

## Misión

Sellar y exponer **`provider`** y **`model` efectivos verificados** dentro de `llm_usage` en la telemetría de ejecuciones (`.SddIA/telemetry/executions/<fecha>/*.json`) y añadir en `sddia-qa telemetry-rollup --json` un desglose agregado **aditivo** por `(provider, model)`, respetando `L-RESOLVE-SURFACE` (no inyectar `--model` a ciegas en CLI), para auditar consumo real de cuota por proveedor y modelo sin raspar `docs/audits/*.md`.

**Por qué:** AUT-169 ya captura tokens (`source: provider_reported`) y el DTO v1.1.0 ya declara `model`/`provider`, pero el ledger vivo omite ambos (evidencia locked `7911efad-…`, AUT-353) y el rollup/card no agrupa por par. El título menciona `--model`; el laudo 3A centra el PBI en el sello, no en forzar el flag CLI.

## Punto objetivo

> **O-AUT-346:** Un ledger con usage del proveedor sella `provider`/`model` solo con evidencia verificada (Filtro A); `telemetry-rollup --json` desglosa cuota por par sin romper campos actuales ni ABI `sddia-io` 1.1.0; el CLI Cursor sigue sin `--model` inventado.

## Alcance

| Dentro | Fuera |
|--------|-------|
| Runtime `kalma2-agent-runtime-cursor.py`: emisión verificada de `usage`/`model`/`provider`; guarda `L-RESOLVE-SURFACE` | Inyectar `--model` a ciegas en `run_cli` |
| Sello Filtro A en ledger de ejecuciones (precedencia 1–4) | Usar `resolve_phase_model` / `requested_model` como sello |
| Desglose aditivo `(provider, model)` en rollup crate + proyección `sddia-qa` | Sustituir totales actuales o inventar un modelo único de ventana |
| Tests wrapper + `--lib` (4 casos de sello + rollup mixto) | F4 por `execution_id`; F5 `io_contracts`; reindex 429; AUT-323 |
| `0 B` `sddia-io`; 0 handlers nuevos; KA-TOR-01 | Diff ABI; deps nuevas; `sddia-core` / memoria / LanceDB |
| Tracker Linear AUT-346 | Materializar PBI en `docs/todos/` |

## Objetivos medibles

| ID | Objetivo | Criterio |
|----|----------|----------|
| **O1** | CLI sin `--model` inventado + emisión verificada | AC-1 |
| **O2** | Sello Filtro A en ledger | AC-2 |
| **O3** | Desglose aditivo en `telemetry-rollup --json` | AC-3 |
| **O4** | P7 Cero Engorde / ABI 1.1.0 | AC-4 |
| **O5** | Oráculos `--lib` + cápsulas | AC-5 |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1** | `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py` respeta `# CLI: no se inventa --model (L-RESOLVE-SURFACE)` (no inyecta `--model` a ciegas en CLI vía `run_cli`; solo lo propaga donde la superficie lo soporte explícitamente) y cubre con tests unitarios la propagación/emisión verificada de `provider` y `model`. |
| **AC-2** | Los registros `.SddIA/telemetry/executions/<fecha>/*.json` sellan `provider` y `model` dentro de `llm_usage` con precedencia Filtro A: (1) literales de `usage`; (2) `model` verificado por CLI + `provider` determinista del adaptador/backend invocado; (3) prohibido `requested_model` o inferencias no verificadas (incluido el id local de `resolve_phase_model` si el CLI no lo devolvió); (4) omitir `None` si falta evidencia verificada. Tests `--lib` cubren los 4 casos. |
| **AC-3** | `sddia-qa telemetry-rollup --json` expone desglose agregado **aditivo** por `(provider, model)` (conteos y totales de tokens), preserva `provider_reported_count`, `unavailable_count`, `coverage`, totales de tokens y `cost_usd_total` cuando existan, y no inventa un escalar único cuando se mezclan modelos. Agregación en `SddIA/engine/sddia-telemetry-rollup`; proyección en `SddIA/tools/sddia-qa/src/telemetry_rollup.rs`. Sin parseo de `docs/audits/*.md`. |
| **AC-4** | `0 B` de cambios en `SddIA/sddia-io` (ABI `1.1.0`; `LlmUsageDto.model` / `provider` ya declarados); `0` handlers nuevos en `SddIA/engine/execute-process/src/engine/handlers/`; `0` dependencias nuevas en `execute-process/Cargo.toml` ni pesadas en `sddia-qa/Cargo.toml`; `0` cambios en `sddia-core`, `sddia-core-memory` y `lancedb-memory-adapter`. |
| **AC-5** | Tests `--lib` en `execute-process` y `sddia-qa` (y `sddia-telemetry-rollup` si aplica) pasan bajo `RUSTFLAGS="-Dwarnings"`; `verify-compiled-capsules --json` cumple `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. Radio KA-TOR-01: `-p execute-process -p sddia-qa` en release y debug. Nombres de fichero de test `<= 128` bytes. |

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Tracker | **AUT-346** (Linear; canal `.SddIA/state/tracker-outbound/AUT-346.jsonl`) |
| Semilla | PBI refinada (`refine-item` `a3532db5-…`, verdict `refined`) |
| Trazas | **AUT-169** (schema/captura v1.1.0); evidencia **AUT-353** / ledger `7911efad-…` |
| Hueco vivo | Tokens presentes; `model`/`provider` omitidos; rollup sin desglose de pares; `data.resolved_model` es id local |
| Superficie viva | Wrapper Python; peaje `sddia-aduana` (`provider_usage_from_state`); ledger persist; `llm_coverage.rs`; `sddia-qa` rollup |
| Drift locked | `telemetry_execution_ledger.rs:86,114,155` ya no aloja `build_llm_usage_from_provider` |
| Baseline DoR | `857d7cf2` |
| Clarificaciones | `clarify.md` (laudos L-*; veredicto **ok**) |
| Continuidad | Dedalo: `spec.md` / `plan.md` |
| `execution_id` | `7df7c609-4c64-475b-a2ee-b42f9aa6ff9a` |

## No objetivos

- Inyectar `--model` en CLI contra `L-RESOLVE-SURFACE`.
- Sellar el id local de `resolve_phase_model` o un `provider` cosmético.
- Versionar o mutar `SddIA/sddia-io` / ABI 1.1.0.
- F4, F5, reindex 429, fallo `atoms.upsert`, carrera post-DCC, flake AUT-323.
- Inventar `cost_usd` o tokens; parsear `docs/audits/*.md`.
- Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos.

## Dependencias

- Ninguna (`depends_on: []`).
- Trazas: AUT-169 (captura/`LlmUsageDto` v1.1.0); AUT-353 (ledger locked sin sello).
- SSOT vivo: `kalma2-agent-runtime-cursor.py`, peaje aduana, ledger, `sddia-telemetry-rollup`, `sddia-qa telemetry-rollup`.
- Norma `features-documentation-pattern`.
- Clarificaciones canónicas: `clarify.md`.

## Ley aplicada

- Norma `features-documentation-pattern` (un `.md` por fase + frontmatter)
- Proceso `feature`; Git exclusivamente vía `skill:git-manager`
- Jerarquía: Acción → Agente → Skill → Tools
- Filtro A: cero `provider`/`model` inventados
- Tracker Linear: cierre documental sin fichero nuevo en `docs/todos/`
- Clarificaciones canónicas: `clarify.md`
