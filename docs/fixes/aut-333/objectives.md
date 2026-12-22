---
feature_name: aut-333
created: "2026-12-22"
process: bug-fix
branch_name: fix/aut-333
persist_ref: docs/fixes/aut-333
pbi_ref: AUT-333
execution_id: "eb2270f6-9b01-4a8a-8bdc-a3b45c888748"
---

# Objetivos — aut-333

## Misión

En SddIA/sddia-io/src/execution_telemetry_contracts.rs (map_friction_code), añadir variantes aditivas ProcessInterrupted y CapabilityProviderMismatch a FrictionCodeDto (sincronizando SddIA/contracts/sddia.process.execution-telemetry.schema.json), mapear PROCESS_INTERRUPTED, CAPABILITY_PROVIDER_MISMATCH y el prefijo 'validacion.md frontmatter YAML ilegible:' (a YamlFrontmatterInvalid), y cubrir los

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
