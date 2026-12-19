---
feature_name: aut-297
created: "2026-12-19"
process: bug-fix
branch_name: fix/aut-297
persist_ref: docs/fixes/aut-297
pbi_ref: AUT-297
tracker_ref: AUT-297
execution_id: "25f81647-be6d-4295-b9fe-09001e087ade"
phase: implementation
agent: tekton
---

# Implementation — AUT-297

## Alcance L1 (`sddia-qa`)

- `pr_ci_status.rs`: flag CLI `--pr-url`; campo `Parsed.pr_url`; `collect_pr_ci_status` acepta `pr_url_raw` e inyecta `inputs.pr_url` cuando la URL pasa saneo (`sanitize_pr_url_injected` + `json_has_absolute_host_paths`); rechazo `invalid_parameters` si `--pr-url` fue inválido; `run` siempre `skip_lab=false`.
- `capabilities_manifest.rs`: `--pr-url` en `F_PR_CI`.
- `main.rs`: usage de `pr-ci-status` actualizado.

## Alcance L2 (`execute-process`)

- `accept_pr_remote_ci.rs`: resolución con claves `pr_url` y `remote_pr_url` (precedencia `pr_url`); `is_shell_token_safe` antes de `gh pr view` por rama; fin del `.ok()?` silencioso — `remote_ci_gh_view_failed` cuando hay `.git` y falla `invoke_shell_executor`; `remote_pr_unresolvable` sin URL; `skip_lab` preserva bypass en ramas `GhViewFailed`.
- Sin cambios en `accept_pr.rs` ni `pull_request_review.rs` (D6).

## Crates tocados

- `sddia-qa`, `execute-process` únicamente. Cero diffs en `sddia-io` / `sddia-core`.

## Build y resello

- `cargo build --release -p execute-process -p sddia-qa` (`CARGO_TARGET_DIR=SddIA/target`).
- `execute-process --seal-capsules` con `names: ["sddia-qa","execute-process"]`, `write_genome: false`, `write_witness: true`.
- `verify-compiled-capsules`: `41/41`, `stale_count: 0`.

## Tests añadidos / ajustados

- `pr_ci_status`: `aut297_*` (lab URL, URL absoluta rechazada, CLI `--pr-url`, URL vacía).
- `accept_pr_remote_ci`: `aut297_*` (alias `remote_pr_url`, precedencia, rama insegura, `remote_ci_gh_view_failed` con repo git).