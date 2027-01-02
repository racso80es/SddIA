---
feature_name: aut-386
created: "2027-01-02"
process: bug-fix
branch_name: fix/aut-386
persist_ref: docs/fixes/aut-386
pbi_ref: AUT-386
execution_id: "f633d27f-f692-4363-a834-05055114b963"
---

# Objetivos — aut-386

## Misión

Clasificar telemetría: friction_id en CODE_KEYS, plan NarrativeIntegrityMismatch y apto_coherence_v2_narrative_integrity -> DocCoherence; clippy strip_prefix; unused aut383 test.

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.

## Criterios (v2)

| id | nombre | estado |
|----|--------|--------|
| AC-1 | añadir `"friction_id"` a `CODE_KEYS` en `SddIA/sddia-io/src/execution_telemetry_build.rs` (`L9-L16`) priorizando el identificador estructurado emitido por orige | open |
| AC-2 | sustituir `starts_with` + slicing en `strip_initial_bullet` (`SddIA/sddia-io/src/execution_telemetry_contracts.rs:L250-L258`) por `strip_prefix` para eliminar ` | open |
| AC-3 | añadir tests `--lib` en `sddia-io` cubriendo prioridad de `friction_id` estructurado en `CODE_KEYS`, respaldo textual de la familia `NarrativeIntegrityMismatch` | open |
| AC-4 | `0` LOC añadidas en `SddIA/engine/execute-process/src/`, alcance acotado a `SddIA/sddia-io/` y `SddIA/engine/execute-process/tests/aut383_ppr_attestation_order. | open |
