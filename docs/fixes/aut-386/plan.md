---
feature_name: aut-386
created: "2027-01-02"
process: bug-fix
phase: design
agent: dedalo
branch_name: fix/aut-386
persist_ref: docs/fixes/aut-386
pbi_ref: AUT-386
tracker_ref: AUT-386
execution_id: "f633d27f-f692-4363-a834-05055114b963"
phases: [L0, L1, L2, L3, L4, L5]
---

# Plan — AUT-386

Orden estricto: **L0 → L1 → L2 → L3 → L4 → L5**. Contrato: `docs/fixes/aut-386/spec.md`.

Reentrada: HEAD live = `89dd4df3` ya contiene el commit de producto. Si los tests `aut386_*` pasan, L0 **no inventa rojo** y L1–L3 no reescriben producto. Prohibido tratar `oracle-green.log` preexistente como cierre de este `execution_id`.

| Fase | Nombre | Intent | Delegates | Estado |
|------|--------|--------|-----------|--------|
| L0 | Ola 0 oráculo | Si HEAD aún no tiene `aut386_*`, añadir tests que fallen y volcar `oracle-red.log`. Si HEAD ya cumple, registrar baseline live verde; prohibido inventar rojo | tekton | pending |
| L1 | `friction_id` en `CODE_KEYS` | Primera clave `friction_id` en `execution_telemetry_build.rs`; el id estructurado gana a la prosa `blocked` | tekton | pending |
| L2 | Mapper DocCoherence | Igualdades exactas `apto_coherence_v2_narrative_integrity` y `plan: NarrativeIntegrityMismatch: narrative integrity mismatch: narrative_sha256` → `DocCoherence`; conservar AUT-384 y prefijo `apto_coherence` | tekton | pending |
| L3 | Clippy + unused aut383 | `strip_prefix` en `strip_initial_bullet`; eliminar unused en `aut383_ppr_attestation_order.rs`; `0` LOC en `execute-process/src/` | tekton | pending |
| L4 | Tests AC-1..AC-3 | `--lib aut386_*`: prioridad `friction_id`, fallback textual NarrativeIntegrityMismatch, mapper del id v2; regresión `aut384_*` / `aut365_*` | tekton | pending |
| L5 | Higiene P7 / KA-TOR-01 | Suites verdes; aut383 8 passed; P7; recompilar dependientes; `verify-compiled-capsules`; persist `implementation.md` + `execution.md` + `oracle-green.log` de este `execution_id` | tekton | pending |

## Oráculos por fase

| Fase | Oráculo |
|------|---------|
| L0 | `sddia-qa run-cargo-test --json -- -p sddia-io --lib aut386` (rojo solo si HEAD aún no cumple; si ya pasa, no inventar rojo) |
| L1 | `--lib aut386_structured_friction_id_before_blocked_message_prose` |
| L2 | `--lib aut386_apto_coherence_v2_narrative_integrity_friction_id_maps_doc_coherence` + `aut386_blocked_message_narrative_integrity_fallback_when_no_friction_id` |
| L3 | Inspección `strip_initial_bullet` + `--lib aut365_normalize_prose_strips_markdown_and_bullets` + `run-cargo-test --json -- -p execute-process aut383` |
| L4 | `--lib aut386` (3 tests) + `sddia-io --lib` completo |
| L5 | `aut354_ac3_p7_line_budget`; `verify-contracts-parity --json`; `verify-compiled-capsules --json` (`stale_count: 0`, `success: true`) |

## Superficies

- `SddIA/sddia-io/src/execution_telemetry_build.rs`
- `SddIA/sddia-io/src/execution_telemetry_contracts.rs`
- `SddIA/engine/execute-process/tests/aut383_ppr_attestation_order.rs`
- `0` en `SddIA/engine/execute-process/src/`

## Delegación

Todas las fases delegan en `agent:tekton`. Git de producto solo `skill:git-manager`. KM: `0` writes `docs/todos/**`.
