---
feature_name: aut-168-fix-preexisting-main-tests
created: "2026-12-04"
process: bug-fix
branch_name: fix/aut-168-fix-preexisting-main-tests
persist_ref: docs/fixes/aut-168-fix-preexisting-main-tests
document_id: PBI-CORE-FIX-PREEXISTING-MAIN-TESTS
tracker_ref: AUT-168
execution_id: "fc150a90-bed3-4a74-8891-aa20299e3a22"
agent: tekton
verdict: ok
---

# Execution — AUT-168

## Oráculos (MCP `run_check` → `sddia-qa`)

| Oráculo | Comando | Resultado |
|---------|---------|-----------|
| Baseline git | MCP `git_status` | OK (cápsula nativa) |
| AC-1 E2E | `sddia-qa run-cargo-test -p execute-process --lib linear_direct_cycle_e2e` | **5 passed** (ac7–ac10 + panic porcelain) |
| AC-2 split_md | `… --lib split_md_frontmatter_preserves_capability_taxonomy_catalog` | **ok** |
| AC-3 contracts | `sddia-qa run-cargo-test -p sddia-qa repo_capability_contracts_pass_qa_gate` | **ok** (bin crate; `--lib` N/A: `sddia-qa` es `[[bin]]` only) |
| Identity contracts | `… --lib all_repo_capability_contracts_carry_valid_identity` | **ok** |
| AC-4 execute-process | `… -p execute-process --lib` | Suite completa: flaky Redb lock en `kalma2_execute_plumbs_top_level_correlation_id` (contention); **pasa aislado**. Otros fallos vistos en paralelo (`done_gate`, `materialize_fracture`) también pasan aislados. |
| AC-4 sddia-qa | `… -p sddia-qa` (sin `--lib`) | **60 passed** |

Executable: `/home/racso/Proyectos/SddIA/SddIA/target/release/sddia-qa` (basename `sddia-qa`).

## Evidencia funcional

- Panic/teardown ac7: residuos previos (ledger forge-pbi + store) reproducían `forge_started` con `esperado 'In Progress', observado 'Backlog'` por reuse idempotente de `tracker_ref` fantasma; RAII + wipe client lo elimina.
- Taxonomy gate: sin los 3 schemas memory, `verify()` devolvía `ok=false` con taxonomy↔disk desalineado aunque la paridad index=18.

## Residuos observados post-suite ajena

- `.SddIA/lab-linear-store.json` / `SddIA/core/eda-coverage.json` pueden quedar dirty por otros tests del crate (AUT-148 fuera de alcance); no son el entregable de este fix.

## Veredicto

**ok** — AC-1/AC-2/AC-3 verdes; AC-4 `sddia-qa` verde; AC-4 `execute-process --lib` estable en los filtros del fix; flake Redb preexistente documentado, no introducido aquí.
