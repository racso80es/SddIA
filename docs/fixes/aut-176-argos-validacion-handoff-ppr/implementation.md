---
feature_name: aut-176-argos-validacion-handoff-ppr
created: "2026-12-14"
process: bug-fix
phase: execution
branch_name: fix/aut-176-argos-validacion-handoff-ppr
persist_ref: docs/fixes/aut-176-argos-validacion-handoff-ppr
tracker_ref: AUT-176
agent: tekton
execution_id: "3dabf86a-2a0f-480d-93bc-d947c0c11330"
---

# Implementation — AUT-176

## Resumen de cambios (Opción A — sin tocar `sw-cycle-persist` ni `sddia-io`)

| Fase | Archivo | Cambio aplicado |
|---|---|---|
| H1 | `SddIA/engine/execute-process/src/engine/phase_capsules.rs` | Añadido `is_agent_handoff_path` en `should_omit_from_snapshot` (cubre `filter_snapshot_commit_files` y `porcelain_excluding_preserved_untracked_todos`), más `sanitize_handoff_pre_snapshot` en `capsule_delivery_snapshot_final_with_repo` tras `flush_lifecycle_peaje_pre_snapshot` y antes de `git status`/commit. Tests `aut176_filter_snapshot_omits_untracked_agent_handoff` y `aut176_snapshot_sanitizes_untracked_handoff_before_commit`. |
| H1 | `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py` | Clarificada instrucción en L1206 sobre gestión automática de `_agent_handoff.md` por el runtime para evitar eco `- _agent_handoff.md no reescrito`. |
| H2 | `SddIA/engine/execute-process/src/engine/apto_coherence.rs` | Definido `FRICTION_VALIDACION_SCHEMA = "apto_coherence_validacion_schema"` (mapeado a `FrictionCodeDto::DocCoherence` en `sddia-io`, `0 UNCLASSIFIED`) e implementado `check_validacion_global_schema` en `validate_doc_closure_coherence` usando `cycle_persist::read_frontmatter_map`. 5 tests `aut176_doc_closure_*` y `aut176_friction_validacion_schema_classified_no_unclassified`. |
| H2 | `SddIA/engine/execute-process/src/engine/delivery_close.rs` | Registrado `Some(apto_coherence::FRICTION_VALIDACION_SCHEMA)` en `dcc_pre_pr_qa_block_suppresses_fracture`. |
| H2 | `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py` | Reforzado prompt de Argos en L588 exigiendo frontmatter YAML canónico `global: APTO` o `global: NO_APTO` coherente con `verdict`. |
| H3 | `SddIA/engine/execute-process/src/engine/residual_runner.rs` | Extraído `resolve_ppr_persist_ref(inputs, state)` con precedencia `inputs.persist_ref` → `state.persist_ref` → `state.workspace.persist_ref` antes de `restore_persist_ref_worktree` en salida de `pull-request-review` (éxito y fallo). Tests `aut176_resolve_ppr_persist_ref_falls_back_to_state_workspace` y `aut176_post_ppr_leaves_zero_dirty_handoff_and_audits`. |
| H4 | Cápsulas release | Compilados `--release` (`RUSTFLAGS="-D warnings"`) `-p execute-process` y `-p sddia-qa` (dependiente stale detectado por `KA-TOR-01`), selladas ambas cápsulas y verificado `41/41` (`stale_count: 0`, `missing_count: 0`). |
