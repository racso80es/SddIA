---
feature_name: aut-277
created: "2026-12-16"
process: bug-fix
phase: Ejecución
branch_name: fix/aut-277
persist_ref: docs/fixes/aut-277
tracker_ref: AUT-277
execution_id: "66413468-237b-48ba-8399-65018a7e1e15"
agent: tekton
verdict: ok
status: forge-complete
phases_closed:
  - id: l1-worktree-origin-main
    status: done
  - id: l2-lib-oracle
    status: done
---

# Execution — AUT-277

`plan.md` no emitido: el spec declara fix de harness sin blueprint. `phases_closed` cubre L1 y el oráculo de librería.

## L1

| Ítem | Resultado |
|------|-----------|
| Touchpoint | `t_aut244_consecutive_evolution_write_single_commit` |
| Cambio | `worktree add` anclado a `origin/main` |

## L2

| Comando | Resultado |
|---------|-----------|
| `cargo build --release -p execute-process -p sddia-qa` | exit 0 (`RUSTFLAGS=-D warnings`, `CARGO_TARGET_DIR=SddIA/target`) |
| `--seal-capsules` `execute-process`, `sddia-qa` | `count_err: 0`, `count_ok: 2`, `write_genome: false` |
| `cargo test --release -p execute-process --lib` (1.er pase) | exit 101; 1261 passed; 1 failed (`ac7_panic_leaves_porcelain_clean_of_lab_residues`, carrera sobre `.SddIA/lab-linear-store.json`); `t_aut244_consecutive_evolution_write_single_commit` ok |
| `cargo test --release -p execute-process --lib` (2.º pase, sin filtro) | exit 0; 1262 passed; 0 failed; 1 ignored |
| `verify-compiled-capsules --json` | `binary_count == crate_count == 41`, `stale_count: 0`, `missing_count: 0`, `success: true` |

## Criterios

| ID | Estado |
|----|--------|
| AC-1 | done — el worktree del test usa `origin/main` |
| AC-2 | done — el test AUT-244 queda verde dentro de la suite `--lib` sin filtro |
| AC-3 | done — suite `--lib` sin filtro en verde sobre `fix/aut-277` (tip = `origin/main`); el mismo test, filtrado por nombre, en verde sobre `fix/aut-277-ac3-probe` con una ficha `SddIA/evolution/<uuid>.md` ya commiteada (`1 passed`) |

## Ola 0

No hay `oracle-red.log`: en este tip el rango `origin/main...HEAD` no contiene fichas evolution, así que el fallo locked no se reproduce antes del parche.
