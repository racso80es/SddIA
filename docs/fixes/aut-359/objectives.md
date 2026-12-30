---
feature_name: aut-359
created: "2026-12-30"
process: bug-fix
branch_name: fix/aut-359
persist_ref: docs/fixes/aut-359
pbi_ref: AUT-359
execution_id: "f73bce0e-1b52-43e6-8c1a-1eba9b440de9"
---

# Objetivos — aut-359

## Misión

Cuando Verificación (Argos) concluye en ValidationNoApto (barrier_reason validation_no_apto en executor.rs ~L1505-1517), entry status no se degrada al persistir phase_reports.json (~L1538-1539) y sigue como executed, provocando que --resume-execution (resume_skip_or_block ~L619-638) salte la fase con reason resume_already_executed en vez de re-ejecutar Verificación.

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
