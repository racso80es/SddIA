---
feature_name: aut-242-friction-dedupe-filename-hash
created: "2026-12-13"
process: bug-fix
phase: design
branch_name: fix/aut-242-friction-dedupe-filename-hash
persist_ref: docs/fixes/aut-242-friction-dedupe-filename-hash
document_id: PBI-CORE-FRICTION-DEDUPE-FILENAME-HASH
tracker_ref: AUT-242
execution_id: "c2a614f1-0494-45ca-bfba-75084cb4fa82"
priority: high
effort_est: S
value_class: BLINDAJE
---

# Spec — AUT-242: acotar nombres de fichero en FsFrictionClusterDedupe

## Misión

Evitar `ENAMETOOLONG` (os error 36) en `mark_emitted` cuando `dedupe_key` / `raw_code` extensos generan rutas bajo `clusters/` que superan `NAME_MAX`, sin romper deduplicación determinista ni detección por solapamiento.

## Touchpoints

| Superficie | Cambio |
|------------|--------|
| `friction_dedupe_fs.rs` `path_for_key` / `mark_emitted` | Stem determinista (SHA-256 + prefijo truncado UTF-8); basename ≤ 200 bytes incl. `.json.tmp` |
| `friction_dedupe_fs.rs` `already_emitted` | Parseo `dedupe_key` resistente a `\|` en `raw_code` |
| `sddia-telemetry-rollup` tests | `aut242_*` en `TempDir` real |
| `Cargo.toml` | `sha2`, `tempfile` (dev) |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| AC-1 | Nombre de fichero determinista y acotado (< 255 / política 200 bytes) para claves largas |
| AC-2 | `already_emitted` / `mark_emitted` + overlap sin `split('\|')` frágil; ficheros cortos legados compatibles |
| AC-3 | Tests `--lib` `aut242_*` verdes; KA-TOR-01 limpio tras sellado; DA-2 |

Fuera de alcance: reordenar `kaizen.emit_signal` vs `mark_emitted` (salvo regresión observada).