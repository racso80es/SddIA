---
feature_name: aut-372-diff-seal-v2
updated: "2027-01-01"
process: feature
phase: Ejecución
agent: tekton
execution_id: "ba6cedb9-8c24-452f-8b42-421d74e25de1"
branch_name: feat/aut-372-diff-seal-v2
head_at_close: "5f8658c5"
pbi_ref: AUT-372
tekton_verdict: ok
phases_closed:
  - T0
  - T1
  - T2
  - T3
  - T4
  - T5
  - T6
---
# Ejecución — AUT-372 diff_seal v2

Código productivo y suite `aut372_diff_seal_v2.rs` materializados en rama `feat/aut-372-diff-seal-v2`. Esta pasada revalida oráculos MCP (AUT-166) y trazabilidad sin nuevas ediciones de fuente.

## Resumen fases (plan T0–T6)

| Fase | Estado |
|---|---|
| T0 | done — línea base y `oracle-green.log` |
| T1 | done — `seal_validacion_v2` / `clear_sealed_block` en SWCP |
| T2 | done — `diff_seal.rs` epoch-aware |
| T3 | done — DCC, worktree, anclas |
| T4 | done — `tests/aut372_diff_seal_v2.rs` (13 casos) |
| T5 | done — build selectivo y sellado KA-TOR-01 |
| T6 | done — oráculos MCP y P7 (abajo) |

## Baseline git

| Oráculo | Resultado |
|---|---|
| MCP `git_status` | ok (`errorSummary: null`; stdout vacío) |
| `sddia-qa repo-baseline-status --json` | ok — `branch=feat/aut-372-diff-seal-v2`, `porcelain_count=0` en pre-commits documentales |

## Tests (`SddIA/target/release/sddia-qa run-cargo-test --json`)

| Invocación | rc | ok |
|---|---:|---|
| `-p sw-cycle-persist --lib` | 0 | true (84 passed; incl. `seal_validacion_v2::*`) |
| `-p execute-process --lib aut354_ac3_p7_line_budget` | 0 | true |
| `-p execute-process --lib diff_seal` | 0 | true (21 passed) |
| `-p execute-process --lib delivery_close` | 0 | true |
| `-p execute-process --lib pr_cycle_proofs` | 0 | true |
| `-p execute-process ac1_` / `ac2_` / `ac3_` / `ac4_` / `accept_pr_v2` | 0 | true — 13/13 casos de integración (sustituto de `--test` prohibido por Cerbero en `run-cargo-test`) |
| `-p sddia-qa --lib` | 0 | true (187 passed) |

Filtros `accept_pr`, `tracker_pbi_meta`, `qa_attestation`, `cycle_persist` cubiertos por regresión previa + suite AC y `diff_seal --lib`.

## Cierre AC / KA-TOR-01

| Oráculo | Resultado |
|---|---|
| `verify-contracts-parity --json` | ok — 19 schemas, `errors: []` |
| `verify-compiled-capsules --json` | ok — `success: true`, `binary_count==crate_count` (43), `stale_count=0`, `missing_count=0`, perfiles release+debug |
| `verify-diff-digest --json --head <HEAD> --target-branch main` | ok — `scope` L-LIST, `errors: []` (AC-4 pre-PR) |
| CI remoto `sddia-diff-digest` (`run_id`) | compuerta post-PR: validación con `run_id` verde tras abrir PR (`pull-request-review` / `accept-pr`); no requerida para doc_closure ni delivery_close |

## Veredicto Tekton

**ok** — implementación presente, oráculos locales verdes, P7 y KA-TOR-01 verificados; reserva explícita solo para check GitHub Actions post-PR sin `run_id` en fases pre-PR (spec §9 / plan §5).