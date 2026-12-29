---
feature_name: aut-352
created: "2026-12-29"
process: bug-fix
branch_name: fix/aut-352
persist_ref: docs/fixes/aut-352
pbi_ref: AUT-352
execution_id: "43b68764-5bdc-41b0-9df3-3fd3ce78e126"
---

# Objetivos — aut-352

## Misión

Dos fallos quirúrgicos en el flujo de reanudación/CLI de execute-process y sddia-run.sh: (1) sddia-run.sh --resume-execution --inputs-file devuelve INVALID_INPUT y execute-process --help omite --resume-execution; (2) PROVIDER_TIMEOUT (ERR_PROVIDER_TIMEOUT en agent_runtime.rs:38,1562-1563) se persiste como estado terminal 'failed' en lugar de 'interrupted' reanudable (resumable: true), provocando I

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
