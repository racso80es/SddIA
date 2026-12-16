---
feature_name: aut-272-capabilities-manifest-io-flags
created: "2026-12-16"
updated: "2026-12-16"
process: feature
purpose: Objetivos estabilizados — cli_flags SSOT en qa_commands[] y processes[] de solo lectura en capabilities-manifest --json
branch_name: feat/aut-272-capabilities-manifest-io-flags
persist_ref: docs/features/aut-272-capabilities-manifest-io-flags
document_id: AUT-272
tracker_ref: AUT-272
status: requisitos-estabilizados
mayeuta_verdict: ok
phase: mayeuta-stabilization
norm_ref: features-documentation-pattern
agents: mayeuta
related:
  - AUT-257
execution_id: "d8744ca9-2a8d-4af7-be1a-cf7f71f49c89"
anchor_sha: "a6270838"
effort_est: M
---

# Objetivos — aut-272-capabilities-manifest-io-flags

## Misión

Extender de forma **retrocompatible** `sddia-qa capabilities-manifest --json` para que los agentes descubran, sin inspección manual de código ni frontmatters: (1) `cli_flags` estructurados por subcomando en `qa_commands[]`, y (2) una sección `processes[]` de solo lectura con `name`/`contract`/`inputs[]`/`outputs[]`/`rel` de los procesos soberanos.

Elimina `PEGAMENTO_COGNITIVO` previo a `./sddia-run.sh`. Extiende AUT-257; talla **M**; ancla `a6270838`.

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Clarificaciones | `clarify.md` (laudos L-EXT…L-NON-GOALS; veredicto **ok**) |
| Gap actual | `collect_manifest` L389–L425: `identity` sin flags; sin `processes[]` |
| Evidencia locked | `capabilities_manifest.rs`, `main.rs`, `SddIA/process`, `SddIA/library/codexes/codex-software-engineering/process` |
| Ejemplos flags | `runtime-proofs-status`, `telemetry-rollup` |
| `execution_id` | `d8744ca9-2a8d-4af7-be1a-cf7f71f49c89` |
| Rama | `feat/aut-272-capabilities-manifest-io-flags` |

## Alcance

| ID | Objetivo |
|----|----------|
| **C1** | Tabla SSOT de `cli_flags` sincronizada con usage/dispatch de `main.rs` y `qa_command_slugs()`. |
| **C2** | Emitir `cli_flags` en cada entrada de `qa_commands[]` (aditivo; identidad existente intacta). |
| **C3** | Generar `processes[]` en solo lectura desde frontmatters canónicos (ambas raíces de proceso). |
| **C4** | DA-2: 0 rutas absolutas de host; `rel` relativo. |
| **C5** | Tests de paridad (DA-2, procesos mínimos, sync flags ↔ slugs). |
| **C6** | Regresión cero en claves/secciones v1 del manifiesto. |

## Objetivos medibles

| ID | Objetivo | Criterio de cierre |
|----|----------|-------------------|
| **O1** | 0 lecturas manuales de código/frontmatter para flags o I/O de procesos | Un único `capabilities-manifest --json` basta |
| **O2** | `rc=0` y payload válido | Invocación con `SDDIA_ALLOW_STALE_RUNTIME=0` |
| **O3** | `processes[]` cubre soberanos mínimos | Incluye `refine-item`, `feature`, `bug-fix`, `delivery-close-cycle`, `accept-pr` |
| **O4** | `cli_flags` poblados y sincronizados | Paridad con `qa_command_slugs()` |
| **O5** | 0 rutas absolutas DA-2 | Gate/test de ausencia de abs host |
| **O6** | Retrocompatibilidad | Claves `uuid`/`slug`/`version`/`origin`/`mode`/`io_contracts` y secciones v1 intactas |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1** | `SDDIA_ALLOW_STALE_RUNTIME=0 <sddia_qa_release> capabilities-manifest --json` → `rc=0`; `qa_commands[]` con `cli_flags` poblados alineados a `qa_command_slugs()`. |
| **AC-2** | Payload incluye `processes[]` no vacío con al menos los cinco procesos soberanos y campos `name`/`contract`/`inputs`/`outputs`/`rel`. |
| **AC-3** | **0** rutas absolutas de host (DA-2) en el JSON. |
| **AC-4** | Regresión cero en claves existentes del manifiesto y en el camino `collect_manifest` (ampliación aditiva L389–L425). |
| **AC-5** | Tests unitarios de paridad: DA-2; cobertura mínima de `processes[]`; sync `cli_flags` ↔ `qa_command_slugs()`. |

## Semilla (tracker)

```yaml
type: feature
process: feature
project_slug: core
tracker_column: todo
refinement: refined
effort_est: M
value_class: FRICCION
priority: medium
depends_on:
  - AUT-257
refined: 2026-12-16
refined_by: mayeuta
tracker_ref: AUT-272
execution_id: d8744ca9-2a8d-4af7-be1a-cf7f71f49c89
anchor_sha: a6270838
```

## Ley aplicada

- Git exclusivamente vía `skill:git-manager` (operaciones de proceso/ecosistema).
- Documentación bajo `features-documentation-pattern` (`clarify.md` / `objectives.md`).
- Jerarquía: Acción → Agente → Skill → Tools.
- Persistencia piloto solo vía MCP `sddia-workspace-server` (aduana 1×N).
- KM / `docs/todos/`: solo `agent:cumulo` o `Kaizen_Alert_Required`.
