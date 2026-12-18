---
feature_name: aut-285
created: "2026-12-18"
process: bug-fix
branch_name: fix/aut-285
persist_ref: docs/fixes/aut-285
pbi_ref: AUT-285
tracker_ref: AUT-285
execution_id: "acb0e7cb-6ba9-41e5-b28a-36c07f6aba03"
---

# Implementación — AUT-285

## L1 `dor.rs` — `all_tokens`

- Dedup global con `HashSet` preservando orden de familias (paths → line_refs → shas → symbols → tracker_refs).

## L2 `dor.rs` — `format_locked_evidence_section`

- Cada token en línea propia fenceada `` `token` `` (round-trip con `symbol_re`).

## L3 `run.rs` — `item.refined.md`

- Tras `seal_with_refined_body` hacia dialéctico remoto, re-sella con `TrackerDescriptionDialect::FileMarkdown` y `fs::write(refined_md_path, sealed_workspace)`.

## Oráculos

- Tests `aut285_o1`…`aut285_o4` en `dor.rs` (O-1…O-4).
- No-regresión spot: `aut140_*` / `aut175_*` en el mismo crate.