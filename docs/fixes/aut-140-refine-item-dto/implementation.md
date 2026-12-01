---
feature_name: aut-140-refine-item-dto
created: "2026-12-01"
process: bug-fix
phase: execution
branch_name: fix/aut-140-refine-item-dto
persist_ref: docs/fixes/aut-140-refine-item-dto
tracker_ref: AUT-140
document_id: PBI-e2759c60
uuid: 5bcab29f-36bd-45c0-9b65-9faff5f42fe5
execution_id: "e1630dfd-421d-4755-813c-601bf9570256"
agent: tekton
status: implemented
---

# Implementation — AUT-140

## Resumen

Separación juicio vs serialización en `refine-item`: Mayeuta emite `RefineOutputDto` JSON; el handler construye `RefineInputDto` con `locked_evidence` inmutable, materializa el Markdown y aplica el gate `EVIDENCE_EROSION_DETECTED` antes del sellado.

## Cambios por fase

### H0 — MAN-57

Confirmado: `SddIA/contracts/`, `directories.contracts`, `sddia-io` schemars, `verify-contracts-parity`.

### H1 — Contratos

- `SddIA/contracts/sddia.agent.refine-input.schema.json`
- `SddIA/contracts/sddia.agent.refine-output.schema.json`
- DTOs en `SddIA/sddia-io/src/contracts.rs` (`RefineInputDto`, `RefineOutputDto`, `LockedEvidenceDto`)
- Validación/emisión en `validate.rs`; catálogo `ola0_schema_catalog`; `verify_contracts_parity.rs`; `contracts-contract.md`
- Output **sin** propiedad writable `locked_evidence` (`CONTRACT_FORBIDDEN_FIELD`)

### H2 — Gate erosión (`dor.rs`)

- `extract_locked_evidence` (rutas `SddIA/…`, `L…`/`l.NNN`, SHAs, símbolos backtick, `AUT-*`/`MAN-*`)
- `assert_evidence_preserved` → `EVIDENCE_EROSION_DETECTED`
- `materialize_refined_body` + bloque `## Evidencia técnica (locked)`
- Tests `aut140_t136_*`, `aut140_t137_*`, `aut140_t146_*`

### H3 — Tubería (`run.rs`)

- Fase 1: escribe `refine_input.json`; state con `item_type`, `dor_sections`, `refine_input_path`, `dor_profile`
- Post-Mayeuta: lee `refine_output.json`, materializa `item.refined.md` (derivado handler)
- Gate erosión antes de `wants_refined` / seal; envelope `blocked` + `friction_id` sin sellar refined

### H4 — Prompt / contrato agente

- `kalma2-agent-runtime-cursor.py`: brief + handoff → JSON DTO; prohíbe reescritura libre MD / refs nuevas
- `SddIA/agents/mayeuta.md` §3.2 / §4 alineados a DTO (`hash_signature` sin reforge)

## Fuera de alcance tocado

Ninguno deliberado. AUT-139 conservado (tests verdes).
