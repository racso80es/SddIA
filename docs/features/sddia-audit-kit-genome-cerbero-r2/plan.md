---


feature_name: sddia-audit-kit-genome-cerbero-r2
process: feature
created: "2026-12-30T22:00:00+00:00"
branch_name: feat/sddia-audit-kit-genome-cerbero-r2
persist_ref: docs/features/sddia-audit-kit-genome-cerbero-r2
pbi_ref: AUT-357
phases:
  - id: genome
    status: done
  - id: cerbero
    status: done
  - id: runtime
    status: done
  - id: verify
    status: done
execution_id: "d5d5bbb2-f91d-49c5-9bb4-b274e319e322"
---
# Plan — AUT-357

| Fase | Entrega |
|------|---------|
| genome | entity-manager: 3 acciones + 2 procesos |
| cerbero | `cerbero_di_rbac` + `invoke_capability` |
| runtime | `phase_invocation_stdio`, Cerbero en `try_invoke_delegates`, `read_only` |
| verify | tests `--lib`, gates sddia-qa, cold test fases 1/3 |