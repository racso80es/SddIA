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
verdict: ok
phases_closed:
  - H1
  - H2
  - H3
  - H4
---

# Execution — AUT-143

## Veredicto

ok. H1–H4 materializados. Vacunas T1–T6 vía `sddia-qa run-cargo-test -- -p execute-process --lib <filtro>` con exit 0.

## phases_closed

IDs exactos de `plan.md`: H1, H2, H3, H4. Frontmatter de `plan.md`: las cuatro con `status: done`.

## Oráculo tests

Comando: `SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib <filtro>`.

| ID | Filtro | Resultado |
|----|--------|-----------|
| T1 | `aut143_t1_gate_without_attestation_executes_when_tree_clean` (filtro `aut143_`) | ok, 1 passed |
| T2 | `aut143_t2_gate_blocks_dirty_worktree` (filtro `aut143_`) | ok, 1 passed |
| T3 | `ka_root_phys_3_dcc_gate_blocks_empty_ephemeral_dir_without_fracture` | ok, 1 passed |
| T4 | `aut143_t4_seal_voids_prior_attestation_wiring_and_remove` (filtro `aut143_`) | ok, 1 passed; `remove_attestation_for_branch` y `qa_attestation_voided` |
| T5 | `ka_ppr_` | ok, 6 passed (`qa_attestation` y `accept_pr`, incluye `validate_for_accept_pr`) |
| T6 | `codex_orders_materializar_evolution_before_diff_seal` | ok, 1 passed; assert sello antes de Gate pre-PR QA |

El filtro `aut143_` cerró 3 passed; 0 failed. Filtro extra `dcc_fracture_suppressed_on_pre_pr_qa_gate_block`: 1 passed.

## AC mapping (SSOT AUT-143)

| AC | Criterio SSOT | Evidencia |
|----|---------------|-----------|
| AC-1 | Orden causal desacoplado: `delivery-close-cycle` sella, publica y presenta sin exigir `qa-attestation/1.0` previa que solo `pull-request-review` emite sobre un PR ya presentado | H1 `capsule_gate_pre_pr_qa` sin `validate_attestation_for_branch_head`; T1 executed; `qa_attestation_deferred` accept-pr\|pre-push |
| AC-2 | El sello `diff_digest` / `validated_*_sha` no deja una `qa-attestation/1.0` vigente invalidada por `tree_sha mismatch` ni un bucle DCC ↔ PPR | H2 `sello_diff_validacion` antes de `gate_pre_pr_qa`; H3 void post-commit; T4 y T6 ok |
| AC-3 | `accept-pr` sigue exigiendo `qa-attestation/1.0` válida (`issuer_process` pull-request-review, `verdict` aprobado, `tree_sha` coincidente) | T5 `ka_ppr_*` ok; `validate_for_accept_pr*` sin relajar |
| AC-4 | Tests unitarios e de integración cubren el desacople del gate/sello y la conservación de la aduana `accept-pr` | T1–T6 ok bajo `sddia-qa run-cargo-test` |

## Hash MAN-58

`sddia-qa recalc-process-hash-signatures --write --files delivery-close-cycle` → `sha256:ca8b3570b3d1facc109c07b65d87f4175707ca61d2571ad6d68aaeb441429378`. `verify-process-integrity` OK.
