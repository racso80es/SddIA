---
feature_name: aut-143-dcc-ppr-qa-attestation-decouple
created: "2026-12-06"
process: bug-fix
phase: Ejecución
agents: tekton
branch_name: fix/aut-143-dcc-ppr-qa-attestation-decouple
persist_ref: docs/fixes/aut-143-dcc-ppr-qa-attestation-decouple
tracker_ref: AUT-143
execution_id: "a3b89606-2b2e-4231-bdd8-3b8c7642e888"
---

# Implementation — AUT-143

Desacople DCC ↔ PPR en Gate pre-PR QA: el peaje `qa-attestation/1.0` deja de bloquear la presentación; `accept-pr` sigue fail-closed.

## H1 — Gate sin peaje attestation (AC-1)

Archivo: `SddIA/engine/execute-process/src/engine/delivery_close.rs` → `capsule_gate_pre_pr_qa`

- Eliminada la llamada bloqueante a `validate_attestation_for_branch_head`.
- Conservados: lab skip `SDDIA_LAB_SKIP_PRE_PR_QA_GATE`, `worktree_not_closed`, `root_topology_dirty`.
- Camino feliz: `status: executed` + telemetría `qa_attestation_deferred: "accept-pr|pre-push"`.
- Variable `branch` retirada del gate (ya no se usa).
- Test fracture `dcc_fracture_suppressed_on_pre_pr_qa_gate_block` actualizado a `worktree_not_closed`.

## H2 — Reorden sello → gate (AC-2/3)

Archivo: `SddIA/library/codexes/codex-software-engineering/process/delivery-close-cycle.md`

- `phases`: `sello_diff_validacion` **antes** de `gate_pre_pr_qa`; suite pre-PR intacta después.
- Intents y notas operativas alineados (Gate sin peaje attestation; sello void post-commit).
- `hash_signature` no editado a mano. Recálculo `sddia-qa recalc-process-hash-signatures --write --files delivery-close-cycle`: `sha256:ca8b3570b3d1facc109c07b65d87f4175707ca61d2571ad6d68aaeb441429378`. `verify-process-integrity` OK. `gate-entity-no-anemia --if-touched` violation_count 0.

## H3 — Void atestación post-sello (AC-2)

En `capsule_diff_seal_validacion`, brazo `Ok` tras `invoke_git_manager(commit)`:

- `qa_attestation::remove_attestation_for_branch(repo, &branch)`
- `entry["qa_attestation_voided"] = voided` (false si no había fichero; no falla el sello)
- Lab `SDDIA_LAB_SKIP_DIFF_SEAL`: sin void (no hay commit).
- Prohibido: emitir / patch `tree_sha` desde DCC.

## H4 — Vacunas T1–T6 (AC-3/4)

| ID | Test | Resultado oráculo |
|----|------|-------------------|
| T1 | `aut143_t1_gate_without_attestation_executes_when_tree_clean` | ok |
| T2 | `aut143_t2_gate_blocks_dirty_worktree` | ok |
| T3 | `ka_root_phys_3_dcc_gate_blocks_empty_ephemeral_dir_without_fracture` | ok |
| T4 | `aut143_t4_seal_voids_prior_attestation_wiring_and_remove` | ok |
| T5 | `ka_ppr_*` en `qa_attestation` / `accept_pr` (fail-closed intacto) | ok |
| T6 | `codex_orders_materializar_evolution_before_diff_seal` (assert `seal < gate`) | ok |

## Superficies tocadas

| Path | Cambio |
|------|--------|
| `SddIA/engine/execute-process/src/engine/delivery_close.rs` | Gate, void sello, vacunas T1/T2/T4, orden T6 |
| `SddIA/library/codexes/.../delivery-close-cycle.md` | Reorden phases + notas |
| `docs/fixes/aut-143-dcc-ppr-qa-attestation-decouple/{implementation,execution}.md` | Cascada bug-fix |

## Fuera de alcance (respetado)

- Sin relajar `validate_for_accept_pr*` / issuer / MAN-45.
- Sin emisión de atestación desde DCC.
- Sin `docs/todos/` ni reescritura de `_agent_handoff.md`.
- Sin inventar `hash_signature`.
