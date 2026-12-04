---
feature_name: man-63-gitignore-telemetry-da2
created: "2026-12-04"
process: bug-fix
branch_name: fix/man-63-gitignore-telemetry-da2
persist_ref: docs/fixes/man-63-gitignore-telemetry-da2
document_id: PBI-955b0f06
tracker_ref: MAN-63
project_slug: core
execution_id: "8dc8c407-d4db-4687-a68d-a9562b71b38b"
agent: tekton
phase: Ejecución
status: implemented
---

# Implementation — MAN-63: `.SddIA/telemetry/` en `.gitignore` (DA-2)

Contrato: `spec.md` (sin `plan.md`; cambio quirúrgico de una entrada).

## Cambio materializado

| Archivo | Acción |
|---------|--------|
| `.gitignore` | Añadida entrada versionada `.SddIA/telemetry/` en el bloque «Workspaces operativos impermanentes», junto a `.SddIA/telemetry-compliance/`, con comentario anclado a AUT-163+ / DA-2. |

### Diff conceptual

```gitignore
.SddIA/telemetry-compliance/
# Telemetría de instancia (AUT-163+; DA-2 — no versionar)
.SddIA/telemetry/
.SddIA/cerbero/revoked_entities.json
```

## Fuera de alcance (respetado)

- Esquema / escritura de `.SddIA/telemetry/` (AUT-163/164/165).
- Retención / poda en `executions/`.
- Lógica `dirty-worktree` en `workspace_init` / `delivery-close-cycle`.
- Código Rust/Shell (`KA-TOR-01` sin impacto).
- Semillas en `docs/todos/`.
- Reescritura íntegra de `_agent_handoff.md`.

## Touchpoints artefactuales del proceso

| Path relativo al piloto | Rol |
|-------------------------|-----|
| `docs/fixes/man-63-gitignore-telemetry-da2/implementation.md` | este documento |
| `docs/fixes/man-63-gitignore-telemetry-da2/execution.md` | oráculos + veredicto Tekton |
