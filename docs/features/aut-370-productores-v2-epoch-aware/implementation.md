---
feature_name: aut-370-productores-v2-epoch-aware
process: feature
pbi_ref: AUT-370
updated: "2026-12-31"
execution_id: "6624254c-e539-42f2-82bf-7c50d699ca8c"
phase: Ejecución
agent: tekton
---
# Implementation — AUT-370

## Entrada PBI

- **AUT-370** (PBI-4b): productores epoch-aware con opt-in v1 por defecto. Ver `objectives.md`, `spec.md`, `plan.md`.

## cycle_schema (DD-OPTIN)

- `workspace_init` + `sw_cycle_persist::ops::resolve_genesis_schema_from`: input `v1|v2` → env `SDDIA_CYCLE_PERSIST_V2` → default `V1`.

## Dominio (`sw-cycle-persist/src/ops/`)

- `criteria.rs` — `extract_criteria`, `render_objectives_v2_narrative` (std, sin `regex`).
- `epoch_io.rs` — censo/génesis, `write_pair`, proyección PPR/lifecycle/archive v2.
- Reexports en `mod.rs`.

## Cableado (`execute-process/src/engine/`)

- `workspace_init` — `materialize_objectives_epoch_aware` / phase keys v2.
- `ppr_review_verdict` — Imprenta v1; delega v2 en `ppr_v2_apply_after_verdict`.
- `lifecycle_phase_action` / `phase_capsules` — ramas v2 vía `lifecycle_v2_*` / `feature_pbi_archive_*`.
- Tests: `tests/aut370_epoch_producers.rs` (fuera de P7 `walkdir_rs`).

## Remediación Ruta 2 (2026-12-31)

1. **`epoch_io.rs`:** eliminado `census_is_v2`; `census` explícito en PPR/lifecycle; `MixedSchemaVersion` → `Err` en PPR (`FRICTION_REVIEW_VERDICT_CONTRACT`) y fail-closed en lifecycle (`forge_ready=false`, `oracles_incomplete=true`, `validacion_blocks=true`); helper `workspace_wire_objectives_relative`.
2. **`phase_capsules.rs`:** `done_gate` / `check_linear_closure` antes de rama v1/v2 archivo.
3. **`workspace_init.rs`:** `fs_root` = binding `project_root` o `repo`; sin bloqueo V2 por `persist_abs_opt`; fallback v1 legacy en `DD-PARSE`.
4. **`criteria.rs`:** `parse_ac_at_line_start` + `trim_start_matches` para `**AC-n**`.
5. **Tests:** `aut370_epoch_producers.rs` (16) + `mixed_census` / `criteria_bold` en `--lib` SWCP.

## Fix Tekton (cierre previo)

- `epoch_io::ppr_v2_apply_after_verdict`: `Ok(None)` solo en `V1|New`, no ante `Err(census)`.

## Barrera P7

| Fichero (`walkdir_rs`) | main @ 65472d38 | HEAD actual | Δ |
|------------------------|----------------:|------------:|--:|
| `Cargo.toml` | 41 | 41 | 0 |
| `cycle_persist/mod.rs` | 34 | 34 | 0 |
| `workspace_init.rs` | 2727 | 2729 | +2 |
| `ppr_review_verdict.rs` | 235 | 241 | +6 |
| `lifecycle_phase_action.rs` | 829 | 837 | +8 |
| `phase_capsules.rs` | 4227 | 4231 | +4 |
| **Total ámbito** | **108965** | **108982** | **+17** |

- `0f8f1a26` → Ruta 2: **108985 → 108982** (Δ **−3** en `execute-process/src/`).
- `aut354_ac3_p7_line_budget`: **APTO** (`108982` ≤ `109000`, `rc=0`).
- Incidentes transitorios: job **43434** (`109143`, exit `101`); job **43435** (`109027`, exit enmascarado por `rg` — prohibido repetir).
- `sddia-io/imprenta.rs` **5912 B**; `sddia-core/`, `handlers/`, `execute-process/Cargo.toml`: **0** diff vs `main`.

## Verificación

- Evidencia empírica en `oracle-green.log` (`rc` real por oráculo, sin pipes sobre `cargo test`).
- Bundle `cargo test -p sw-cycle-persist -p execute-process -p sddia-qa --lib` devolvió `rc=101` por fallos masivos de tests `workspace_init` con worktree no limpio (133); oráculos AUT-370 (`p7`, `aut370_epoch_producers`, `sw-cycle-persist --lib`) en verde.
