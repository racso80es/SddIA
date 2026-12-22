---
feature_name: aut-322
created: "2026-12-22"
process: bug-fix
branch_name: fix/aut-322
persist_ref: docs/fixes/aut-322
document_id: PBI-CORE-GITIGNORE-FRACTURE-DEDUP
tracker_ref: AUT-322
execution_id: "9cdac224-4c10-4e34-8119-344044c6ccdc"
agent: tekton
phase: Ejecución
status: implemented
---

# Implementation — AUT-322: ignorar índice efímero `fracture-dedup`

Contrato: `spec.md` (sin `plan.md`; higiene Git quirúrgica de dos rutas).

## Cambio materializado

| Archivo | Acción |
|---------|--------|
| `.gitignore` | Añadidas las rutas literales `.SddIA/state/fracture-dedup.json` y `.SddIA/state/fracture-dedup.json.tmp` en el bloque de estado de instancia, junto a `dlq-kaizen-alerts.json`, con comentario AUT-218 / AUT-322 / DA-2. |

### Diff conceptual

```gitignore
# Anti-duplicado DLQ Kaizen (AUT-117/AUT-188; DA-2 — estado de instancia, no versionar)
.SddIA/state/dlq-kaizen-alerts.json
# Dedup de fracturas de instancia (AUT-218 / AUT-322; DA-2 — no versionar)
.SddIA/state/fracture-dedup.json
.SddIA/state/fracture-dedup.json.tmp
```

Dos rutas literales. Sin glob `.SddIA/state/` ni `.SddIA/state/*`.

## Ola 0 (rojo, previo a L1)

Fixtures mínimos en disco (esquema de `load_index`):

- `.SddIA/state/fracture-dedup.json`
- `.SddIA/state/fracture-dedup.json.tmp`

Evidencia en `docs/fixes/aut-322/oracle-red.log`: porcelain listaba ambas rutas como `??` con `.gitignore` y `.git/info/exclude` sin esas reglas.

## Fuera de alcance (respetado)

- Escritor `fracture_dedup.rs` / call-site `route_domain_core.rs` / `workspace_init.rs` `path_in_scope`.
- Schema, retención, clave Cúmulo `paths.fractureDedup`.
- Ignorar `.SddIA/state/` o `forge-pbi/`.
- Mutar `dlq-kaizen-alerts.json`, `active-executions*`, telemetría u `ecosystem-health.json`.
- Desindexar: Ola 0 mostró `??` (no tracked); D3 no aplica.
- Semillas en `docs/todos/`.
- Reescritura de `_agent_handoff.md`.
- Bypass `SDDIA_LAB_ALLOW_DIRTY` / `SDDIA_SKIP_HOOKS`.

## Touchpoints artefactuales del proceso

| Path relativo al piloto | Rol |
|-------------------------|-----|
| `.gitignore` | L1 — ignore de las dos rutas |
| `docs/fixes/aut-322/oracle-red.log` | Ola 0 rojo |
| `docs/fixes/aut-322/implementation.md` | este documento |
| `docs/fixes/aut-322/execution.md` | oráculos + veredicto Tekton |
| `.SddIA/state/fracture-dedup.json` | fixture de oráculo; permanece en disco, no versionado |
| `.SddIA/state/fracture-dedup.json.tmp` | fixture residual tmp; permanece en disco, no versionado |
