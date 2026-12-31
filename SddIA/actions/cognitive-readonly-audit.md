---
uuid: "e7cd3a00-68e7-4dd3-9cb5-f1b32c38cc4f"
name: "cognitive-readonly-audit"
version: "1.0.1"
contract: "actions-contract v1.3.0"
context: "quality-assurance"
capabilities:
  - "cognitive-readonly-audit"
  - "audit-report-contract"
hash_signature: "sha256:dc9849b20928804b8da5ab3fce337270040c4cd2a4cd6b2615567d69197da0f6"
inputs:
  - "snapshot_payload": "Salida saneada de Fase 1"
  - "profile_axes": "Perfil o ejes declarativos del proceso padre"
outputs:
  - "audit_report_payload": "Contrato sddia.audit.report"
  - "narrative_md": "Markdown narrativo sin proveedor LLM en esta acción"
---

## Propósito

Puerta de política entre snapshot y persist: define el contrato de salida cognitiva sin ejecutar inferencia LLM.

## Operaciones e interfaz

Entrada snapshot_payload; salidas audit_report_payload y narrative_md tipadas.

## Orquestación

1. Validar snapshot.
2. Materializar plantilla de informe acorde a perfil o ejes.

## Límites

Prohibido tracker-operations y menciones a proveedores comerciales.
