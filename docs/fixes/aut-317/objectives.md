---
feature_name: aut-317
created: "2026-12-21"
process: bug-fix
branch_name: fix/aut-317
persist_ref: docs/fixes/aut-317
pbi_ref: AUT-317
execution_id: "82706519-d5f6-4cbd-ad14-3a61a0c0019b"
---

# Objetivos — aut-317

## Misión

Race condition en tests de SddIA/engine/execute-process/src/engine/memory_provider_resolve.rs (L130-L142, L195-L260): EnvRestore modifica SDDIA_MEMORY_PROVIDER en paralelo sin Mutex. Proteger con OnceLock<Mutex<()>> y recuperación de poison (unwrap_or_else(|e| e.into_inner())) para serializar los 5 tests del módulo.

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
