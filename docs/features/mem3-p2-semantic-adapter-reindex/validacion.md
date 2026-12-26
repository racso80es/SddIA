---
feature_name: mem3-p2-semantic-adapter-reindex
created: "2026-12-26"
updated: "2026-12-26"
process: feature
phase: Verificación
agent: tekton
branch: feat/mem3-p2-semantic-adapter-reindex
branch_name: feat/mem3-p2-semantic-adapter-reindex
persist_ref: docs/features/mem3-p2-semantic-adapter-reindex
tracker_ref: AUT-348
pbi_ref: AUT-348
document_id: PBI-CORE-MEM3-P2-SEMANTIC-ADAPTER-REINDEX
execution_id: "78bcbec2-3fdb-4677-bcc2-51c9733cf0b3"
norm_ref: features-documentation-pattern
global: APTO
verdict: ok
approval_status: pre-argos
delivery_state: ready-for-resume-execution
pbi_archived: false
checks:
  global: APTO
  branch: APTO
  AC-1: APTO
  AC-2: APTO
  AC-3: APTO
  AC-4: APTO
  AC-5: APTO
  P7_IO: APTO
  P7_EXECUTE_PROCESS: APTO
  KA_TOR_01: APTO
  DOC_ORACLE_RED: APTO
  DOC_ORACLE_GREEN: APTO
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  DOC_PLAN_PHASES: APTO
non_blocking_findings: []
oracle_evidence:
  oracle_red_log: docs/features/mem3-p2-semantic-adapter-reindex/oracle-red.log
  oracle_green_log: docs/features/mem3-p2-semantic-adapter-reindex/oracle-green.log
  ac5_lib_tests: "47 passed; 0 failed (6 -p, RUSTFLAGS=-Dwarnings)"
  ka_tor_01: "binary_count==crate_count; stale_count=0; missing_count=0; success=true"
result:
  status: pre-argos-tekton
  note: "Listo para --resume-execution; Argos debe revalidar en fase verification"
---

# Validación — mem3-p2-semantic-adapter-reindex (Tekton, pre-resume)

AC-1: APTO — `gemini-http-embed` pasa `embedding_contract_suite` con mock lab (tests `--lib`).

AC-2: APTO — clave inyectable / `std::env::var`; helper B1 en satélite; sin deps prohibidas en `Cargo.toml` del crate HTTP.

AC-3: APTO — guardia `ModelMismatch`/`DimensionMismatch`; sin `LocalHashingEmbedder` productivo en repos/satélite.

AC-4: APTO — tests `reindex` en satélite (`dry_run`, idempotencia, `all`/`skipped`).

AC-5: APTO — comando AC-5 de `spec.md` verde; `SddIA/sddia-io/` sin diff.

P7: APTO — `execute-process` sin diff; núcleo sin HTTP nuevo en `sddia-qa` / `sddia-core` / `sddia-core-memory` (salvo `guard.rs` puro).

KA_TOR_01: APTO — invariante `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` tras rebuild selectivo de bins stale y sellado dual.