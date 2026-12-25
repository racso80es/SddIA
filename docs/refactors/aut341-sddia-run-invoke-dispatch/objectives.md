---
feature_name: aut341-sddia-run-invoke-dispatch
created: "2026-12-25"
process: refactorization
branch_name: refactor/aut341-sddia-run-invoke-dispatch
persist_ref: docs/refactors/aut341-sddia-run-invoke-dispatch
pbi_ref: AUT-341
tracker_ref: AUT-341
document_id: PBI-CORE-MOTOR-OLA1-SDDIA-RUN-ROUTING
execution_id: "44646ba9-19b9-4536-af28-e11e74f70d3c"
refinement_execution_id: "1a8b033b-093a-4c00-8238-9e67a7d6c11c"
project_slug: core
---

# Objetivos — aut341-sddia-run-invoke-dispatch

## Mision

Enrutar el lanzador canonico `sddia-run.sh` hacia `sddia-invoke` para invocaciones directas de capacidades (`--skill`, `--tool`, `--action`, `--nft`). La resolucion del binario vive en `SddIA/scripts/common/sddia_shell_lib.sh`. Se preserva `execute-process` para orquestacion de procesos y forja, y se mantiene la compatibilidad retroactiva de `execute-process --tool|--action` mediante `sddia-aduana`.

## Alcance

- Actualizar `SddIA/scripts/common/sddia_shell_lib.sh` y `sddia-run.sh` para resolver `sddia-invoke` (misma politica release/debug y `SDDIA_ALLOW_STALE_RUNTIME` que `_sddia_resolve_orchestrator`) y despachar `--skill|--tool|--action|--nft`.
- Mantener `--process`, `--forge`, `--emit-shell-env`, `--parse-frontmatter` e stdin JSON de proceso en `execute-process`.
- Conservar `execute-process --tool|--action` delegando a `sddia-aduana`.
- Ampliar tests `--lib` de paridad del wrapper.
- `invoke_git_manager*` y `telegram_fallback::resolve_capsule_native` fuera de alcance (Principio X, ciclo 2026-12-V).
- 0 cambios en `SddIA/sddia-io` y `lancedb-memory-adapter`.

## Criterios de aceptacion

| AC | Criterio |
|----|----------|
| AC-1 | `./sddia-run.sh --tool|--skill|--action|--nft` resuelve y ejecuta `sddia-invoke` con `SDDIA_ALLOW_STALE_RUNTIME=0`. |
| AC-2 | `./sddia-run.sh --process|--forge|--emit-shell-env|--parse-frontmatter` continua en `execute-process`. |
| AC-3 | `execute-process --tool|--action` mantiene compatibilidad retroactiva delegando en `sddia-aduana`. |
| AC-4 | `cargo test -p sddia-invoke --lib`, `-p execute-process --lib` (paridad wrapper) y `-p sddia-qa --lib` en verde; diff `SddIA/sddia-io/` vacio. |
| AC-5 | KA-TOR-01 `success: true`, `binary_count == crate_count`, `missing_count: 0`, `stale_count: 0` tras sellar `execute-process`, `sddia-invoke` y `sddia-qa`. |

## Ley aplicada

- Git exclusivamente via `skill:git-manager`.
- Jerarquia: Accion → Agente → Skill → Tools.
- P7 Cero Engorde: 0 handlers nuevos en `execute-process`.
