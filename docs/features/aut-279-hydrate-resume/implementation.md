---
feature_name: aut-279-hydrate-resume
created: "2026-12-17"
updated: "2026-12-17"
process: feature
purpose: Materialización Tekton — hidratar persist_ref desde active-executions en resume (AUT-279)
branch_name: feat/aut-279-hydrate-resume
persist_ref: docs/features/aut-279-hydrate-resume
tracker_ref: AUT-279
document_id: AUT-279
execution_id: "9ce57ea3-7715-485f-b41a-13a54ceabf20"
anchor_sha: "245a81c4"
agent: tekton
phase: execution
status: executed
verdict: ok
norm_ref: features-documentation-pattern
---

# Implementación — aut-279-hydrate-resume (`AUT-279`)

Superficie: `SddIA/engine/execute-process` únicamente.

- `hydrate_persist_ref_from_active_execution(repo, inputs) -> Result<(), String>` en `execution_registry.rs`.
- Precuela en `executor::run_generic` (L1133) y `residual_runner::run_generic` (L1140), antes de `apply_deterministic_process_defaults` (L1134 / L1141) y de `validate_process_inputs_ex`.
- Drift confirmado frente a la semilla L1110–L1112: `executor` defaults en ~L1133; `residual_runner` en ~L1138 antes del cableado y L1140 tras el import + la llamada.
- `defaults.rs` sin mutación: `task_slug` sigue en ~L123–L126 y `set_if_blank` en ~L168–L192.
- Sin ampliación de `active_execution_entry`. Sin filtro por `process_name`.
- `sddia-io` y `accept_pr_remote_ci.rs` sin cambios.
