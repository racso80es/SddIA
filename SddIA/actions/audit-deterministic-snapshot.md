---
uuid: "b0602075-fa47-48f6-8df4-89ffadec0ac5"
name: "audit-deterministic-snapshot"
version: "1.0.0"
contract: "actions-contract v1.3.0"
context: "quality-assurance"
capabilities:
  - "audit_deterministic_snapshot"
hash_signature: "sha256:bd3ae61a2ed00ef06cac875f399620394536bf926b787bd55f550e9c1b1679a8"
---

# Acción: audit-deterministic-snapshot

## Propósito

Puerta declarativa de la Fase 1 de auditoría: dispara la operación snapshot de tool:sddia-audit-kit bajo contexto quality-assurance.

## Operaciones e interfaz

Entrada execution_id obligatorio; salida snapshot_payload para fases cognitivas.

## Orquestación

1. Validar inputs.
2. Delegar exclusivamente a tool:sddia-audit-kit vía cápsula sellada (snapshot).

## Límites

Prohibido invocar agentes LLM o escribir bajo docs/.
