---
feature_name: aut-385
created: "2027-01-02"
process: bug-fix
branch_name: fix/aut-385
persist_ref: docs/fixes/aut-385
pbi_ref: AUT-385
execution_id: "9443fb5c-ce4e-4d88-9d1f-7f72e8e373da"
---

# Objetivos — aut-385

## Misión

En capsule_ops.rs, invocar close_objectives_criteria_from_validacion en Write y PatchState sobre Validacion para cerrar objectives.json ante ValidationApto sin patch_state manual. En agent_writers.rs, acotar extract_execution_payload_from_md para que tablas bajo ## Git no contaminen phases_closed ni items_applied.

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.

## Criterios (v2)

| id | nombre | estado |
|----|--------|--------|
| AC-1 | En `SddIA/tools/sw-cycle-persist/src/capsule_ops.rs`, al escribir (`CapsuleOp::Write`) o parchear (`CapsuleOp::PatchState`) `ArtifactSlot::Validacion` con `glob | open |
| AC-2 | En `SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/agent_writers.rs` (`extract_execution_payload_from_md`, `L248`–`L270`), aco | open |
| AC-3 | `0` LOC añadidas en `SddIA/engine/execute-process/src/`, `0` cambios en `SddIA/sddia-core/` ni `SddIA/engine/execute-process/Cargo.toml`; preservar techo P7 (`1 | open |
