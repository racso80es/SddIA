---
feature_name: aut-289
created: "2026-12-19"
process: bug-fix
phase: design
branch_name: fix/aut-289
persist_ref: docs/fixes/aut-289
pbi_ref: AUT-289
tracker_ref: AUT-289
priority: high
effort_est: S
value_class: HIGIENE
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - AUT-164
  - AUT-209
  - AUT-248
  - AUT-249
friction:
  - CROSS_TRACKER_REWORK_FALSE_POSITIVE
execution_id: "41cbc2df-141d-4bc9-92d5-c7d9707bf632"
---
# Spec — AUT-289: agrupar `rework_duration_ms` por `tracker_ref` en window rollup

Entrada: `objectives.md` + semilla orquestador + código vivo (`rework.rs`, `window.rs`, DTOs `report.rs`).
Fix quirúrgico en L-REWORK del crate `sddia-telemetry-rollup`. **No** se emite `plan.md`: sin blueprint genómico ni mutación de proceso; `bug-fix` no exige plan; este `spec.md` es contrato suficiente para Tekton.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión / `persist_ref` / `execution_id` / `branch_name` / proceso alineados |
| Semilla orquestador | OK — agrupar `rework_duration_ms` por `tracker_ref` en `build_window_report` (`rework.rs:15-34`, `window.rs:170-206`) |
| Código vivo | OK — anclas abajo; tipado en HEAD de diseño |
| Precedentes | OK — AUT-164 (rollup ProcessExecutionTelemetry); AUT-209 (`by_tracker_ref` + test `aut209_window_enrichment_fields`); AUT-248/249 (idempotencia daily rollup) |
| `plan.md` | **No emitido** — 2 touchpoints (`rework.rs`, `window.rs`) + vacunas; sin proceso nuevo |

Nota MCP 1×N: `fs_*` materializa bajo el `project_root` del piloto. Este `spec.md` se proyecta a `docs/fixes/aut-289` (PersistKind::Fix). No editar `_agent_handoff.md`.

## Problema

En consultas **ByWindow**, el rework top-level se calcula sobre la lista plana de runs. La detección de re-ejecución (`seen_process`) clave **solo** por `process_name`, cruzando `tracker_ref` distintos. El primer `feature` de AUT-B se marca como rework solo porque AUT-A ya ejecutó `feature` en la misma ventana.

Estado tipado (pre-fix):

| Pieza | Hecho verificado |
|-------|------------------|
| `compute_rework` ≈L15–48 | `seen_process: HashSet<&str>` = `process_name`; fail/block ∪ rerun → `rework_ids`; suma `duration_ms` de esos ids |
| `build_window_report` ≈L170–206 | Llama `compute_rework(&runs)` sobre **todos** los runs de la ventana, luego `build_by_tracker_ref` |
| `build_by_tracker_ref` ≈L147–168 | Agrupa por `tracker_ref` no vacío y llama `compute_rework` **por subconjunto** — semántica correcta por ítem |
| `TrackerRefWindowSummaryDto` | Ya expone `rework_duration_ms` / `rework_ratio` por tracker |
| Test `aut209_window_enrichment_fields` | Fixture 3 runs / 2 trackers; aserta `report.rework_duration_ms == 80` (**codifica el falso positivo**: Failed AUT-209=50 + Completed AUT-208=30 contado como rerun) |
| Consulta ByTrackerRef (`item.rs`) | Un solo tracker → no expone el hueco; `compute_rework` sigue válido ahí |

Cadena defectuosa:

```text
ventana [since, until]
  run01 AUT-209 feature Completed 100ms
  run02 AUT-209 feature Failed     50ms   → rework (fail) ✓
  run03 AUT-208 feature Completed  30ms   → rework (rerun process_name) ★ falso

compute_rework(all)
  seen_process = {"feature"} tras run01
  run03 is_rerun=true aunque tracker distinto
  → rework_duration_ms top-level = 80

build_by_tracker_ref
  AUT-209.rework = 50
  AUT-208.rework = 0
  suma = 50  ≠  top-level 80   ★ inconsistencia
```

## Reproducción (locked)

