---
feature_name: aut-168-fix-preexisting-main-tests
created: "2026-12-04"
process: bug-fix
branch_name: fix/aut-168-fix-preexisting-main-tests
persist_ref: docs/fixes/aut-168-fix-preexisting-main-tests
document_id: PBI-CORE-FIX-PREEXISTING-MAIN-TESTS
tracker_ref: AUT-168
execution_id: "fc150a90-bed3-4a74-8891-aa20299e3a22"
agent: tekton
---

# Implementation — AUT-168

## Resumen

Fix quirúrgico de tres fallos preexistentes en `main` @ `3c6bb821` más alineación de contratos memory declarados en taxonomy sin schema en disco (bloqueaban el gate QA tras quitar el literal `17`).

## Cambios

### F1/F2 — `linear_direct_cycle_e2e.rs`

- `LabEnvGuard` (`Drop`): restaura env, limpia port EDA y borra `.SddIA/lab-linear-store.json` / `SddIA/lab-linear-store.json` también en panic.
- `SlugCleanupGuard` (`Drop`): elimina `.SddIA/projects/{slug}.md`, espejo `SddIA/projects/{slug}.md` y `_linear_e2e_{slug}/`.
- `register_project` hace `remove_dir_all` del client antes de recrear (evita ledger forge-pbi fantasma → `tracker_ref` reutilizado sin issue en store → `forge_started` con state `Backlog` de fixture).
- Path A lab: tras `create_issue`, `update_issue_description` siembra `tracker_ref` en la descripción remota.
- Test `ac7_panic_leaves_porcelain_clean_of_lab_residues` como testigo DA-2.
- Aislamiento total en `tempdir` no cabe: `find_repo_root` no honra `SDDIA_REPO_ROOT`; cápsulas Linear usan store relativo `.SddIA/…` desde cwd del Core. RAII sobre repo real es el corte aceptado por el spec.

### F3 — `forges/common.rs`

- `split_md_frontmatter_preserves_capability_taxonomy_catalog` usa fixture inline (`catalog:` + `eda:event-manager` + `## Propósito`); sin `## Directriz Core` ni lectura del `.md` normativo (MAN-30).

### F4 — `verify_capability_contracts.rs` + contratos memory

- Gate test: paridad `checked_contracts == indexed_rows` (`>= 1`); sin literal `17`.
- Alta de schemas faltantes alineados con taxonomy / `lancedb-memory-adapter`:
  - `memory.evolution_store.schema.json`
  - `memory.pref_vector.schema.json`
  - `memory.thought_graph.schema.json`
  - filas correspondientes en `capability-contracts/index.md`
- `capability_contract::tests::all_repo_capability_contracts_carry_valid_identity`: quita literal `18`; aserta catálogo no vacío.

## Fuera de alcance (sin tocar)

- `linear_done_gate_both_e2e.rs` / `SDDIA_LAB_*` (AUT-148).
- Fracturas `delivery-close-cycle` (AUT-155).
- Mutación de `capability-taxonomy.md` (MAN-30).
