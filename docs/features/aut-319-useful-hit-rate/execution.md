---
feature_name: aut-319-useful-hit-rate
created: "2026-12-21"
updated: "2026-12-21"
process: feature
branch_name: feat/aut-319-useful-hit-rate
persist_ref: docs/features/aut-319-useful-hit-rate
pbi_ref: AUT-319
tracker_ref: AUT-319
refinement_execution_id: "0da3f824-0616-42fa-a687-4734e3412507"
norm_ref: features-documentation-pattern
agent: tekton
phase: Ejecución
status: done
resume: true
phases_closed:
  - T0-dto-rates-anchors
  - T1-producer-anchors
  - T2-session-close-evidence
  - T3-compat-guards
  - T4-verify-ac-capsules
phases_blocked: []
execution_id: "e2adf332-a968-4713-a061-4b23ee6ec208"
baseline_sha: b912b51b
tekton_verdict: ok
---
# Ejecución — aut-319-useful-hit-rate (`AUT-319`)

## Tiempo 2 (IDE Tekton)

| Fase | Resultado |
|------|-----------|
| T0 | `injection_rate` + `InjectedAtomAnchorDto` + `SessionEvidenceIndex` + cruce/agregación fail-closed; tests `--lib` útil/ruido/abstención/histórico |
| T1 | Productor Inject rellena `injected_anchors`; abstain `[]`; DA-2; layout memory-queries intacto |
| T2 | Adapter FS evidencia + `materialize` con `aggregate_memory_samples_with_evidence`; oráculos session-close |
| T3 | Serde histórico; wire useful f64 no-null; ledger 1.1.0 sin campos memoria |
| T4 | release `-p` + seal + KA-TOR 41/41 + DCC → `oracle-green.log` |

## Oráculos (MCP gobernado)

| Oráculo | Comando | Resultado |
|---------|---------|-----------|
| Baseline git | MCP `git_status` → git-manager | OK — mods rollup/execute-process + `session_evidence_fs.rs` + docs feature |
| `--lib` rollup `memory` | `SddIA/target/release/sddia-qa run-cargo-test -p sddia-telemetry-rollup --lib memory` | 14 passed |
| `--lib` session_evidence | `… -p sddia-telemetry-rollup --lib session_evidence` | 2 passed |
| `--lib` ac_session | `… -p execute-process --lib ac_session` | 3 passed (incluye useful-hit con evidencia) |
| `--lib` mem2_05 productor | `… -p execute-process --lib mem2_05` | 3 passed |
| KA-TOR-01 | `verify-compiled-capsules --json` | OK — 41/41; `stale_count: 0`; `missing_count: 0`; `success: true` |
| Release `-p` afectados | `sddia-telemetry-rollup`, `execute-process`, `sddia-qa` | OK |
| Seal capsules | `execute-process --seal-capsules` | OK (2/2) |
| DCC post-seal | `run-dcc-pre-pr-validation-suite.sh` | OK → `oracle-green.log` |

## Criterios

| ID | Estado | Evidencia |
|----|--------|-----------|
| AC-1 | cubierto en `--lib` | `injection_rate` + deserialización histórica sin campo |
| AC-2 | cubierto en `--lib` | useful solo con cruce; sin cruce → `0.0` f64 |
| AC-3 | cubierto en `--lib` | útil / ruido / abstención distinguen tasas |
| AC-4 | cubierto en `--lib` | 9 inject + evidencia vacía → useful `0.0`; session-close sin anclas useful `0.0` |
| AC-5 | APTO | KA-TOR verde + DCC en `oracle-green.log` |

## Handoff verificación / cierre

`execution_id: e2adf332-a968-4713-a061-4b23ee6ec208`, `branch_name: feat/aut-319-useful-hit-rate`, `persist_ref: docs/features/aut-319-useful-hit-rate`, `tekton_verdict: ok`.
