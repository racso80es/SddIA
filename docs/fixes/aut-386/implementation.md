---
feature_name: aut-386
process: bug-fix
phase: execution
agent: tekton
branch_name: fix/aut-386
persist_ref: docs/fixes/aut-386
pbi_ref: AUT-386
tracker_ref: AUT-386
execution_id: "f633d27f-f692-4363-a834-05055114b963"
status: verified_reentry
---

# Implementación — AUT-386

Reentrada: el commit de producto `89dd4df3` (`fix(sddia-io): priorizar friction_id y clasificar plan NarrativeIntegrityMismatch`) ya materializa L1–L4. Esta ejecución **no** duplica el diff; verifica contrato y oráculos.

## L1 — `CODE_KEYS` (`execution_telemetry_build.rs`)

`friction_id` es la primera clave en `CODE_KEYS`. `extract_raw_codes` + `project_phase_telemetry` usan `raw_codes.first()` de modo que el id estructurado gana frente a la prosa `message` en fase `blocked`.

## L2 — Mapper `DocCoherence` (`execution_telemetry_contracts.rs`)

Tras `trim`, igualdades exactas (junto a ramas AUT-384):

- `apto_coherence_v2_narrative_integrity` → `DocCoherence`
- `plan: NarrativeIntegrityMismatch: narrative integrity mismatch: narrative_sha256` → `DocCoherence`

Se conservan prefijo `apto_coherence` e invariantes AUT-384.

## L3 — Clippy + aut383

- `strip_initial_bullet`: prefijos `- `, `* `, `> ` vía `strip_prefix` (sin `starts_with` + slicing).
- `aut383_ppr_attestation_order.rs`: sin binding unused; aserciones intactas.

## L4 — Tests `aut386_*` (`--lib` sddia-io)

| Test | Rol |
|------|-----|
| `aut386_structured_friction_id_before_blocked_message_prose` | AC-1 prioridad `friction_id` |
| `aut386_blocked_message_narrative_integrity_fallback_when_no_friction_id` | fallback Display plan |
| `aut386_apto_coherence_v2_narrative_integrity_friction_id_maps_doc_coherence` | mapper id v2 |

## Superficies de producto (commit previo)

| Ruta |
|------|
| `SddIA/sddia-io/src/execution_telemetry_build.rs` |
| `SddIA/sddia-io/src/execution_telemetry_contracts.rs` |
| `SddIA/engine/execute-process/tests/aut383_ppr_attestation_order.rs` |

## Fuera de alcance respetado

`execute-process/src/` (0 LOC), schema telemetry 1.1.0, `FrictionCodeDto`, rollup `2027-01-02.json`, `docs/todos/**`.

## PBI

Fichero local `AUT-386` ausente; canal `.SddIA/state/tracker-outbound/AUT-386.jsonl` (refine-item + bug-fix). SSOT operativa: `objectives.md` / `spec.md`.
