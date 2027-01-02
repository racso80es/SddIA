---
feature_name: aut-378-ai-infra-matriz-multiproveedor-2-0-0
created: "2027-01-02"
updated: "2027-01-02"
process: feature
purpose: Bitácora de implementación — matriz LLM 2.0.0 (AUT-378)
branch_name: feat/aut-378-ai-infra-matriz-multiproveedor-2-0-0
persist_ref: docs/features/aut-378-ai-infra-matriz-multiproveedor-2-0-0
pbi_ref: AUT-378
tracker_ref: AUT-378
execution_id: "fbc1a690-1f20-4d88-a0e9-3f7168cc7e74"
agent: tekton
phase: ejecucion
status: implemented
norm_ref: features-documentation-pattern
spec_ref: docs/features/aut-378-ai-infra-matriz-multiproveedor-2-0-0/spec.md
plan_ref: docs/features/aut-378-ai-infra-matriz-multiproveedor-2-0-0/plan.md
tekton_verdict: ok
---

# Implementación — aut-378-ai-infra-matriz-multiproveedor-2-0-0

## Resumen

Resolver puro `llm_runtime_resolver` en `sddia-aduana` y cableado en `execute-process`: matriz declarativa `schema_version` `2.0.0`, precedencia de cinco niveles, slot `deep_audit`, `effort` en payload CLI, fallback de cuota de un salto, `switch-llm-provider` conservando `2.0.0`, y purga de defaults silenciosos `"cursor"` en capa genérica.

## Fases plan (T0–T4)

| Fase | Entregable | Estado |
|------|------------|--------|
| T0 | `oracle-red.log` baseline | `RETROSPECTIVE_BASELINE_SNAPSHOT_33425099` (`oracle-red.log`; evidencia `git show`/`cat-file`) |
| T1 | `llm_runtime_resolver.rs` + 13 tests `aut378_*` | Hecho |
| T2 | Factory, effort, cuota, L-SWITCH + 8 tests `--lib` | Hecho |
| T3 | Purga `unconfigured`, L93, L22, example `2.0.0` | Hecho |
| T4 | Oráculos `sddia-qa`, KA-TOR, bitácora | Hecho; clippy host `CLIPPY_RC=101` (bloqueo dependencia `sddia-io`; véase `execution.md`) |

## Archivos tocados (piloto)

| Ruta | Cambio |
|------|--------|
| `SddIA/engine/sddia-aduana/src/engine/llm_runtime_resolver.rs` | Nuevo resolver + 13 tests `--lib` |
| `SddIA/engine/sddia-aduana/src/engine/mod.rs` | `pub mod llm_runtime_resolver` |
| `SddIA/engine/sddia-aduana/src/lib.rs` | `pub use` API D-MOD |
| `SddIA/engine/execute-process/src/engine/agent_runtime.rs` | Factory, invoke, switch, purga, vacunas `aut378_*` |
| `SddIA/engine/execute-process/src/engine/llm_interaction_audit.rs` | `unconfigured` L414 |
| `SddIA/engine/execute-process/src/engine/bounded_agent_memory.rs` | Comentario L93 |
| `SddIA/process/kalma2-interact.md` | L22 — CLI del runtime LLM activo |
| `.SddIA/llm-runtime.example.json` | Esquema `2.0.0` genérico (§2.2 spec) |

## Sin diff (spec §5)

`SddIA/sddia-core/`, `SddIA/sddia-io/`, `execute-process/Cargo.toml`, `sddia-aduana/Cargo.toml`, `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py`, `ThinkingProfile`.

## Mapeo AC → evidencia (sesión Tekton `fbc1a690`)

| AC | Evidencia |
|----|-----------|
| AC-1 | `sddia-aduana --lib aut378_` 13/13 ok; `execute-process --lib aut378_` 8/8 ok (`run_check` MCP) |
| AC-2 | `aut362_antigravity_*`, `aut378_effort_propagates_to_cli_payload` ok |
| AC-3 | Purga en fuentes; `kalma2-interact.md`; audit neutro; script `.py` sin diff en rama |
| AC-4 | `llm-runtime.example.json` `2.0.0`; `aut354_ac3_p7_line_budget` ok; `verify-compiled-capsules` 43/43 `stale_count: 0` |

## Notas

- Vacunas `aut378_*` de `execute-process` viven en `agent_runtime.rs` `#[cfg(test)]` `--lib` (consolidación previa documentada en `oracle-green.log`).
- Sellado KA-TOR y build release: evidencia histórica `oracle-green.log`; revalidación `verify-compiled-capsules` en esta sesión.
