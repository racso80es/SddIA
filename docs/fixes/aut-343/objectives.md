---
feature_name: aut-343
created: "2026-12-25"
process: bug-fix
branch_name: fix/aut-343
persist_ref: docs/fixes/aut-343
pbi_ref: AUT-343
execution_id: "bf72f7a4-0fd7-48b9-bb5d-5c3cc4c47388"
---

# Objetivos — aut-343

## Misión

Instalar AduanaPorts en sddia-invoke (eliminando stderr [THERMODYNAMIC-TOLL-EMERGENCY] process=sddia-invoke channel=telemetry: aduana ports not installed por caída a NoopPorts::write_fractal_event) y eliminar el auto-deadlock de TEST_PORTS / doble fractal_events.lock() en SddIA/engine/sddia-aduana/src/engine/thermodynamic.rs:586-614 para que emit_initialized_pec_writes_orchestration pase rápido en

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
