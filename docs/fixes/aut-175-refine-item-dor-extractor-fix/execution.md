---
feature_name: aut-175-refine-item-dor-extractor-fix
created: "2026-12-05"
process: bug-fix
phase: execution
branch_name: fix/aut-175-refine-item-dor-extractor-fix
persist_ref: docs/fixes/aut-175-refine-item-dor-extractor-fix
pbi_ref: AUT-175
tracker_ref: AUT-175
document_id: PBI-CORE-REFINE-ITEM-DOR-EXTRACTOR-FIX
execution_id: "1eedb021-eea7-41c8-9dc8-2dee0e3a8d02"
agent: tekton
verdict: ok
---

# Execution — AUT-175

Oráculos: git_status OK (0 paths `.SddIA/`); sddia-qa run-cargo-test OK (`aut175_`, 6/6); `linear_direct_cycle_e2e` OK (5/5); verify-compiled-capsules OK (`41/41`, `stale_count: 0`).

## Oráculos

| ID | Oráculo | Resultado |
|----|---------|-----------|
| git_status | `0` rutas bajo `.SddIA/` en `git status --porcelain` (residuos E2E revertidos tras `linear_direct_cycle_e2e`) | **ok** |
| O-1 AC-1 | paridad `bug`/`fix` DoR | **ok** — `aut175_type_bug_canonicalizes_to_fix`, `aut175_dor_profile_bug_matches_item_type_fix`, `aut175_dor_profile_bug_equals_canonical_fix` |
| O-2 AC-2 | 0 writes tracker en clarificación | **ok** — `aut175_clarification_zero_tracker_write_ops` |
| O-3 AC-3 | paths `.SddIA/...` | **ok** — `aut175_extract_preserves_dot_sddia_prefix` |
| O-4 | fechas YAML entrecomilladas | **ok** — `aut175_refined_date_emitted_as_quoted_string` |
| O-5 | `sddia-qa run-cargo-test -p execute-process --lib aut175_` | **ok** — 6 passed / 0 failed |
| O-6 AC-4 e2e | `cargo test -p execute-process --lib linear_direct_cycle_e2e` | **ok** — 5 passed / 0 failed (`ac7`…`ac10`) |
| KA-TOR-01 | `sddia-qa verify-compiled-capsules --json` (`SDDIA_ALLOW_STALE_RUNTIME=0`) | **ok** — `41/41`, `stale_count: 0`, `missing_count: 0`, `success: true` |

## AC

| AC | Estado |
|----|--------|
| AC-1 | ok |
| AC-2 | ok |
| AC-3 | ok |
| AC-4 | ok (aut175_ + e2e Linear + KA-TOR-01; 0 `.SddIA/` en árbol del commit) |

## Veredicto Tekton

**ok** — fix materializado y re-oráculos materializados en verde antes del commit en rama.

## Artefactos

- `docs/fixes/aut-175-refine-item-dor-extractor-fix/implementation.md`
- `docs/fixes/aut-175-refine-item-dor-extractor-fix/execution.md`
- Código: `dor.rs`, `run.rs`, `item_lifecycle_frontmatter.rs` (`prepare.rs` sin diff)