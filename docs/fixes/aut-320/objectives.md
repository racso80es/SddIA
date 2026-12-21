---
feature_name: aut-320
created: "2026-12-21"
process: bug-fix
branch_name: fix/aut-320
persist_ref: docs/fixes/aut-320
pbi_ref: AUT-320
execution_id: "699500d4-1271-4a58-82ba-38aec7885992"
---

# Objetivos — aut-320

## Misión

Cablear compactación exclusiva real (db.compact()) de events.redb en el ciclo de higiene: SddIA/daemons/event-watcher/src/hygiene.rs:195-210 llama a port.maintain(), pero SddIA/infrastructure/adapters/redb_event_adapter/src/lib.rs:1280-1289 es no-op devolviendo compacted: Some(false) mientras db.compact() (L209-263) no está cableado (AUT-320).

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
