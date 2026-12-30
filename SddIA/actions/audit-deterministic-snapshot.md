---
uuid: "b0602075-fa47-48f6-8df4-89ffadec0ac5"
name: "audit-deterministic-snapshot"
version: "1.0.1"
contract: "actions-contract v1.3.0"
context: "quality-assurance"
capabilities:
  - "audit-deterministic-snapshot"
  - "delegate-tool-sddia-audit-kit"
hash_signature: "sha256:2f669d8508d5dc6e2219f683a042eb4b824bd2d14e6eb4096f0a37ffb6f8e378"
inputs:
  - "execution_id": "UUID v4 de la ejecución de auditoría"
  - "audit_scope": "Objeto opcional de ámbito (agnóstico)"
outputs:
  - "snapshot_payload": "Evidencia agregada saneada (Canal 1 + ventana Git)"
  - "success": "boolean"
---

## Propósito

Puerta declarativa de la Fase 1 de auditoría: dispara la operación snapshot de tool:sddia-audit-kit bajo contexto quality-assurance.

## Operaciones e interfaz

Entrada execution_id obligatorio; salida snapshot_payload para fases cognitivas.

## Orquestación

1. Validar inputs.
2. Delegar exclusivamente a tool:sddia-audit-kit vía cápsula sellada (snapshot).

## Límites

Prohibido invocar agentes LLM o escribir bajo docs/.