```text
# Oráculo unitario (crate sddia-telemetry-rollup)
# Fixture (mismo shape que aut209_window_enrichment_fields):
#   AUT-209: Completed 100 + Failed 50  (mismo process_name)
#   AUT-208: Completed 30               (mismo process_name, otro tracker)
#
# Pre-fix:
#   build_window_report(...).rework_duration_ms == 80  (falso positivo)
#   by_tracker_ref["AUT-209"].rework_duration_ms == 50
#   by_tracker_ref["AUT-208"].rework_duration_ms == 0
#
# Post-fix:
#   rework_duration_ms top-level == 50
#   by_tracker_ref invariante (50 / 0)
#   suma(by_tracker_ref.rework) + rework(untracked) == top-level
#
# Oráculo:
#   sddia-qa run-cargo-test -- -p sddia-telemetry-rollup --lib aut289
#   (+ regresión aut209 / rework::tests)
```

Anclas (Tekton ancla a símbolos; líneas = tipado al diseño):

| Zona | Rol |
|------|-----|
| `compute_rework` L15–48 (`rework.rs`) | ★ Scope de `seen_process` / re-ejecución por `tracker_ref` |
| `sort_for_rework` | Inalterado (orden started_at + execution_id) |
| `build_by_tracker_ref` ≈L147–168 | Conservar; ya agrupa bien; post-fix debe cuadrar con top-level |
| `build_window_report` ≈L170–206 | ★ Top-level rework coherente con agrupación por tracker (+ bucket untracked); actualizar vacuna AUT-209 |
| `ItemRollupReportDto` / `build_item_report` | No-regresión (un tracker) |
| tests `rework::tests` / `aut209_*` | Ajustar expectativa global; nuevas `aut289_*` |

## Causa raíz

1. **Clave incompleta de re-ejecución:** L-REWORK modela «re-ejecuciones `process_name`» sin acotar al ítem (`tracker_ref`). En ventana multi-tracker eso inventa rework cruzado.
2. **Doble camino divergente:** `by_tracker_ref` ya agrupa; el top-level de `build_window_report` no reutiliza esa semántica y queda inconsistente.
3. **Vacuna AUT-209 cristalizó el bug:** el assert `rework_duration_ms == 80` documenta el falso positivo como contrato.

## Solución (parche local; sin blueprint)

### L1 — `compute_rework` scope por `tracker_ref`

En `SddIA/engine/sddia-telemetry-rollup/src/engine/rework.rs` (`compute_rework`):

1. Sustituir `seen_process: HashSet<&str>` por una clave compuesta `(tracker_key, process_name)`:
   - `tracker_key` = `r.tracker_ref.as_deref().filter(|s| !s.is_empty()).unwrap_or("")` (None/vacío comparten bucket «untracked»).
2. Conservar la unión fail/block ∪ rerun y el dedupe por `execution_id` (`BTreeSet`).
3. Conservar early-return `(0,0,0.0)` si `total_duration_ms == 0`.
4. **No** cambiar la firma pública `(i64, i64, f64)`.
5. Comentario de módulo L-REWORK: documentar que la re-ejecución de `process_name` es **por `tracker_ref`** (bucket vacío para untracked).

Efecto: ByTrackerRef / subconjuntos de `build_by_tracker_ref` sin cambio observable; ByWindow deja de contaminar entre trackers.

### L2 — `build_window_report` coherencia top-level ↔ grupos

En `window.rs` (`build_window_report` ≈L170–206):

1. Tras L1, `compute_rework(&runs)` sobre la lista plana ya es tracker-aware → top-level correcto.
2. **Invariante obligatoria (vacuna):**
   - Sea `tracked_sum` = Σ `by_tracker_ref[t].rework_duration_ms`.
   - Sea `untracked` = runs con `tracker_ref` None/vacío; `untracked_rework` = `compute_rework(untracked).1`.
   - `report.rework_duration_ms == tracked_sum + untracked_rework`.
3. Opcional (misma PR si Tekton lo prefiere por claridad): derivar top-level rework **explícitamente** sumando grupos + bucket untracked en lugar de una sola pasada plana — debe ser numéricamente idéntico a L1.
4. Actualizar `aut209_window_enrichment_fields`: `report.rework_duration_ms` **50** (no 80); mantener asserts por tracker (150/50 en AUT-209).
5. `duration_ms_total` / percentiles / pareto / llm **inalterados** (no redefinir totales de duración).

