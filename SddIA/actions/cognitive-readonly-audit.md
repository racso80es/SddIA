---
uuid: "e7cd3a00-68e7-4dd3-9cb5-f1b32c38cc4f"
name: "cognitive-readonly-audit"
version: "1.0.0"
contract: "actions-contract v1.3.0"
context: "quality-assurance"
capabilities:
  - "cognitive_readonly_audit"
hash_signature: "sha256:5e791e9d827ad39346778cf07a6bfde08cc66cf4c68ecfdc3ca0f427e08fc2d9"
---

# Acción: cognitive-readonly-audit

## Propósito

Puerta de política entre snapshot y persist: define el contrato de salida cognitiva sin ejecutar inferencia LLM.

## Operaciones e interfaz

Entrada snapshot_payload; salidas audit_report_payload y narrative_md tipadas.

## Orquestación

1. Validar snapshot.
2. Materializar plantilla de informe acorde a perfil o ejes.

## Límites

Prohibido tracker-operations y menciones a proveedores comerciales.
