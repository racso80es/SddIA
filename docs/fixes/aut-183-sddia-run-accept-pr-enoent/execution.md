---
feature_name: aut-183-sddia-run-accept-pr-enoent
created: "2026-12-06"
process: bug-fix
phase: execution
branch_name: fix/aut-183-sddia-run-accept-pr-enoent
persist_ref: docs/fixes/aut-183-sddia-run-accept-pr-enoent
document_id: PBI-CORE-SDDIA-RUN-ACCEPT-PR-ENOENT
tracker_ref: AUT-183
execution_id: "1f1aec78-2295-40e3-9ebe-26dd491cb71d"
agent: tekton
verdict: ok
---

# Execution — AUT-183

## Qué se hizo

Laudo Opción A (host + oráculos gobernados): H1–H4 según `plan.md`/`spec.md`.

Touchpoints:

- `sddia-run.sh` — discard pin + `cd` antes de exec
- `SddIA/scripts/common/sddia_shell_lib.sh` — preferencia release; `pin_dir` inexistente → `unset` pin
- `SddIA/engine/execute-process/src/{main.rs,core/paths.rs,core/repo.rs,core/parser.rs,core/resolver.rs,engine/workspace.rs}` — `map_err` con path/operación
- `SddIA/engine/execute-process/src/engine/sddia_run_wrapper_tests.rs` — vacuna Rust T1–T4 (Cerbero `--lib`)
- `SddIA/scripts/qa/test-sddia-run-orchestrator-resolve.sh` — vacuna shell complementaria
- `docs/fixes/aut-183-sddia-run-accept-pr-enoent/{implementation,execution,plan}.md`

## Oráculos (AUT-166)

### run_check (`SddIA/target/release/sddia-qa` run-cargo-test) — EJECUTADO

| Filtro | Resultado |
|--------|-----------|
| `-p execute-process --lib sddia_run_wrapper` | **ok** 5/5 (T1–T4 + script QA aislado) |
| `-p execute-process --lib paths` | **ok** 15/15 |

### KA-TOR-01 (`verify-compiled-capsules --json`) — EJECUTADO

| Campo | Valor |
|-------|--------|
| `success` | **true** |
| `crate_count` | 41 |
| `binary_count` | 41 |
| `missing_count` | 0 |
| `stale_count` | **0** |

Re-sello testigos: `execute-process --seal-capsules` (`write_genome: false`, `write_witness: true`) en `execute-process`, `sddia-qa`.

### DA-2

Diff del fix: wrapper + shell lib + `execute-process` + script QA + docs fix. **0** mutaciones de genoma / `docs/todos/**`.

## AC mapping

| AC | Evidencia | Estado |
|----|-----------|--------|
| AC-1 | H1 + T2/T4 (`sddia_run_wrapper`) | **ok** |
| AC-2 | `sddia_run_wrapper` 5/5 + script QA (vía test Rust) | **ok** |
| AC-3 | `paths` 15/15; KA-TOR `41==41` stale 0 | **ok** |

## Veredicto Tekton

**ok** — Laudo Opción A materializado; oráculos gobernados verdes; KA-TOR-01 limpio.