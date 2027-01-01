---
feature_name: aut-382
created: "2027-01-01"
process: bug-fix
phase: design
agent: dedalo
branch_name: fix/aut-382-close-objectives-on-validacion-apto
persist_ref: docs/fixes/aut-382
pbi_ref: AUT-382
tracker_ref: AUT-382
execution_id: "698fbe99-6043-4ead-b7c6-b9c57688bce0"
phases: [L0, L1, L2, L3, L4]
---

# Plan — AUT-382

Orden estricto: **L0 → L1 → L2 → L3 → L4**. Ola 0 captura rojo **antes** de mutar producto. Contrato: `docs/fixes/aut-382/spec.md`.

| Fase | Nombre | Intent | Delegates | Estado |
|------|--------|--------|-----------|--------|
| L0 | Ola 0 oráculo rojo | Añadir tests `aut382_*` que fallen en HEAD; volcar `oracle-red.log`; reejecutar baseline de diseño | tekton | done |
| L1 | Endurecer close | Guard `global==Apto`; `NoApto` → `Ok(0)` sin mutar; lectura fail-closed de objectives/validacion | tekton | done |
| L2 | Auto-invoke productores V2 | Tras `write_pair` de validacion en `materialize_agent_slot_epoch_aware` y `write_validacion_v2`, invocar close y propagar `Err` | tekton | done |
| L3 | Tests `--lib` AC-5 | Cubrir cierre APTO, `NO_APTO`, idempotencia, objectives ausente, V1 no-op; regresión helper existente | tekton | done |
| L4 | Higiene P7 / KA-TOR-01 | `--lib` verde; P7; recompilar dependientes; `verify-compiled-capsules`; persist `implementation.md` + `execution.md` + `oracle-green.log` | tekton | done |