---
feature_name: telemetry-execution-ro-ledger-query
created: "2026-12-30"
process: feature
branch: feat/aut-360-telemetry-execution-ro-ledger-query
branch_name: feat/aut-360-telemetry-execution-ro-ledger-query
persist_ref: docs/features/telemetry-execution-ro-ledger-query
tracker_ref: AUT-360
document_id: PBI-CORE-TELEMETRY-EXECUTION-RO-LEDGER-QUERY
execution_id: d11f508d-3866-4085-b328-c6beceef0f72
global: APTO
verdict: ok
delivery_state: ready-for-dcc
pbi_archived: false
phases_closed:
  - workspace_init
  - stabilization
  - design
  - execution
  - verification
  - doc_closure
checks:
  global: APTO
  branch: APTO
  git_changes: APTO
  AC-1: APTO
  AC-2: APTO
  AC-3: APTO
  AC-4: APTO
  AC-5: APTO
blocking_findings: []
non_blocking_findings:
  - "relay: stabilization/design via refined-item; no segundo agente en host"
git_changes:
  branch: feat/aut-360-telemetry-execution-ro-ledger-query
  base: main
  paths:
    - SddIA/tools/sddia-qa/src/telemetry_execution.rs
    - SddIA/tools/sddia-qa/src/capabilities_manifest.rs
    - SddIA/tools/sddia-qa/src/lib.rs
    - SddIA/tools/sddia-qa/src/main.rs
    - docs/features/telemetry-execution-ro-ledger-query/
    - docs/audits/AUT-360.md
---

# Validación — AUT-360

**Global: APTO**

## Criterios de aceptación

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-1 | APTO | `oracle-green.log` smoke `telemetry-execution`; histórico `llm_usage` solo `source` |
| AC-2 | APTO | F5 `qa_commands` 50; flags `--json`, `--execution-id`, `--date`; `verify-capability-contracts` `ok: true` |
| AC-3 | APTO | Diff acotado a `SddIA/tools/sddia-qa/`; `0 B` en `sddia-io` / handlers |
| AC-4 | APTO | `cargo test -p sddia-qa --lib` 180 passed (`RUSTFLAGS=-Dwarnings`) |
| AC-5 | APTO | `verify-compiled-capsules` 42/42, `stale_count: 0` |