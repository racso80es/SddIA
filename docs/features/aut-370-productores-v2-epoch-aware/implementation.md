---

feature_name: aut-370-productores-v2-epoch-aware
process: feature
pbi_ref: AUT-370
updated: "2026-12-31"
phase: Ejecución
agent: tekton
execution_id: "93d5ba13-b292-4d46-ac28-431c30669f86"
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

## Remediación Ruta 3 (2026-12-31)

1. **`workspace_init.rs`:** `PersistRef::parse_existing` sin catch-all; errores de dominio (`MixedSchemaVersion`, `CRITERIA_EXTRACTION_EMPTY`, `V2_PRODUCER_EXECUTION_ID_MISSING`) propagados; V2 + parse err → `V2_GENESIS_REQUIRES_PERSIST_REF`; V1 legacy en `DD-PARSE`.
2. **`epoch_io.rs` + `phase_capsules.rs`:** `ArchivePreDoneGate` / `archive_pre_done_gate` — censo fail-closed → `validacion`/`global: APTO` → `done_gate` → `pbi_archived`; literal `V2_PRODUCER_EXECUTION_ID_MISSING`; `sanitize_git_changes` rechaza `X:/`/`X:\`; alias V1 singular sin duplicado; `v1_created` + preservación `\n\n` tras frontmatter.
3. **`criteria.rs`:** `trim_start_matches` `*`/`_`, separador `.`, `clean_table_name` primera celda antes de `|`.
4. **Tests:** `aut370_epoch_producers` **22** casos (+ `reentry_v1_with_optin_stays_v1`, alias V1, lifecycle delivery gate, PPR windows/missing execution, workspace mixed); SWCP `--lib` **73** passed.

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
| **Total ámbito** | **108965** | **108967** | **+2** |

- Base post-Ruta-2 @ `9e5de4b1`: **108982** → Ruta 3 HEAD: **108967** (Δ neto **−15** LOC en ámbito `walkdir_rs`).
- `aut354_ac3_p7_line_budget`: **APTO** (`108967` ≤ `109000`, `rc=0`).
- Incidentes transitorios: job **43434** (`109143`, exit `101`); job **43435** (`109027`, exit enmascarado por `rg` — prohibido repetir).
- `sddia-io/imprenta.rs` **5912 B**; `sddia-core/`, `handlers/`, `execute-process/Cargo.toml`: **0** diff vs `main`.

## Verificación

- Evidencia empírica en `oracle-green.log` (`rc` real por oráculo, sin pipes sobre `cargo test`).
- `execute-process --lib`: **1433/1433** (`rc=0`, fuera de sandbox; fallos previos en sandbox por `Operación no permitida` en `.git` efímero, no regresión de `workspace_init`).
- `workspace_init --lib`: **41/41** en muestreo unitario; no hubo **133** fallos reales de módulo `workspace_init` en Ruta 2.
