---
feature_name: aut-243-execute-process-lib-test-isolation
created: "2026-12-14"
process: bug-fix
phase: execution
branch_name: fix/aut-243-execute-process-lib-test-isolation
persist_ref: docs/fixes/aut-243-execute-process-lib-test-isolation
tracker_ref: AUT-243
document_id: PBI-CORE-EXECUTE-PROCESS-LIB-TEST-ISOLATION
execution_id: "cdd6b078-4e43-44a4-af0a-b55ef7c16b9d"
agent: tekton
---

# Implementation — AUT-243

## T1 — anclar `try_persist_execution_report` (AC-1)

- Firma: `try_persist_execution_report(repo, …)`; relativo → `repo.join(ws)`; absoluto intacto.
- Llamadores: `executor.rs` (fracture + cierre genérico), `residual_runner.rs`.
- Vacuna: `relative_workspace_anchors_to_repo_not_cwd` + `aut233_tel_1_*` assert report bajo TempDir/repo.

## T2 — TempDir telemetría + domain_mutation (AC-2/AC-4)

- `telemetry_reactive`: `telemetry_fs_lab()` (cumulo + `.SddIA/telemetry/*` aislado).
- `domain_mutation::emit_domain_mutation_create_writes_pending`: TempDir + symlink `SddIA/events` + assert SSOT Core inalterado.

## T3 — guards env / e2e / lifecycle (AC-3/AC-5/AC-6)

- `eda_port::test_lab`: `LabOutboundEnvGuard`, `isolated_repo_with_sddia_symlink()`.
- `linear_direct_cycle_e2e::with_lab`: TempDir + symlink RO `SddIA` + `LabEnvGuard` + slugs UUID.
- Anti-fuga symlink: escrituras lab solo bajo `.SddIA/` y `_linear_e2e_*` del TempDir; sin writes bajo `SddIA/` enlazado.
- `tracker_lifecycle_port::same_verb_input_on_file_and_linear`: isolated + guards.
- Mutadores serializados: `tracker_stamp`, `tracker_sync_replay`, `materialize_fracture_pbi`, `done_gate`, `notify_humanized_pr_merged`, `aiua_stimulus`, `forge_pbi`.

## T4 — verify

Oráculos y sellado documentados en `execution.md` T4.