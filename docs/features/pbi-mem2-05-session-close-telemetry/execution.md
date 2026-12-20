---
feature_name: pbi-mem2-05-session-close-telemetry
created: "2026-12-20"
updated: "2026-12-20"
process: feature
branch_name: feat/pbi-mem2-05-session-close-telemetry
persist_ref: docs/features/pbi-mem2-05-session-close-telemetry
pbi_ref: AUT-308
tracker_ref: AUT-308
document_id: PBI-MEM2-05
execution_id: "37094da9-4201-4e11-841c-00116c44ba00"
refinement_execution_id: "d707e3a2-c697-4d38-ab84-7c884e7b885d"
norm_ref: features-documentation-pattern
agent: tekton
phase: Ejecución
status: ready-for-resume
resume: true
phases_closed:
  - T0-memory-usage-dto
  - T1-sample-channel-producer
  - T2-session-close-aggregate
  - T3-ledger-domain-blind-guards
  - T4-verify-ac-capsules
---

# Ejecución — pbi-mem2-05-session-close-telemetry (`AUT-308`)

## Tiempo 2 (IDE Tekton)

| Fase | Resultado |
|------|-----------|
| T0 | DTO `SessionMemoryUsage` + health + sample; campo hermano en envelope; tests serde/agregación |
| T1 | Writer FS `memory-queries/`; instrumentación `bounded_agent_memory` (duración/tokens/outcome/handshake); skip Tekton sin muestra |
| T2 | `materialize_telemetry_session_rollup` rellena `memory_usage`; test `ac_session_memory_usage_block_present` |
| T3 | Guards AC-2/AC-3/AC-4 en `sddia-io` + `ledger_fs` + rollup |
| T4 | Oráculos MCP `run_check`/`git_status`; KA-TOR igualdad binarios/crates; DCC en `oracle-green.log` |

## Oráculos (MCP gobernado)

| Oráculo | Comando | Resultado |
|---------|---------|-----------|
| Baseline git | MCP `git_status` → git-manager | OK — cambios en rollup / execute-process / sddia-io + docs feature |
| `--lib` rollup `memory` | `SddIA/target/release/sddia-qa run-cargo-test -p sddia-telemetry-rollup --lib memory` | 9 passed |
| `--lib` execute-process `mem2_05` | `… -p execute-process --lib mem2_05` | 3 passed |
| `--lib` AC-1 session | `… -p execute-process --lib ac_session_memory_usage` | 1 passed |
| `--lib` sddia-io `mem2_05` | `… -p sddia-io --lib mem2_05` | 2 passed |
| Regresión envelope | `… -p sddia-telemetry-rollup --lib aut248` | 6 passed |
| KA-TOR-01 | `… verify-compiled-capsules --json` | `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` |
| DCC | evidencia `oracle-green.log` | verde (suite pre-PR) |

## Criterios

| ID | Evidencia |
|----|-----------|
| AC-1 | `ac_session_memory_usage_block_present` + agregación con pilares hit_rate/tokens/duration/abstención/health |
| AC-2 | `mem2_05_ac2_execution_dto_denies_memory_fields` |
| AC-3 | `mem2_05_ac3_historical_ledger_loads_without_memory_fields` |
| AC-4 | guards sddia-io + tipos solo en rollup |
| AC-5 | verify-compiled-capsules igualdad + stale/missing 0 + success |

## Handoff `--resume-execution`

`execution_id: 37094da9-4201-4e11-841c-00116c44ba00`, `branch_name: feat/pbi-mem2-05-session-close-telemetry`, `persist_ref: docs/features/pbi-mem2-05-session-close-telemetry`, `item_ref: AUT-308`, `tracker_ref: AUT-308`, `feature_name: pbi-mem2-05-session-close-telemetry`.
