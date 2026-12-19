---
feature_name: aut-289
created: "2026-12-19"
process: bug-fix
branch_name: fix/aut-289
persist_ref: docs/fixes/aut-289
pbi_ref: AUT-289
tracker_ref: AUT-289
execution_id: "41cbc2df-141d-4bc9-92d5-c7d9707bf632"
---
# Implementación — AUT-289

## L1 — `compute_rework` scope por `tracker_ref`

En `SddIA/engine/sddia-telemetry-rollup/src/engine/rework.rs`:

- `seen_process: HashSet<&str>` → `HashSet<(&str, &str)>` con clave `(tracker_key, process_name)`.
- `tracker_key` = `tracker_ref` no vacío, o `""` (None/`""` comparten bucket untracked).
- Firma pública `(i64, i64, f64)`, unión fail/block ∪ rerun, dedupe `execution_id` y early-return con `total_duration_ms == 0` **inalterados**.
- Comentario L-REWORK: re-ejecución de `process_name` acotada por `tracker_ref`.

Efecto: ByWindow deja de inventar rework cruzado entre trackers; ByTrackerRef / subconjuntos sin cambio observable.

## L2 — Coherencia top-level ↔ `by_tracker_ref`

En `window.rs` (`build_window_report`):

- Tras L1, `compute_rework(&runs)` sobre la lista plana ya es tracker-aware → top-level correcto.
- Invariante: `rework_duration_ms` == Σ `by_tracker_ref[*].rework_duration_ms` + rework(untracked).
- `aut209_window_enrichment_fields`: expect global **50** (antes 80; falso positivo AUT-208).
- `duration_ms_total` / percentiles / pareto / llm **sin cambio**.

## L3 — Vacunas

| ID | Test | Oráculo |
|----|------|---------|
| O-1 | `aut289_window_rework_scoped_by_tracker_ref` | fail A=50; Completed B no entra |
| O-2 | `failed_counts_once_even_if_rerun` / `rework::` | intra-ítem sin regresión |
| O-3 | `aut289_top_level_matches_by_tracker_sum` | top-level == Σ tracker + untracked |
| O-4 | `aut289_untracked_bucket_rerun` (rework + window) | None/`""` rerun; fuera de `by_tracker_ref` |
| O-5 | filtro `aut289` (+ `aut209` / `rework::`) | suite verde |

## Touchpoints

| Superficie | Cambio |
|------------|--------|
| `SddIA/engine/sddia-telemetry-rollup/src/engine/rework.rs` | L1 + tests unitarios scope |
| `SddIA/engine/sddia-telemetry-rollup/src/engine/window.rs` | L2 assert AUT-209 + `aut289_*` |
| `types/report.rs` / adapters / daily rollup | **Sin cambio** de schema |
