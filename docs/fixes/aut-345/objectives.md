---
feature_name: aut-345
created: "2026-12-25"
process: bug-fix
branch_name: fix/aut-345
persist_ref: docs/fixes/aut-345
pbi_ref: AUT-345
execution_id: "5fb312ce-c3c4-475f-9c58-6113efe01e46"
---

# Objetivos — aut-345

## Misión

Corregir la clasificacion qa_profile: "docs-only" en eda-bus-watcher sobre delta activo para no emitir atestaciones docs-only espurias que bloquean accept-pr, y cerrar cli-detach B1/B2 propagando correlation_id, marcando estado failed pre-fase en main.rs si aborta tras el ACK y exponiendo death_reason sanitizado (0 DA-2) en sddia-qa execution-status cuando status == "running" && !process_alive.

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
