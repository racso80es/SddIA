---
uuid: "08585044-d0f2-419d-a0fd-7b06934ab9c6"
name: "audit-report-persist"
version: "1.0.0"
contract: "actions-contract v1.3.0"
context: "quality-assurance"
capabilities:
  - "audit_report_persist"
hash_signature: "sha256:02df7ed61d293f0970f5965e8f211f6e7f26bffad0ac7306a20f8b02f2efef87"
---

# Acción: audit-report-persist

## Propósito

Fase 3 declarativa: persiste el par de informes vía tool:sddia-audit-kit#persist.

## Operaciones e interfaz

Operación persist escribe bajo .SddIA/audits/YYYY-MM/execution_id/.

## Orquestación

1. Validar AuditReportPayload.
2. Delegar a cápsula sddia-audit-kit.

## Límites

Escritura solo bajo .SddIA/audits/ (ignorado en Git).
