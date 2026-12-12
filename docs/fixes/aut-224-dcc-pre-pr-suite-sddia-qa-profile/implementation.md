---
feature_name: aut-224-dcc-pre-pr-suite-sddia-qa-profile
created: "2026-12-12"
process: bug-fix
phase: execution
branch_name: fix/aut-224-dcc-pre-pr-suite-sddia-qa-profile
persist_ref: docs/fixes/aut-224-dcc-pre-pr-suite-sddia-qa-profile
tracker_ref: AUT-224
execution_id: "9a341cec-d878-43f2-af6e-e0ec740fd276"
agent: tekton
---

# Implementation — AUT-224

## H1 — `hook_common.sh`

- `_sddia_qa_candidate_paths`: lee `compiled_capsules.native_root` y `profiles` desde `cumulo.paths.json`.
- `resolve_sddia_qa`: primer ELF nativo en orden de perfiles; revoca comparación `mtime`.

## H2 — `run-dcc-pre-pr-validation-suite.sh`

- `source` de `hook_common.sh`; `resolve_sddia_qa` + fallback `cargo build --release -p sddia-qa`.
- `CARGO_TARGET_DIR` fijado a `SddIA/target`.

## H3 — Tests

- `test-merge-thermo-02-net-prune.sh`: segunda aserción exige `release` aunque `debug` sea más nuevo.
- `delivery_close.rs` test CA-12: preferencia `release/sddia-qa` sobre `debug`.