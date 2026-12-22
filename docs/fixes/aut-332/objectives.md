---
feature_name: aut-332
created: "2026-12-22"
process: bug-fix
branch_name: fix/aut-332
persist_ref: docs/fixes/aut-332
pbi_ref: AUT-332
execution_id: "809f4770-cf34-45c5-b624-fb3f226a2ee3"
---

# Objetivos — aut-332

## Misión

execute-process --seal-capsules (SddIA/engine/execute-process/src/main.rs L334-356) ignora --inputs-file; soportar --inputs-file con paridad exacta respecto a --inputs, lectura fail-closed si falta o es ilegible/inválido y rechazo mutuo si ambos flags se envían y contradicen contrato, con tests unitarios cubriendo --inputs, --inputs-file y fallo fail-closed.

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
