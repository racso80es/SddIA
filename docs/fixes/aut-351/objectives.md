---
feature_name: aut-351
created: "2026-12-29"
process: bug-fix
branch_name: fix/aut-351
persist_ref: docs/fixes/aut-351
pbi_ref: AUT-351
execution_id: "d460862a-1850-4a1a-8963-5089d5da6764"
---

# Objetivos — aut-351

## Misión

AUT-351: registrar refine-item y delivery-close-cycle directo en índice F1, propagar blocking_findings de hijos delivery-close-cycle al proceso padre y preservar execution_id y open_questions[] completos en errores de refine-item (run.rs:134)

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
