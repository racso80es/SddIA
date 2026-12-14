---
feature_name: aut-176-argos-validacion-handoff-ppr
created: "2026-12-14"
process: bug-fix
branch_name: fix/aut-176-argos-validacion-handoff-ppr
persist_ref: docs/fixes/aut-176-argos-validacion-handoff-ppr
tracker_ref: AUT-176
execution_id: "3dabf86a-2a0f-480d-93bc-d947c0c11330"
phases:
  - id: H1
    name: Higiene pre-DCC de _agent_handoff.md y ajuste prompt L1206
    status: done
  - id: H2
    name: Contrato fail-closed global APTO/NO_APTO en apto_coherence, DCC y prompt L588
    status: done
  - id: H3
    name: Fallback state.workspace.persist_ref post-PPR en residual_runner y regresiones
    status: done
  - id: H4
    name: Release selectivo, sellado de capsula execute-process y suite paralela
    status: done
---

# Plan — AUT-176

Orden de ejecución para Tekton (`bug-fix --resume` con `execution_id: 3dabf86a-2a0f-480d-93bc-d947c0c11330`): **H1 → H2 → H3 → H4**.

> **Regla de coherencia documental (`apto_coherence_open_phases`):** al completar cada fase, actualizar `status: done` en `plan.md` y registrar el mismo `id` (`H1`, `H2`, `H3`, `H4`) en `execution.md:phases_closed`.

## H1 — Higiene pre-DCC de `_agent_handoff.md` y ajuste prompt L1206

1. En `SddIA/engine/execute-process/src/engine/phase_capsules.rs`:
   - Implementar `is_agent_handoff_path(path: &str) -> bool` e integrarlo en `should_omit_from_snapshot`.
   - En `capsule_delivery_snapshot_final_with_repo`, invocar `sanitize_persist_handoff` sobre `persist_ref` (con fallback `state.workspace.persist_ref`) después de `flush_lifecycle_peaje_pre_snapshot` y antes de `git status`/commit, guardando el reporte en `state["snapshot_handoff_hygiene"]`.
   - Añadir tests `aut176_filter_snapshot_omits_untracked_agent_handoff` y `aut176_snapshot_sanitizes_untracked_handoff_before_commit`.
2. En `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py` (L1206): clarificar la instrucción de `_agent_handoff.md` para evitar el eco `- _agent_handoff.md no reescrito`.

## H2 — Contrato fail-closed `global: APTO | NO_APTO` en `apto_coherence`, DCC y prompt L588

1. En `SddIA/engine/execute-process/src/engine/apto_coherence.rs`:
   - Definir `pub const FRICTION_VALIDACION_SCHEMA: &str = "apto_coherence_validacion_schema";` (clasificado como `FrictionCodeDto::DocCoherence` en `sddia-io` L138 → `0 UNCLASSIFIED`).
   - Implementar `check_validacion_global_schema(repo, persist)` leyendo `read_frontmatter_map` (Opción A, sin modificar `sw-cycle-persist`) e invocarlo desde `validate_doc_closure_coherence` siempre que `validacion.md` exista.
   - Añadir tests `aut176_doc_closure_blocks_verdict_ok_without_global`, `aut176_doc_closure_blocks_non_canonical_global`, `aut176_doc_closure_blocks_global_verdict_contradiction`, `aut176_doc_closure_allows_canonical_no_apto_and_apto` y `aut176_friction_validacion_schema_classified_no_unclassified`.
2. En `SddIA/engine/execute-process/src/engine/delivery_close.rs` (L756–762): registrar `Some(apto_coherence::FRICTION_VALIDACION_SCHEMA)` en `dcc_pre_pr_qa_block_suppresses_fracture`.
3. En `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py` (L588): reforzar el prompt de Argos en `verification` exigiendo `global: APTO` o `global: NO_APTO` coherente con `verdict`.

## H3 — Fallback `state.workspace.persist_ref` post-PPR en `residual_runner` y regresiones

1. En `SddIA/engine/execute-process/src/engine/residual_runner.rs` (L1319–1342):
   - Extraer `resolve_ppr_persist_ref(inputs, state)` con orden `inputs.persist_ref` → `state.persist_ref` → `state.workspace.persist_ref` y usarlo antes de `restore_persist_ref_worktree` en salida de `pull-request-review` (éxito y fallo).
   - Añadir tests `aut176_resolve_ppr_persist_ref_falls_back_to_state_workspace` y `aut176_post_ppr_leaves_zero_dirty_handoff_and_audits`.

## H4 — Release selectivo, sellado de cápsula `execute-process` y suite paralela

Secuencia estricta obligatoria (preserva cláusula en frío `AUT-243` y paridad `KA-TOR-01`):

1. Compilar selectivamente en release (NUNCA `--workspace`, sin `cargo` por MCP):
   `CARGO_TARGET_DIR=SddIA/target RUSTFLAGS="-D warnings" cargo build --release -p execute-process`
2. **Sellar cápsula ANTES de lanzar la suite paralela** (JSON literal):
   `SDDIA_ALLOW_STALE_RUNTIME=0 ./sddia-run.sh --seal-capsules --inputs '{"names":["execute-process"],"write_genome":false,"write_witness":true}'`
3. Verificar paridad `KA-TOR-01`: `sddia-qa verify-compiled-capsules --json` (`41/41`, `stale_count: 0`, `missing_count: 0`; si `KA_TOR_01_PARITY` queda `INCONCLUSO`, re-sellar vía `stop_after: ["verification"]`).
4. Ejecutar tests focalizados y suite completa de `execute-process --lib` **en paralelo** (sin `--test-threads=1`):
   - `sddia-qa run-cargo-test -- -p execute-process --lib aut176_`
   - `sddia-qa run-cargo-test -- -p execute-process --lib`
5. Materializar `implementation.md` y `execution.md` (con `phases_closed: H1..H4`, `0` literales bloqueantes y `0` rutas absolutas DA-2).
6. En cierre gobernado (`pr-close-governed`, sin `git push` manual; PPR Rama 2 `code_diff` + `tasks_path`; Parada Paso 0 EDA o Rama 1 `accept-pr` con `qa-attestation/1.0`): ejecutar la **validación en frío de idempotencia `sha256` del rollup diario de telemetría (`AUT-248`)**.
