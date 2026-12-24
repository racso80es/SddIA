---
feature_name: sddia-invoke
created: "2026-12-24"
updated: "2026-12-24"
process: feature
branch_name: feat/sddia-invoke
persist_ref: docs/features/sddia-invoke
pbi_ref: AUT-340
execution_id: "99f6961d-999f-48a5-aa68-36d042d3ec28"
phases_closed:
  - T0-ola0-red-oracles
  - T1-crate-workspace
  - T2-cli-inputs-nft
  - T3-dispatch-facade
  - T4-seal-ka-tor-manifest
agent: tekton
---

# Ejecución — sddia-invoke (T0..T4)

| Fase | Estado | Nota |
|------|--------|------|
| T0 | done | `oracle-red.log` |
| T1 | done | crate + `default-members` + lock |
| T2 | done | CLI, inputs, NFT-ready, unit tests |
| T3 | done | dispatch + integration `cli_contract` |
| T4 | done | build dual, sello dual `sddia-invoke`, batch witness refresh, `oracle-green.log`, `implementation.md` |

Pendiente de ciclo: `--resume-execution` (fases `execution` Argos / cierre documental). Sin `git commit` en este turno IDE.

`validacion.md`: omitido (KZ-PRM-06 — reservado a Argos).