---
feature_name: aut-384
created: "2027-01-02"
process: bug-fix
branch_name: fix/aut-384
persist_ref: docs/fixes/aut-384
pbi_ref: AUT-384
execution_id: "095eec21-868f-4aaa-a382-e07e33fb571d"
---

# Objetivos — aut-384

## Misión

Fricción telemetry Persistencia v2 (AUT-384). AC-1: map_friction_code clasifica los seis literales SSOT sin UNCLASSIFIED reutilizando variantes existentes. AC-2: tests unitarios --lib en sddia-io cubren los seis literales y affixes rechazados. AC-3: SCHEMA_VERSION 1.1.0 y DTOs sin cambios (retrocompat ABI).

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.

## Criterios (v2)

| id | nombre | estado |
|----|--------|--------|
| AC-1 | map_friction_code clasifica los seis literales SSOT sin UNCLASSIFIED reutilizando variantes existentes. | open |
| AC-2 | tests unitarios --lib en sddia-io cubren los seis literales y affixes rechazados. | open |
| AC-3 | SCHEMA_VERSION 1.1.0 y DTOs sin cambios (retrocompat ABI). | open |
