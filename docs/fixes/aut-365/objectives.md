---
feature_name: aut-365
created: "2026-12-31"
process: bug-fix
branch_name: fix/aut-365
persist_ref: docs/fixes/aut-365
pbi_ref: AUT-365
execution_id: "12ef72dc-f4d3-4b0a-8a1f-000a4bec55c7"
---

# Objetivos — aut-365

## Misión

Normalizar raw_code en bloqueos de Verificación Argos y revisión PPR (execute-process) y extraer/mapear códigos canónicos sin romper ABI 1.1.0 ni filtrar rutas DA-2 (sddia-io: execution_telemetry_build.rs y map_friction_code), cubriendo las prosas libres UNCLASSIFIED de friction_pareto (2026-12-30/31) con tests unitarios --lib de regresión.

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
