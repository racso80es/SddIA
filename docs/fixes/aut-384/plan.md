---
feature_name: aut-384
created: "2027-01-02"
process: bug-fix
phase: design
agent: dedalo
branch_name: fix/aut-384
persist_ref: docs/fixes/aut-384
pbi_ref: AUT-384
tracker_ref: AUT-384
execution_id: "095eec21-868f-4aaa-a382-e07e33fb571d"
phases: [L0, L1, L2, L3]
---

# Plan — AUT-384

Orden estricto: **L0 → L1 → L2 → L3**. Ola 0 captura rojo **antes** de mutar `map_friction_code`. Contrato: `docs/fixes/aut-384/spec.md`.

| Fase | Nombre | Intent | Delegates | Estado |
|------|--------|--------|-----------|--------|
| L0 | Ola 0 oráculo rojo | Añadir tests `aut384_*` en `sddia-io` `--lib` que fallen en HEAD (seis literales → `Unclassified`); volcar `oracle-red.log`; reejecutar baseline de diseño | tekton | pending |
| L1 | Ramas exactas en `map_friction_code` | Clasificar los seis raw del rollup y la forma SSOT `global no apto; se exige apto` hacia `AptoCoherenceOpenPhases` / `DocCoherence`; cero variantes nuevas | tekton | pending |
| L2 | Tests `--lib` AC-1..AC-3 | Seis literales clasificados; padding; affixes → `Unclassified`; `SCHEMA_VERSION` 1.1.0 y DTOs intactos | tekton | pending |
| L3 | Higiene P7 / KA-TOR-01 | Suite `sddia-io --lib` verde; `verify-contracts-parity`; P7; recompilar consumidores stale de `sddia-io`; `verify-compiled-capsules`; persist `implementation.md` + `execution.md` + `oracle-green.log` | tekton | pending |
