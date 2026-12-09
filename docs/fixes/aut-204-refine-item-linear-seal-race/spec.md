---
feature_name: aut-204-refine-item-linear-seal-race
created: "2026-12-09"
process: bug-fix
phase: design
branch_name: fix/aut-204-refine-item-linear-seal-race
persist_ref: docs/fixes/aut-204-refine-item-linear-seal-race
document_id: PBI-CORE-REFINE-ITEM-LINEAR-SEAL-RACE
tracker_ref: AUT-204
related:
  - AUT-194
execution_id: "30eaeb00-6fb1-4e3f-bf48-8128e9d2b427"
priority: high
effort_est: S
value_class: FRICCION
refinement_seed: refined
---

# Spec — AUT-204 refine-item Linear seal race

## Misión

Eliminar la carrera que, tras el Sellado Argos de `refine-item`, deja el issue en Linear en `Todo` con `refinement: pending` y sin `## Evidencia técnica (locked)`, aunque el workspace local (`item.refined.md`) ya contenga el documento sellado completo.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — `tracker_ref: AUT-204`, `document_id: PBI-CORE-REFINE-ITEM-LINEAR-SEAL-RACE` |
| Semilla orquestador + síntoma/repro/AC | OK — carrera `update_issue_description(sealed)` → `seal_refined_todo_at_origin` → `sync_item_tracker_column_remote` |
| Código vivo | OK — `refine_item/run.rs` (sellado remoto), `tracker_stamp.rs` (`seal_refined_todo_at_origin` / `stamp_todo_transition` / `sync_item_tracker_column_remote`), `item_lifecycle_frontmatter.rs` (`yaml_patch_refinement_refined`) |
| Issue Linear AUT-204 | No releído en esta sesión de diseño; anclado a semilla refinada + contraste de código |

## Diagnóstico (causa raíz)

| Pieza | Hecho |
|-------|--------|
| Sellado local/remoto | En `refine_item/run.rs`, `yaml_patch_refinement_refined` + extras (`refined_by`, `refinement_execution_id`, `tracker_ref`) producen `sealed` con `tracker_column: todo`, `refinement: refined` y cuerpo con evidencia locked; se persiste con `update_issue_description` (~L727). |
| Transición inmediata | Justo después se invoca `seal_refined_todo_at_origin` (~L748–L767). |
| Re-lectura | `seal_refined_todo_at_origin` (~L1088) hace `tool_fetch_issue` y llama `stamp_todo_transition` (~L1089). |
| Sobrescritura | `stamp_todo_transition` (~L598) llama `sync_item_tracker_column_remote` (~L160–L188): **vuelve a fetch**, parchea solo `tracker_column: todo` sobre la description obtenida y reescribe con `tool_update_description`. |
| Carrera | Si el fetch de sync aún ve la description pre-sellado (`refinement: pending`, sin locked), el patch de columna **clobber** el cuerpo sellado recién escrito. Estado Linear → `Todo`; frontmatter/descripción → obsoletos. |
| Evidencia empírica | AUT-194 / EXEC `ffa58aa5-1d80-4d98-91bc-a940445c5e1b`: motor `status: refined` / `exitCode: 0`, `item.refined.md` sellado; Linear re-leído con `state: Todo` + `refinement: pending`. |

Cadena causal:

```text
seal_with_refined_body → sealed (todo + refined + locked + ids)
  → update_issue_description(sealed)
  → seal_refined_todo_at_origin
       → fetch (posible lectura stale)
       → stamp_todo_transition
            → update_issue_state(Todo)   // OK
            → create_comment             // OK
            → sync_item_tracker_column_remote
                 → fetch description (stale: pending)
                 → seal_markdown(+ tracker_column: todo)
                 → update_issue_description(stale+column)  // CLOBBER
```

Nota: `yaml_patch_refinement_refined` **ya consolida** `tracker_column: todo` junto a `refinement: refined` / `refined`. El defecto no es la ausencia del campo en el primer write, sino el **segundo write** de description basado en re-lectura remota.

`stamp_event` ya trata `PBI_Refined` / `HU_Refined` como no-op («sellado en origen»); el camino vivo del bug es el call site en origen desde `refine_item/run.rs`.

## Directrices (D1–D4)

| ID | Decisión |
|----|----------|
| **D1** | Un solo write de description en el sellado remoto de `refine-item`: el cuerpo `sealed` (ya con `tracker_column: todo` + claves de refinamiento + evidencia locked) es la SSOT escrita vía `update_issue_description`. |
| **D2** | En el camino `seal_refined_todo_at_origin` (remoto), la transición a Todo se limita a `update_issue_state` + comentario. **No** reescribir `description` vía `sync_item_tracker_column_remote` (ni otro fetch→patch→update). |
| **D3** | Si Tekton prefiere API reutilizable: `stamp_todo_transition` / helper acepta modo `description_sync: Skip` (o `Option<&str>` sealed en memoria). Default para otros callers históricos puede conservar sync; el call site de refine **debe** Skip. Preferir Skip en origen refine sobre «re-fetch + merge» por no-regresión de carrera. |
| **D4** | Vacunas `--lib` vía `sddia-qa run-cargo-test` que demuestren preservación de `tracker_column: todo`, `refinement: refined`, `refinement_execution_id` y `## Evidencia técnica (locked)` tras seal+transición simulada; higiene KA-TOR-01 / DA-2 en fase verificación. |

## Solución

### L1 — Description única en refine (AC-1)

En `refine_item/run.rs` (bloque remoto ~L727–L767):