### L3 — Vacunas

| ID | Oráculo |
|----|---------|
| O-1 | Dos trackers, mismo `process_name`, solo fail en A → top-level rework = duración del fail; B completed no entra |
| O-2 | Mismo tracker, dos runs mismo process → segundo (o fail) sigue contando como rework (no-regresión L-REWORK intra-ítem) |
| O-3 | Invariante: top-level `rework_duration_ms` == Σ `by_tracker_ref` + untracked |
| O-4 | Runs sin `tracker_ref`: reruns entre untracked siguen contando; no filtran a `by_tracker_ref` |
| O-5 | `cargo test -p sddia-telemetry-rollup --lib` filtro `aut289` (+ `aut209` / `rework::`) verde |

Nombres sugeridos: `aut289_window_rework_scoped_by_tracker_ref`, `aut289_top_level_matches_by_tracker_sum`, `aut289_untracked_bucket_rerun`.

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| AC-1 | En ventana multi-tracker, un Completed del tracker B con el mismo `process_name` que A **no** incrementa `rework_duration_ms` solo por colisión de nombre. |
| AC-2 | Fail/block y re-ejecuciones **dentro** del mismo `tracker_ref` siguen contando (L-REWORK intra-ítem). |
| AC-3 | `report.rework_duration_ms` == Σ `by_tracker_ref[*].rework_duration_ms` + rework del bucket untracked. |
| AC-4 | ByTrackerRef / tests `rework::` / item rollup sin regresión semántica. |
| AC-5 | `aut209_window_enrichment_fields` alineado al contrato corregido; vacunas O-1…O-5 verdes. |
| AC-6 | Sin `plan.md` / sin proceso nuevo / sin semillas en `docs/todos/` desde Tekton/Argos. |

## Touchpoints

| Superficie | Cambio |
|------------|--------|
| `SddIA/engine/sddia-telemetry-rollup/src/engine/rework.rs` | L1 clave `(tracker_key, process_name)`; comentario L-REWORK; tests si aplica |
| `SddIA/engine/sddia-telemetry-rollup/src/engine/window.rs` | L2 coherencia / assert AUT-209; L3 `aut289_*` |
| `types/report.rs` / adapters FS / daily rollup | **Sin cambio** de schema DTO |

## Fuera de alcance

- Redefinir `duration_ms_total`, percentiles, friction pareto o llm_usage.
- Cambiar schema JSON de `WindowRollupReportDto` / `TrackerRefWindowSummaryDto`.
- Idempotencia daily rollup (AUT-248/249) salvo si un oráculo de integración tumba por el delta numérico de rework en fixtures históricos — entonces actualizar fixture, no revertir L1.
- Semillas Kaizen / `docs/todos/` (solo Cúmulo / `Kaizen_Alert_Required`).

## Blueprint

No aplica (fix localizado en L-REWORK + window report). Cascada: Tekton → `implementation.md` / `execution.md`; Argos → `validacion.md`. **No** se materializa `plan.md`.

## Riesgos / no-regresión

| Riesgo | Mitigación |
|--------|------------|
| Tratar `None` y `""` distinto y partir untracked | Normalizar a `""` (AC-3 / O-4) |
| Romper expect 80 de AUT-209 | Actualizar assert + documentar en `implementation.md` |
| Doble conteo execution_id al sumar grupos | Grupos particionan runs; un run ∈ un solo bucket |
| Cambiar ratio con total_duration 0 | Conservar early-return existente |

## Orden de forja sugerido

1. Ola 0: capturar rojo `aut289` / expect corregido AUT-209 → `{persist_ref}/oracle-red.log` si procede.
2. L1 `compute_rework` + tests unitarios de scope.
3. L2 window + fix `aut209_*` + O-1…O-4.
4. Suite `-p sddia-telemetry-rollup --lib`; `implementation.md` / `execution.md`.

## Veredicto de diseño

**design-ready** — contrato quirúrgico suficiente; `plan.md` no requerido.
