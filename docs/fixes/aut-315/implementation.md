---
feature_name: aut-315
created: "2026-12-21"
process: bug-fix
phase: execution
branch_name: fix/aut-315
persist_ref: docs/fixes/aut-315
document_id: PBI-FIX-RUNTIME-PROOFS-QA-IS-VALID-SHA
tracker_ref: AUT-315
execution_id: "9bca3a27-d090-4ee8-8448-4fa3cd999492"
agent: tekton
---

# Implementation — AUT-315

## Resumen

Causa raíz: `attestation_item` calculaba `is_valid = schema_ok && TTL` sin anclar `head_sha`/`branch`/`tree_sha` a los filtros CLI; `list_attestations` descartaba `filters.commit`. Fix: threading D1 + fórmula D2–D5 (igualdad exacta commit/branch; `tree_sha` no vacío si `--commit`) + vacunas T1–T6. `expired` permanece TTL-only. DOMAIN_BLIND intacto (0 mutaciones proofs/git).

## Cambios por superficie

### L1 — Binding en evaluador (AC-1..AC-5)

En `runtime_proofs_status.rs`:

- `collect_proofs_status` → `list_attestations(..., filters.branch, filters.commit, ...)`
- `attestation_item(name, doc, commit, branch_filter)` aplica:
  - `commit_bound`: sin `--commit` → true; con filtro → `head_sha == commit` (exacto)
  - `branch_bound`: sin `--branch` → true; con filtro → campo `branch`/`source_branch` == filtro (exacto; slug no basta para `is_valid`)
  - `tree_ok`: si `--commit` → `tree_sha` presente (no vacío vía `pick_str`)
  - `is_valid = schema_ok ∧ ttl_ok ∧ commit_bound ∧ branch_bound ∧ tree_ok`

### L2 — Vacunas de contrato (AC-1..AC-4)

| ID | Test | Expectativa |
|----|------|-------------|
| T1 | `aut315_is_valid_true_when_commit_branch_and_tree_match` | `is_valid == true` |
| T2 | `aut315_is_valid_false_when_commit_mismatches_head_sha` | `is_valid == false`; `expired == false` |
| T3 | `aut315_is_valid_false_when_branch_field_diverges_under_slug_listing` | ítem listado; `is_valid == false` |
| T4 | `aut315_is_valid_false_when_commit_set_but_tree_sha_missing` | `is_valid == false` |
| T5 | `aut315_without_filters_keeps_aut256_ttl_semantics` | AUT-256 TTL-only |
| T6 | `aut315_invalid_commit_filter_sanitizes_to_none` | commit inválido → sin bound |

Ajuste AUT-256: bajo `--branch feat/demo`, `demo.json` (campo `branch=other`, listado por slug) aserta `is_valid == false` (D4).

## Paths relativos al piloto (PersistKind::Fix)

- `docs/fixes/aut-315/implementation.md`
- `docs/fixes/aut-315/execution.md`
- `docs/fixes/aut-315/oracle-red.log`
- `SddIA/tools/sddia-qa/src/runtime_proofs_status.rs`

## Fuera de alcance (sin tocar)

- Resolver `commit^{tree}` vía git en este comando.
- Flag `--tree` / contrato CLI nuevo.
- Endurecer `validate_attestation_value` / accept-pr.
- Filtrar ítems fuera del listado por `--commit`.
- `docs/todos/` / `_agent_handoff.md`.
