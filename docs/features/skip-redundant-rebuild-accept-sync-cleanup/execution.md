---
feature_name: skip-redundant-rebuild-accept-sync-cleanup
created: "2026-12-21"
updated: "2026-12-21"
process: feature
branch_name: feat/skip-redundant-rebuild-accept-sync-cleanup
persist_ref: docs/features/skip-redundant-rebuild-accept-sync-cleanup
pbi_ref: AUT-311
document_id: AUT-311
execution_id: "1daebd12-d4b0-4a53-9683-bc321919bc4e"
norm_ref: features-documentation-pattern
agent: tekton
phase: Ejecución
verdict: ready_for_doc_closure
status: executed
phases_closed:
  - T0-freshness-classifier
  - T1-wire-maybe-recycle
  - T2-telemetry-schema
  - T3-lib-oracles
  - T4-verify-ac-capsules
phases_open: []
---

# Ejecución — skip-redundant-rebuild-accept-sync-cleanup

| Fase | Estado | Nota |
|------|--------|------|
| T0-freshness-classifier | done | `TargetFreshness`, classify/partition KA-TOR-01 |
| T1-wire-maybe-recycle | done | All-fresh skip; rebuild narrowing; daemon sobre `plan.targets` |
| T2-telemetry-schema | done | `ka_tor_01_targets_fresh`, `freshness_gate`, conteos |
| T3-lib-oracles | done | AC-1…5 `--lib`; Ola 0 anclado |
| T4-verify-ac-capsules | done | release selectivo, seal, KA-TOR-01, DCC — `oracle-green.log` |

## Oráculo rojo Ola 0 (T3.0)

- **Hueco pre-forja:** `maybe_recycle_after_merge` invocaba `cargo build --release` sobre todo `plan.targets` sin clasificar frescura ELF/witness/digest.
- **Cierre:** tests `aut311_ola0_*` y `recycle_plan_with_freshness` con `RecordingBuildRunner`.

## Oráculos

| Oráculo | Resultado |
|---------|-----------|
| `RUSTFLAGS=-Dwarnings cargo check --lib -p execute-process` | ok |
| `cargo test --lib -p execute-process` | ok — 1364 passed |
| Release `-p execute-process` + `-p sddia-qa` | ok |
| `execute-process --seal-capsules` (`execute-process`, `sddia-qa`) | ok — `count_ok: 2` |
| `verify-compiled-capsules --json` | ok — 41/41, `stale_count: 0`, `success: true` |
| `run-dcc-pre-pr-validation-suite.sh` | ok |
| Integration `dlt_telemetry` (2 tests) | regresión ajena — `memory-evolution-ingest` subscriber failed |

## AC

| ID | Estado |
|----|--------|
| AC-1 | APTO |
| AC-2 | APTO |
| AC-3 | APTO |
| AC-4 | APTO |
| AC-5 | APTO |
| AC-6 | APTO — release + seal + KA-TOR-01 + DCC |

## Veredicto

**ready_for_doc_closure** — forja AC-1…6 verificada en host IDE; reanudar `feature` con `execution_id` `1daebd12-d4b0-4a53-9683-bc321919bc4e`.