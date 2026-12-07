---
feature_name: aut-170-telemetry-session-close-cli
created: 2026-12-07
process: feature
branch: feat/aut-170-telemetry-session-close-cli
persist_ref: docs/features/aut-170-telemetry-session-close-cli
tracker_ref: AUT-170
document_id: PBI-CORE-TELEMETRY-SESSION-CLOSE-CLI
execution_id: 3bc380f6-314d-4c1a-902e-df67bbcbbc9e
global: APTO
pbi_archived: false
agent: argos
validated_base_sha: 08eccbc9ba6c2a0650f76b5a5adba16bc4e26715
validated_head_sha: af4156f1de84b02c599d7b448cfe5ec8c2e0f723
validated_tree_sha: 04fa5388a23203f8c0c7e606093e4b2ea27217e7
diff_digest: sha256:765344acb31ec11a8adeed693b075aa3df14c3cc1779adf07799b659c29942e7
---

# Validación — AUT-170

## Veredicto

**global: APTO**

## Checks

| Check | Estado | Evidencia |
|-------|--------|-----------|
| AC-1 CLI Session_Closed | APTO | `telemetry-session-close` emite + enruta; rollup bajo `.SddIA/telemetry/rollups/` (paridad handler AUT-165) |
| AC-2 Idempotencia | APTO | `execute-process` test `ac_session_writes_daily_rollup` |
| AC-3 tracker-ref | APTO | Subcomando `telemetry-rollup` existente AUT-164/165 |
| AC-4 DA-2 | APTO | Escrituras vía handlers telemetría; QA solo composition root |
| KA-TOR-01 | APTO | `verify-compiled-capsules`: stale 0 |
| F3_TECH_GATE | APTO | `run-cargo-test` session_window + ac_session ok |

## git_changes

Rama `feat/aut-170-telemetry-session-close-cli` — genoma `sddia-qa`, `sddia-telemetry-rollup`, docs `persist_ref`.