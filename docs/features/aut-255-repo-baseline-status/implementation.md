---
feature_name: aut-255-repo-baseline-status
created: "2026-12-15"
process: feature
purpose: Materialización Tekton — repo-baseline-status --json en sddia-qa (AUT-255)
branch_name: feat/aut-255-repo-baseline-status
persist_ref: docs/features/aut-255-repo-baseline-status
tracker_ref: AUT-255
document_id: PBI-CORE-REPO-BASELINE-STATUS
execution_id: "ab86076d-4b32-47af-8a8c-b6d6ea0f7339"
agent: tekton
phase: Ejecución
status: implemented
norm_ref: features-documentation-pattern
---

# Implementation — aut-255-repo-baseline-status (`AUT-255`)

## Resumen

Subcomando de solo lectura `repo-baseline-status --json` en `sddia-qa`: contrato JSON `DOMAIN_BLIND` (rama, HEAD, paridad main/origin/main, porcelain, `.vscode/`, `stash@{0}`) con 0 mutaciones y DA-2 (0 rutas absolutas de host en JSON).

## Cambios

| Path | Cambio |
|------|--------|
| `SddIA/tools/sddia-qa/src/repo_baseline_status.rs` | **Nuevo** — `run`, `collect_baseline`, sondas Git RO, sanitizado DA-2, vacunas `aut255_*` TempDir |
| `SddIA/tools/sddia-qa/src/lib.rs` | `pub mod repo_baseline_status;` |
| `SddIA/tools/sddia-qa/src/main.rs` | `use sddia_qa::repo_baseline_status`; línea en `usage()`; brazo `match` `"repo-baseline-status"` |
| `docs/features/aut-255-repo-baseline-status/oracle-red.log` | Ola 0 rojo documentado |

## Contrato JSON (campos)

`branch`, `head_short`, `head_full`, `head_eq_main_eq_origin`, `porcelain_count`, `worktree_clean`, `vscode_present`, `vscode_ignored`, `stash_top` (`ref`/`short_sha`/`subject` \| `null`), `success`.

## Fuera de alcance (respetado)

Mutaciones Git; reescritura Guardrail F2; hardcodes SHA/rama/conteos; semillas `docs/todos/`; tocar `cumulo.paths.json`.
