---



feature_name: sddia-audit-kit-genome-cerbero-r2
process: feature
created: "2026-12-30T22:00:00+00:00"
branch_name: feat/sddia-audit-kit-genome-cerbero-r2
persist_ref: docs/features/sddia-audit-kit-genome-cerbero-r2
pbi_ref: AUT-357
execution_id: "d5d5bbb2-f91d-49c5-9bb4-b274e319e322"
---
# Implementación

R1: genoma acciones v1.0.1; `phase_invocation_stdio`; stop_after/resume; manifest `actions`; evolution `1cc58244`.

R2 (BF-1R…BF-4R): `input_semantics` en `system-deep-audit` / `wave-zero-probe` + evaluador genérico `validate_semantic_from_process_def` (0 literales proceso en `resolver.rs`); Cerbero `GRANULAR_TOOL_TABLE` + fix `resolve_policies_for_tool_invoke` (contexto proceso con solo `allowed_ops`); `read_only_phase_guard` fail-closed baseline, solo `workspace_path` (sin `.SddIA/audits/`); evolution r2 + `gate-evolution --range`.

NB-1: `as_of` 1970 en proceso sin cambio. NB-2: diff pre-dirty read_only no implementado. NB-3: `P7_EXECUTE_PROCESS_LINE_BUDGET_OLA0=108420`. NB-4: conteos en `oracle-green.log` vía `sddia-qa run-cargo-test`.

`validacion.md` no editado manualmente (KZ-PRM-06).