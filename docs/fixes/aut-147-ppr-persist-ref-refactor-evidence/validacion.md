---
feature_name: aut-147-ppr-persist-ref-refactor-evidence
created: 2026-11-29
process: bug-fix
branch: fix/aut-147-ppr-persist-ref-refactor-evidence
branch_name: fix/aut-147-ppr-persist-ref-refactor-evidence
persist_ref: docs/fixes/aut-147-ppr-persist-ref-refactor-evidence
pbi_ref: AUT-147
tracker_ref: AUT-147
execution_id: 0dc13d72-9da3-4570-a92d-77d14ae7c03b
global: APTO
checks:
  ac1_refactor_persist_ref: APTO
  ac2_handoff_persist_or_friction: APTO
  ac3_diff_seal_scoped_to_diff: APTO
  ac4_pre_handoff_restore_envelope: APTO
  ac5_skill_git_manager_evidence: APTO
  ac6_execute_process_and_kalma2_tests: APTO
  annex_snapshot_excludes_sddia_mutations: APTO
  unit_aut147: APTO
git_changes:
- SddIA/core/cumulo.paths.json
- SddIA/core/eda-coverage.json
- SddIA/engine/execute-process/src/engine/diff_seal.rs
- SddIA/engine/execute-process/src/engine/eda_bus_topology.rs
- SddIA/engine/execute-process/src/engine/phase_capsules.rs
- SddIA/engine/execute-process/src/engine/pull_request_review.rs
- SddIA/engine/execute-process/src/engine/workspace.rs
- SddIA/evolution/7ab6a90b-fad4-4c26-9f50-b3515e3b2bdf.md
- SddIA/evolution/Evolution_log.md
- SddIA/scripts/tools/kalma2-agent-runtime-cursor.py
- SddIA/scripts/tools/test_kalma2_runtime_timeout.py
- SddIA/skills/git-manager.md
- docs/audits/AUT-147.md
- docs/fixes/aut-147-ppr-persist-ref-refactor-evidence/
git_evidence_source: skill:git-manager
validated_base_sha: 35fe094183eac22a3484f153ce74861a7e107916
validated_head_sha: 7088d3c65dd8050a61f2807d328ec80675aa135f
validated_tree_sha: 5a99ee8a1d0f6e8594d392ac2563d8852daf5f85
diff_digest: sha256:f5ddbb16e2ce632384a441a0bdfbd9cbef9cb9e678cd55657081fe53d680d708
---

# Validación — AUT-147

## Veredicto

global: APTO. `refactor/` resuelve `paths.refactorPath`. El handoff no barre `validacion.md` ajenos. El snapshot no incorpora mutaciones `.SddIA/**`. La prótesis usa la cápsula `skill:git-manager`.

## Evidencia

| CA | Resultado |
| --- | --- |
| AC1 | `aut147_refactor_prefers_refactors_dir_over_features` |
| AC2 | `aut147_handoff_blocks_when_persist_ref_unresolved` |
| AC3 | `aut147_unscoped_sweep_ignores_legacy_apto_outside_diff` |
| AC4 | `aut147_handoff_infers_refactor_persist_and_records_restore` |
| AC5 | `test_aut147_prompt_and_native_skill_evidence` — `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO` |
| AC6 | `cargo test -p execute-process --lib aut147_` 5/5. Suite completa: 4 fallos de redb por contención en paralelo (verdes en serie) y 2 rojos previos en `35fe0941` (`ac18_linear_in_review_rejects`, `split_md_frontmatter_preserves_capability_taxonomy_catalog`) |
| Anexo | `aut147_snapshot_drops_instance_vault_mutations_keeps_deletes` |

## Cierre

Un PR vía `delivery-close-cycle`. Provider linear. Sin ficheros nuevos en `docs/todos/`.