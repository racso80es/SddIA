---

feature_name: sddia-audit-kit-genome-cerbero-r2
process: feature
created: "2026-12-30T22:00:00+00:00"
branch_name: feat/sddia-audit-kit-genome-cerbero-r2
persist_ref: docs/features/sddia-audit-kit-genome-cerbero-r2
pbi_ref: AUT-357
execution_id: "fa30c670-6a24-49b4-83a2-414d2d998792"
---
# Implementación

Genoma: `entity-manager` update en 3 acciones (inputs/outputs v1.0.1); evolution `1cc58244-aa61-473a-99cd-a61fc4dfccf5`.

Motor: `phase_invocation_stdio` recursivo; `resolver` profile/axes + DEFAULTABLE stop_after; `read_only_phase_guard` vía git-manager + delta porcelana; `residual_runner` stop_after/resume + guarda read_only; Cerbero `target_executor_rbac` + tests seal/op vacía; `sddia-invoke` `process_name: None`; `capabilities-manifest` proyección `actions`.

Evidencia: `oracle-green.log` (cargo --lib, cold F1+F3, gates). `validacion.md` sin edición manual.