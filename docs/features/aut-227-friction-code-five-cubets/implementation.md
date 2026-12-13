---
feature_name: aut-227-friction-code-five-cubets
created: "2026-12-13"
process: feature
branch_name: feat/aut-227-friction-code-five-cubets
persist_ref: docs/features/aut-227-friction-code-five-cubets
document_id: PBI-CORE-FRICTION-CODE-FIVE-CUBETS
tracker_ref: AUT-227
execution_id: "b6b0a915-e365-45a7-b408-0f9aefc7285f"
agent: tekton
---

# Implementation — AUT-227

| Área | Cambio |
|------|--------|
| `execution_telemetry_contracts.rs` | Enum `ValidacionMdAbsent`, `CerberoRbacDenied`; matchers AUT-227 + test `aut227_five_friction_cubets_and_precedence` |
| `sddia.process.execution-telemetry.schema.json` | `VALIDACION_MD_ABSENT`, `CERBERO_RBAC_DENIED` |