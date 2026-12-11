---
feature_name: aut-209-telemetry-daily-rollup-enrichment
created: "2026-12-11"
process: feature
phase: Verificación
agent: argos
branch: feat/aut-209-telemetry-daily-rollup-enrichment
branch_name: feat/aut-209-telemetry-daily-rollup-enrichment
persist_ref: docs/features/aut-209-telemetry-daily-rollup-enrichment
tracker_provider: linear
tracker_ref: AUT-209
document_id: PBI-CORE-TELEMETRY-DAILY-ROLLUP-ENRICHMENT
execution_id: "c84246f3-17d8-4f64-8186-4819413af711"
global: APTO
verdict: ok
delivery_state: ready-for-dcc
pbi_archived: false
git_manager_invoked: true
phases_closed:
  - workspace_init
  - stabilization
  - design
  - execution
  - verification
  - doc_closure
  - delivery_close
checks:
  global: APTO
  branch: APTO
  git_changes: APTO
  AC-WINDOW-ENRICH: APTO
  AC-FRICTION: APTO
  AC-SCHEMA: APTO
  AC-TEST: APTO
  AC-REGRESSION: APTO
  KA_TOR_01: APTO
oracle_evidence:
  oracle_green_log: docs/features/aut-209-telemetry-daily-rollup-enrichment/oracle-green.log
blocking_findings: []
non_blocking_findings: []
---

# Validación — AUT-209

**Global: APTO**

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-WINDOW-ENRICH | APTO | `WindowRollupReportDto`: `duration_ms_total`, `rework_*`, `blocked_phases`, `by_tracker_ref` |
| AC-FRICTION | APTO | `map_friction_code` + `pareto` normalize; `aut209_friction_corpus_typed` |
| AC-SCHEMA | APTO | `DOC_COHERENCE`, `PRE_PR_SUITE_FAIL` en schema JSON |
| AC-TEST | APTO | `cargo test -p sddia-io -p sddia-telemetry-rollup -p sddia-qa aut209` — 4 passed |
| AC-REGRESSION | APTO | `cargo test -p execute-process ac_session_writes_daily_rollup` — ok |
| KA_TOR_01 | APTO | `verify-compiled-capsules`: 41/41, `stale_count: 0` |