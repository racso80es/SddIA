---
feature_name: aut-345
created: "2026-12-25"
process: bug-fix
branch_name: fix/aut-345
persist_ref: docs/fixes/aut-345
pbi_ref: AUT-345
tracker_ref: AUT-345
agent: tekton
execution_id: "5fb312ce-c3c4-475f-9c58-6113efe01e46"
---
# Implementación — AUT-345

## T1 — Clasificador SSOT y override en el watcher

- `qa_profile.rs`: `path_is_passive` (espejo de `hook_common.sh`), `delta_class_for_paths` (vacío → `active`), `delta_class_for_branch` (`origin/main...branch`, fallback `main...`; irresoluble → `active`), `resolve_dispatch_qa_profile` (D3/D4) y `upgrade_ppr_docs_only_if_branch_active` (D5).
- `route_domain_core.rs`: el despacho PPR (`author=eda-bus-watcher`) deja de copiar `payload.qa_profile`; inyecta el perfil resuelto sobre `payload.branch`.
- Vacunas: `aut345_path_is_passive_mirrors_hook`, `aut345_empty_paths_fail_closed_active`, `aut345_watcher_overrides_docs_only_on_active_delta`, `aut345_watcher_keeps_docs_only_on_passive_delta`, `aut345_watcher_unresolved_delta_fail_closed_full`.

## T2 — Cinturones PPR, atestación y hook

- D5: `executor.rs` y `residual_runner.rs` elevan `docs-only` → `full` al inicio de `run_generic` si `pr_branch` es delta activo. `pull_request_review.rs` no se mutó: el cinturón corre antes de las fases.
- D6: `qa_attestation.rs` `try_write_from_ppr` reclasifica la rama; si `docs-only` y delta activo y el PPR corrió camino docs-only → `Err("docs-only attestation refused on active delta")`; si el PPR no fue docs-only, sella `full`.
- D7: `pre_push_gate.sh` PR OPEN y present clasifican `delta_paths_vs_main "$local_sha"` (`origin/main...` / `main...`). `hook_common.sh` vacío → `active`. `path_is_passive` se conserva.
- Vacunas: `aut345_ppr_upgrades_docs_only_when_branch_active`, `aut345_attestation_refuses_docs_only_on_active`, `aut345_hook_d7_origin_main_and_empty_active`.

## T3 — cli-detach B1/B2

- B1: `maybe_detach` inyecta `SDDIA_DETACHED_CORRELATION_ID`; `rewrite_child_args_with_identity` reescribe `--inputs` / `--inputs-file` con `execution_id` y `correlation_id` resueltos (`set_if_blank`; overlay no vacío se conserva).
- `workspace.rs` `bootstrap_workspace` hidrata `correlation_id` desde inputs o env.
- B2: `main.rs` tras `catch_unwind` marca failed pre-fase en el hijo (`SDDIA_DETACHED_EXECUTION_ID`) si envelope fallo, `Err` o panic. `mark_running_failed_pre_phase` solo si ledger `running` y `phase_reports` ausente/vacío; no pisa `cancelled` ni terminal.
- `execution_registry.rs`: `sanitize_death_reason` (sin paths absolutos, tope 512 B); flush preserva `death_reason`.
- Vacunas: `aut345_detach_propagates_correlation_id`, `aut345_detach_child_marks_failed_pre_phase`.

## T4 — death_reason en execution-status

- `execution_status.rs`: si `status == "running" && !process_alive`, `death_reason` string sanitizado (`sanitize_owned`); fuentes: índice → `execution_report.error` / fase failed → `process_not_alive`. Fuera del predicado: `null`. Siempre incluye la clave. No lee `detached.log`. Centinelas AUT-336 intactos. DA-2 intacto.
- Vacunas: `aut345_execution_status_death_reason_when_running_dead`, `aut345_execution_status_death_reason_null_when_alive_or_terminal`.

## Vacunas `--lib` (filtro `aut345_`)

execute-process: 10 passed. sddia-qa: 2 passed. Regresión `aut335_` 8, `aut336_` 11, `aut178_` 5.

## Touchpoints

| Superficie | Cambio |
|------------|--------|
| `SddIA/engine/execute-process/src/engine/qa_profile.rs` | D1–D5 + vacunas |
| `SddIA/engine/execute-process/src/engine/route_domain_core.rs` | override D3/D4 |
| `SddIA/engine/execute-process/src/engine/executor.rs` | cinturón D5 |
| `SddIA/engine/execute-process/src/engine/residual_runner.rs` | cinturón D5 |
| `SddIA/engine/execute-process/src/engine/qa_attestation.rs` | cinturón D6 |
| `SddIA/scripts/qa/git-hooks/pre_push_gate.sh` | D7 |
| `SddIA/scripts/qa/git-hooks/hook_common.sh` | D7 vacío → active |
| `SddIA/engine/execute-process/src/engine/cli_detach.rs` | B1 env + rewrite |
| `SddIA/engine/execute-process/src/engine/workspace.rs` | hidratar correlation_id |
| `SddIA/engine/execute-process/src/main.rs` | B2 failed pre-fase |
| `SddIA/engine/execute-process/src/engine/execution_registry.rs` | death_reason + failed pre-fase |
| `SddIA/tools/sddia-qa/src/execution_status.rs` | D12/D13 |
| `pull_request_review.rs` | no mutado (D5 en run_generic) |
| genoma de proceso / `docs/todos/` | no tocados |

## KA-TOR-01

Rebuild `cargo build` debug/release: **NO EJECUTADO** / **Shell Rejected** (`CERBERO_DENY: executable not in whitelist`). `verify-compiled-capsules --json`: `stale_count: 2` (`execute-process:source_drift`, `sddia-qa:source_drift`), `success: false`. Binarios release vigentes siguen siendo pre-parche (F1 `727f8de1-…` aún sin clave `death_reason`).
