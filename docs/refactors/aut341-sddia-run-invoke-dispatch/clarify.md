---
feature_name: aut341-sddia-run-invoke-dispatch
created: "2026-12-25"
process: refactorization
purpose: Estabilizacion de alcance Motor Ola 1 (4/4) — enrutar sddia-run.sh hacia sddia-invoke y conservar compatibilidad retroactiva de execute-process
branch_name: refactor/aut341-sddia-run-invoke-dispatch
persist_ref: docs/refactors/aut341-sddia-run-invoke-dispatch
tracker_ref: AUT-341
pbi_ref: AUT-341
document_id: PBI-CORE-MOTOR-OLA1-SDDIA-RUN-ROUTING
refinement_execution_id: "1a8b033b-093a-4c00-8238-9e67a7d6c11c"
status: clarificado
mayeuta_verdict: ok
phase: mayeuta-stabilization
agents: mayeuta
norm_ref: features-documentation-pattern
related_refs: ["AUT-340", "AUT-339", "AUT-338", "KA-TOR-01"]
project_slug: core
open_decisions: 0
execution_id: "44646ba9-19b9-4536-af28-e11e74f70d3c"
---

# Clarificacion — aut341-sddia-run-invoke-dispatch

Transcript Mayeuta. Fase Estabilizacion de alcance de `refactorization`. Semilla: PBI refinado AUT-341 (`open_questions: []`) y evidencia de codigo.

## D0 — Evidencia viva

| Hecho | Evidencia |
|-------|-----------|
| Tracker Linear | AUT-341; depends_on AUT-340 satisfecho |
| PBI | PBI-CORE-MOTOR-OLA1-SDDIA-RUN-ROUTING; effort_est S |
| Lanzador | `sddia-run.sh` resuelve solo `execute-process` |
| Invoke | `SddIA/engine/sddia-invoke` operativo (`--skill|--tool|--action|--nft`) |
| Hueco | `--skill` / `--nft` en `./sddia-run.sh` → `argumento desconocido` |
| Fuera de alcance | `invoke_git_manager*`, `telegram_fallback::resolve_capsule_native`, `sddia-io`, `lancedb-memory-adapter` |

## Laudos

| Id | Decision |
|----|----------|
| L-DISPATCH | `sddia-run.sh` despacha a `sddia-invoke` si hay `--skill|--tool|--action|--nft` y no hay `--process|--forge|--emit-shell-env|--parse-frontmatter`. |
| L-RESOLVE | `_sddia_resolve_invoke` replica la politica release/debug y `SDDIA_ALLOW_STALE_RUNTIME` de `_sddia_resolve_orchestrator`. |
| L-ORCH-KEEP | `--process`, `--forge`, `--emit-shell-env`, `--parse-frontmatter` e stdin JSON de proceso siguen en `execute-process`. |
| L-RETRO | `execute-process --tool|--action` permanece; `--tool` delega en `sddia_aduana::invoke_capability`; `--action` conserva envelope y handlers nativos, con capsula via `invoke_capability`. |
| L-PX | Retirada de `invoke_git_manager*` diferida a 2026-12-V (Principio X). |
| L-P7 | 0 handlers nuevos, 0 casos nuevos en `match process_name`, 0 deps nuevas en `execute-process/Cargo.toml`. |
| L-IO | 0 diff en `SddIA/sddia-io`. |

## ACs

- AC-1: `./sddia-run.sh --tool|--skill|--action|--nft` ejecuta `sddia-invoke` con `SDDIA_ALLOW_STALE_RUNTIME=0`.
- AC-2: `./sddia-run.sh --process|--forge|--emit-shell-env|--parse-frontmatter` sigue en `execute-process`.
- AC-3: `execute-process --tool|--action` conserva compatibilidad retroactiva via `sddia-aduana`.
- AC-4: tests `--lib` de `sddia-invoke`, `execute-process` (paridad wrapper) y `sddia-qa` en verde; `git diff -- SddIA/sddia-io/` vacio.
- AC-5: KA-TOR-01 `success: true`, `binary_count == crate_count`, `missing_count: 0`, `stale_count: 0` tras recompilar y sellar `execute-process`, `sddia-invoke` y `sddia-qa`.
