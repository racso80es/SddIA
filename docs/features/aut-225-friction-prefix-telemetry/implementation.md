---
feature_name: aut-225-friction-prefix-telemetry
created: "2026-12-12"
process: feature
branch_name: feat/aut-225-friction-prefix-telemetry
persist_ref: docs/features/aut-225-friction-prefix-telemetry
tracker_ref: AUT-225
execution_id: "083b95e8-e467-4fb3-bb4b-03cadf3121d6"
agent: tekton
---

# Implementation — AUT-225

| Área | Cambio |
|------|--------|
| `execution_telemetry_contracts.rs` | Prefijos AUT-225 + `DirtyWorktreeUnclosed`, `ReviewVerdictContractInvalid` |
| `sddia.process.execution-telemetry.schema.json` | Enum ampliado |
| `pareto.rs` | `aut225_rollup_20261211_friction_pareto_zero_unclassified` |