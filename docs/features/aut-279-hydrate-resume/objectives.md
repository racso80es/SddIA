---
feature_name: aut-279-hydrate-resume
created: "2026-12-17"
updated: "2026-12-17"
process: feature
purpose: Objetivos estabilizados — hidratar persist_ref/branch_name/base_branch desde active-executions.json en --resume de bug-fix (AUT-279)
branch_name: feat/aut-279-hydrate-resume
persist_ref: docs/features/aut-279-hydrate-resume
document_id: AUT-279
tracker_ref: AUT-279
status: requisitos-estabilizados
mayeuta_verdict: ok
phase: mayeuta-stabilization
norm_ref: features-documentation-pattern
agents: mayeuta
related:
  - AUT-274
  - AUT-275
  - AUT-283
execution_id: "9ce57ea3-7715-485f-b41a-13a54ceabf20"
anchor_sha: "31117cb0"
effort_est: S
refine_item_id: "8386b955-f618-47a1-b0e2-8960296a20a3"
---

# Objetivos — aut-279-hydrate-resume

## Misión

Eliminar la reinyección manual de `persist_ref`, `branch_name` y `base_branch` al reanudar `bug-fix` con `resume: true` y `execution_id`: hidratar `persist_ref` vacío desde `.SddIA/state/active-executions.json` vía `lookup_active_execution` **antes** de `apply_deterministic_process_defaults` / `validate_process_inputs`, de modo que `task_slug` y los defaults deriven el resto sin inventar anclas si el registro falla.

Fricción ciclo `2026-12-J` (`AUT-274`, `AUT-275`); talla **S**; ancla `31117cb0`.

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Clarificaciones | `clarify.md` (laudos L-HYDRATE…L-NON-GOALS; veredicto **ok**) |
| Fricción | `--resume` de `bug-fix` exige reinyectar anclas ya guardadas en el índice activo |
| Registro | `active_execution_entry.persist_ref` ya se escribe; lookup no hidrata inputs |
| Defaults | Con `persist_ref` vacío y sin slug, no hay derivación de rama/docs |
| Drift | Semilla citaba `executor` L1110–L1112; tip actual en `run_generic` ~L1133 |
| Contraste | AUT-283 ≠ este hueco (cuerpo PBI en `workspace_init`) |
| Evidencia locked | refine-item `8386b955-…` + paths/line_refs/símbolos |
| `execution_id` | `9ce57ea3-7715-485f-b41a-13a54ceabf20` |
| Rama | `feat/aut-279-hydrate-resume` |

## Alcance

| ID | Objetivo |
|----|----------|
| **C1** | Precuela de hidratación `persist_ref` desde `lookup_active_execution` cuando `resume` + `execution_id` y el input está vacío. |
| **C2** | Ejecutar la precuela antes de defaults+validate en `executor` y `residual_runner`. |
| **C3** | Derivar `branch_name`/`base_branch` vía `task_slug` + `apply_deterministic_process_defaults` (sin ampliar el esquema del registro). |
| **C4** | Preservar overrides explícitos; fail-closed sin invención si falta entrada/`persist_ref`. |
| **C5** | Vacunas unitarias + KA-TOR-01; métrica 0 reinyecciones manuales en el camino `bug-fix` resume. |

## Objetivos medibles

| ID | Objetivo | Criterio de cierre |
|----|----------|-------------------|
| **O1** | Hidratación | `persist_ref` vacío + ejecución activa → valor del registro |
| **O2** | Derivación | Tras O1, `branch_name`/`base_branch` rellenos por defaults sin input manual |
| **O3** | Overrides | Inputs no vacíos intactos |
| **O4** | Fail-closed | execution_id desconocido / sin `persist_ref` → 0 invención; validación falla como hoy |
| **O5** | Dual path | Misma precuela en `executor` y `residual_runner` |
| **O6** | Integridad | Tests unitarios CA-1…CA-3; KA-TOR-01 verde |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1** | Invocación `bug-fix` con `resume: true` y `execution_id` presente en `active-executions.json` (con `persist_ref` registrado), **sin** pasar `persist_ref`/`branch_name`/`base_branch` en el input: tras la precuela+defaults, las tres anclas quedan materializadas de forma determinista. |
| **AC-2** | Si el input ya trae `persist_ref`, `branch_name` o `base_branch` no vacíos, esos valores **no** se sobrescriben con el registro ni con defaults. |
| **AC-3** | Si `execution_id` no está en el índice o la entrada no aporta `persist_ref` usable: **no** se inventan anclas; el fail-closed de `validate_process_inputs` permanece. |
| **AC-4** | La precuela existe en ambos caminos: `executor::run_generic` y `residual_runner::run_generic`, siempre **antes** de `apply_deterministic_process_defaults`. |
| **AC-5** | Tests unitarios en `execute-process` cubren AC-1…AC-3; `KA-TOR-01` verde (`binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`). |

## Semilla (tracker)

```yaml
type: kaizen
process: feature
project_slug: core
tracker_column: backlog
refinement: refined
effort_est: S
value_class: FRICCION
priority: 3
depends_on: []
baseline_sha: 31117cb0
refined: 2026-12-17
refined_by: mayeuta
tracker_ref: AUT-279
execution_id: 9ce57ea3-7715-485f-b41a-13a54ceabf20
refine_item_id: 8386b955-f618-47a1-b0e2-8960296a20a3
related:
  - AUT-274
  - AUT-275
```

## Ley aplicada

- Git exclusivamente vía `skill:git-manager` (operaciones de proceso/ecosistema).
- Documentación bajo `features-documentation-pattern` (`clarify.md` / `objectives.md`).
- Jerarquía: Acción → Agente → Skill → Tools.
- Persistencia piloto solo vía MCP `sddia-workspace-server` (aduana 1×N).
- KM / `docs/todos/`: solo `agent:cumulo` o `Kaizen_Alert_Required`.
