---
process: bug-fix
tracker_ref: AUT-384
pbi_ref: AUT-384
execution_id: "095eec21-868f-4aaa-a382-e07e33fb571d"
branch_name: fix/aut-384
persist_ref: docs/fixes/aut-384
agent: tekton
---

# Implementación — AUT-384

## Cambios de producto

**Archivo:** `SddIA/sddia-io/src/execution_telemetry_contracts.rs`

1. **`map_friction_code` (L1):** igualdades exactas tras `trim` hacia variantes existentes (sin nuevas entradas en `FrictionCodeDto`):
   - `Plan v2 con fases abiertas` → `AptoCoherenceOpenPhases`
   - `APTO v2 con criterios o checks abiertos` → `DocCoherence`
   - Tres literales de integridad del rollup `2027-01-01` (`plan`/`objectives`/`execution` + `StateIntegrityMismatch`/`NarrativeIntegrityMismatch`) → `DocCoherence`
   - `global no apto se exige apto` y `global no apto; se exige apto` → `DocCoherence` (forma rollup normalizada vs SSOT del sello v2)

2. **Tests `--lib` `aut384_*` (L0/L2):** cinco tests cubriendo los seis raw del rollup, padding, rechazo de affixes, forma con `;`, y ABI `SCHEMA_VERSION` 1.1.0 + `deny_unknown_fields` en `FrictionCodeEntryDto`.

## Sin cambios (spec D6/D7)

- `FrictionCodeDto`, DTOs de telemetría, `SCHEMA_VERSION` (`1.1.0`)
- `SddIA/contracts/sddia.process.execution-telemetry.schema.json`
- `sddia-core/`, `execute-process`, gates Persistencia v2, rollup

## Evidencia Ola 0

`docs/fixes/aut-384/oracle-red.log` — 3 fallos esperados antes de L1 (`Unclassified` en literales Persistencia v2).
