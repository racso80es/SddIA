---
feature_name: aut-195
created: "2026-12-31"
process: bug-fix
branch_name: fix/aut-195
persist_ref: docs/fixes/aut-195
pbi_ref: AUT-195
execution_id: "54330caa-960b-4514-9485-dc0387ea5618"
---

# Objetivos — aut-195

## Misión

La cápsula skill git-manager devuelve sobre exterior success:true, exitCode:0 y código OS 0 cuando el comando git subyacente falla (git_exit != 0) en fn ok(data, git_exit) al invocar sddia_io::emit_success(Some(out)), enmascarando errores en sus 12 operaciones (p. ej. rechazos de pre-commit/pre-push). Propagar success:false, exitCode:git_exit y código OS no-cero preservando result en el sobre exte

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