1. Conservar construcción de `sealed` con patch de refinamiento (incluye `tracker_column: todo`).
2. Conservar `update_issue_description(..., sealed)`.
3. Invocar `seal_refined_todo_at_origin` **sin** que esa ruta vuelva a mutar description.

No añadir un segundo `update_issue_description` «por si acaso».

### L2 — Transición remota sin clobber (AC-1)

En `tracker_stamp.rs`:

```text
seal_refined_todo_at_origin (remote):
  fetch solo si hace falta para update_state_if_not_discarded / gates
  stamp_todo_transition(..., description_sync = Skip)
    → update_state(todo)
    → comment
    → // NO sync_item_tracker_column_remote
```

Implementación mínima aceptable (cualquiera):

- **A (preferida):** flag/`enum` en `stamp_todo_transition` para omitir sync de description; `seal_refined_todo_at_origin` pasa Skip.
- **B:** variante `stamp_todo_transition_state_only` usada solo desde seal-at-origin refine.
- **C (no preferida sola):** pasar `sealed` en memoria a sync para patch sin fetch — sigue siendo write de description; solo si A/B resultan inviables por callers compartidos.

Prohibido: dejar el camino refine → sync con re-fetch como único mecanismo de `tracker_column`.

### L3 — Vacunas unitarias (AC-2)

| ID | Estímulo | Expectativa |
|----|----------|-------------|
| **T1** | Tras secuencia sellado+transición (mock/lab): description final | contiene `tracker_column: todo`, `refinement: refined`, `refinement_execution_id`, `## Evidencia técnica (locked)` |
| **T2** | Mismo estímulo | **no** regresa a `refinement: pending` |
| **T3** | Camino `seal_refined_todo_at_origin` remoto (o unidad que aísle `stamp_todo_transition` con Skip) | 0 `update_issue_description` / 0 sync de description tras el sealed write (oráculo: contador de ops, log lab outbound, o assert de que sync no se llama) |

Ubicar tests bajo `--lib` en `execute-process` (módulo `tracker_stamp` y/o `refine_item`), filtrables; sin `--test` bash crudo como único gate.

Oráculo de ejecución (fase Tekton/Argos; no inventar aquí):

```text
sddia-qa run-cargo-test -- -p execute-process --lib <filtro seal|refine|tracker_stamp>
→ 0 fallos
```

### L4 — Higiene (AC-3)

- `sddia-qa verify-compiled-capsules --json` → `success: true`, `stale_count: 0`.
- `0` violaciones DA-2 en el diff de la rama.

## Criterios de aceptación

| ID | Criterio | Oráculo |
|----|----------|---------|
| **AC-1** | Sin carrera de sobrescritura: sealed + transición a Todo preservan frontmatter/evidencia; transición remota no reescribe description obsoleta. | Review L727–L767 / L598 / L1088 + T1–T3 |
| **AC-2** | Vacunas `--lib` preservan `todo` + `refined` + `refinement_execution_id` + locked sin regresión a `pending`. | `sddia-qa run-cargo-test` filtrado |
| **AC-3** | Cápsulas compiladas verdes; 0 DA-2. | `verify-compiled-capsules --json` + gate DA-2 |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/handlers/refine_item/run.rs` | Asegurar call site remoto: un write `sealed` + seal-at-origin sin segundo write de description. Ajuste de firma solo si L2 lo exige. |
| `SddIA/engine/execute-process/src/engine/handlers/tracker_stamp.rs` | L2: Skip sync description en camino `seal_refined_todo_at_origin`; tests T1–T3. |
| `SddIA/engine/execute-process/src/engine/item_lifecycle_frontmatter.rs` | **Sin cambio semántico requerido** (`yaml_patch_refinement_refined` ya fija `tracker_column: todo`). |

## Fuera de alcance

- Renderer DoR de `mayeuta`.
- Saneamiento retroactivo de issues ya en `Done` con `refinement: pending`.
- Reabrir semántica de `stamp_event` para `PBI_Refined`/`HU_Refined` (ya no-op «sellado en origen»).
- Semillas `docs/todos/` (solo Cumulo / `Kaizen_Alert_Required`).
- Reescritura íntegra de `_agent_handoff.md`.

## Riesgos / no-regresión

- Callers de `stamp_todo_transition` distintos de refine: si se cambia el default a Skip, podrían dejar markdown local/remoto sin `tracker_column: todo` cuando nadie escribió description antes — por eso el Skip debe ser **explícito** en seal-at-origin refine, no global silencioso.
- File-sink de `seal_refined_todo_at_origin` debe seguir estampando columna en fichero (tests existentes `tracker_column: todo`); no romper provider `file`.
- Lab outbound / mocks de Linear: actualizar asserts si contaban un segundo `update_issue_description`.

## Dependencias

- AUT-194 — evidencia empírica del síntoma en `refine-item` (related; no reabrir su alcance PPR).
- Contrato frontmatter AUT-5 / MAN-14 — `tracker_column` vs `refinement`.

## Evidencia locked

`.SddIA/workspaces/refine-item`; `refine_item/run.rs` L727–L767; `tracker_stamp.rs` L160–L188, L598, L1062–L1103 / L1088; `yaml_patch_refinement_refined`; `seal_refined_todo_at_origin`; `stamp_todo_transition`; `sync_item_tracker_column_remote`; `update_issue_description`; `item.refined.md`; AUT-194; EXEC `ffa58aa5-1d80-4d98-91bc-a940445c5e1b`; `document_id` `PBI-CORE-REFINE-ITEM-LINEAR-SEAL-RACE`.
