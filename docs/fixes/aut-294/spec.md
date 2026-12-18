---
feature_name: aut-294
created: "2026-12-18"
process: bug-fix
phase: design
branch_name: fix/aut-294
persist_ref: docs/fixes/aut-294
pbi_ref: AUT-294
tracker_ref: AUT-294
execution_id: "c85c67be-76c7-4130-8491-a84d52e387f9"
priority: high
effort_est: S
value_class: BLINDAJE
---

# Spec — AUT-294: aislamiento multi-proyecto en refine-item / tracker:lifecycle

## Misión

Cerrar la fuga de aislamiento multi-proyecto y el split-brain en `refine-item`: lecturas/mutaciones pasan por `tracker_lifecycle_port` **sin** `project_id`, mientras el sellado posterior (`tracker_stamp`) sí lo exige. El adaptador Linear agrava el hueco al omitir `project.id` en `issue_reduced` y al no devolver afinidad de proyecto tras `create_issue` / `update_issue_project`.

## Problema (SSOT AUT-294)

| Pieza | Hecho verificado |
|-------|------------------|
| `tracker_lifecycle_port.rs` `invoke` (~L173–204) | Solo inyecta `project_slug` ausente; **no** propaga `project_id` desde `TrackerConfig`. |
| Callers `refine_item` / `refine` | `fetch_issue`, `update_issue_description`, `create_comment` envían `project_slug` y omiten `project_id`. |
| `linear-tracker-adapter` `ensure_issue_in_project` | Si `project_id` es `None` → no-op (`Ok(())`); la aduana de proyecto no corre. |
| `tracker_stamp.rs` (~L1103) | `tool_fetch_issue(..., tc.project_id)` **sí** aísla; refine ya pudo mutar fuera de proyecto. |
| `issue_reduced` (~L178–207) | `FetchIssue` pide `project { id }` pero el DTO reducido **no** lo expone → consumidores ciegos. |
| `run_create_issue` (~L1023–1105) | Acepta y envía `projectId` a Linear; respuesta solo `issue_ref`/`id`/`url` (sin eco de proyecto). |
| `run_update_issue_project` (~L1120–1151) | Asigna proyecto; no revalida/no proyecta `project` en forma reducida homogénea con fetch. |

**Split-brain:** mismo `issue_ref` puede refinarse sin aduana de proyecto y luego fallar (o pasar) en stamp con reglas distintas → estado Linear vs expectativa de aislamiento incoherente.

## Solución (parche local; sin blueprint de proceso)

### L1 — Inyección canónica de `project_id` en el puerto

En `tracker_lifecycle_port::invoke`, tras la inyección de `project_slug`:

1. Resolver `TrackerConfig` vía `project_binding::tracker_config_for_inputs(repo, &inputs)` (misma fuente que stamp/lifecycle-phase).
2. Si el request **no** trae `project_id` (ausente o null) y el config tiene `Some(project_id)` no vacío → insertarlo.
3. Si el caller ya aportó `project_id`, **no** sobrescribir (precedencia explícita del request).
4. Sin tracker remoto / sin `project_id` en manifiesto → comportamiento actual (sin inventar id).

Efecto: `refine-item`, `refine`, fracture/kaizen y demás callers del puerto heredan aduana sin reescribir cada call-site. Los call-sites que ya pasan `project_id` (stamp, backlog-query, forge) permanecen idempotentes.

### L2 — `issue_reduced` conserva afinidad de proyecto

En `linear-tracker-adapter` `issue_reduced`:

- Añadir campo plano `project_id` desde `node.pointer("/project/id")` (null si ausente).
- Mantener el resto del shape actual (`state`, `state_type`, labels, parent, children, …).
- Paridad lab-mock: los ítems reducidos / filtrados por proyecto deben exponer el mismo campo (ya hay inyección parcial en list mock; unificar con el DTO real).

### L3 — Respuestas de alta y reasignación de proyecto

**`run_create_issue` (~L1023–1105):**

1. En la selección GraphQL de `issueCreate.issue`, pedir también `project { id }` (o eco seguro del `project_id` de entrada si Linear no lo devuelve en el fragmento mínimo).
2. Incluir `project_id` en el JSON de éxito junto a `issue_ref` / `id` / `url`.
3. Si el request traía `project_id` y la respuesta GraphQL trae proyecto distinto → fail-closed con el mismo código de mismatch que `ensure_issue_in_project` / `project_mismatch`.

**`run_update_issue_project` (~L1120–1151):**

1. Tras `issueUpdate` exitoso, revalidar con `ensure_issue_in_project` (o leer `issue.project.id` en la mutación) antes de ACK.
2. Respuesta: `issue_ref` + `project_id` efectivo (el observado, no solo el pedido).
3. No ampliar el contrato a otras mutaciones fuera de este alcance.

### L4 — Documentación de herramienta

Actualizar `SddIA/tools/linear-tracker-adapter.md`: `issue_reduced` incluye `project_id`; `create_issue` / `update_issue_project` lo devuelven; aduana activa cuando el request (o el puerto) aporta `project_id`.

## Touchpoints

| Superficie | Cambio |
|------------|--------|
| `SddIA/engine/execute-process/.../tracker_lifecycle_port.rs` | Inyectar `project_id` desde `TrackerConfig` si falta |
| `SddIA/tools/linear-tracker-adapter/src/main.rs` | `issue_reduced`; eco/revalidación en create + update_project; tests |
| `SddIA/tools/linear-tracker-adapter.md` | Contrato DTO / operaciones |
| Tests `execute-process` (puerto) | Inyección / no-overwrite / ausencia de config |

Call-sites de refine **no** requieren reescritura obligatoria si L1 cubre el hueco; opcional alinear stamps explícitos por claridad (fuera del mínimo).

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| AC-1 | Con manifiesto `tracker.project_id`, `invoke(fetch/update/comment)` sin `project_id` en el request termina enviándolo al adaptador. |
| AC-2 | `project_id` explícito en el request no se sobrescribe por el del manifiesto. |
| AC-3 | `fetch_issue` / `list_issues` reducidos exponen `project_id` cuando Linear/mock lo tiene. |
| AC-4 | Mutación remota (`update_issue_description` / `create_comment` / `update_issue_state`) con `project_id` de otro proyecto → error de mismatch; sin mutación parcial. |
| AC-5 | `create_issue` con `project_id` ACK con el mismo id; mismatch GraphQL → fail-closed. |
| AC-6 | `update_issue_project` ACK solo tras afinidad verificada; respuesta con `project_id` efectivo. |
| AC-7 | Camino refine-item remoto + stamp post-refine usan la misma aduana de proyecto (sin split-brain). |
| AC-8 | Tests unitarios/adaptador (lab mock) verdes para AC-1…AC-6; sin blueprint de proceso nuevo. |

## Fuera de alcance

- Renombrar `project_slug` ni cambiar binding multi-repo.
- Migrar call-sites que ya pasan `project_id` salvo diff trivial de claridad.
- Cambiar tipos GraphQL `String!`↔`ID!` ya cubiertos por AUT-70 (salvo regresión puntual en `UpdateProject`).
- Reescritura de `file_tracker_adapter` salvo paridad mínima de campo `project_id` si el contrato compartido lo exige.
- Semillas Kaizen / `docs/todos/` (no aplica a Dedalo).

## Notas de diseño

- **Sin `plan.md`:** corrección táctica local; no hay blueprint de proceso ni forja genómica nueva.
- Precedencia: request explícito > inyección del puerto > ausencia (aduana off).
- Fail-closed ante mismatch; no degradar a warning en caminos de mutación refine.
