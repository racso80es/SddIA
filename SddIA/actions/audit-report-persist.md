---
uuid: "08585044-d0f2-419d-a0fd-7b06934ab9c6"
name: "audit-report-persist"
version: "1.0.1"
contract: "actions-contract v1.3.0"
context: "quality-assurance"
capabilities:
  - "audit-report-persist"
  - "delegate-tool-sddia-audit-kit"
hash_signature: "sha256:ee86501e8ec3a1d71f7cd02bc80345c66834026cdbd915f978548bcda7c2cb76"
inputs:
  - "execution_id": "UUID v4"
  - "audit_report_payload": "Payload tipado"
  - "narrative_md": "Markdown asociado"
outputs:
  - "persist_paths": "Par audit-report.md/json bajo .SddIA/audits/"
  - "success": "boolean"
---

## Propósito

Fase 3 declarativa: persiste el par de informes vía tool:sddia-audit-kit#persist.

## Operaciones e interfaz

Operación persist escribe bajo .SddIA/audits/YYYY-MM/execution_id/.

## Orquestación

1. Validar AuditReportPayload.
2. Delegar a cápsula sddia-audit-kit.

## Límites

Escritura solo bajo .SddIA/audits/ (ignorado en Git).
