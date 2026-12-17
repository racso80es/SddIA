---
feature_name: aut-280
created: "2026-12-17"
process: bug-fix
phase: execution
branch_name: fix/aut-280
persist_ref: docs/fixes/aut-280
tracker_ref: AUT-280
execution_id: "37b84620-1d25-463b-b937-10fc3526c3de"
agent: tekton
status: implemented
norm_ref: features-documentation-pattern
related:
  - AUT-176
friction:
  - DOC_COHERENCE
  - FRICTION_AC_PARTIAL
---

# Implementation — AUT-280: restringir `scan_ac_matrix_body` a columna de estado

## Resumen

`scan_ac_matrix_body` evalúa `forbidden_ac_status_token` solo en la columna de veredicto. El helper `is_ac_status_header_cell` acepta primer token `RESULTADO`, `ESTADO`, `VEREDICTO` o `STATUS` (cubre sufijos como `Estado Tekton`). Sin cabecera reconocible, o con índice fuera de rango, el fallback fail-closed recorre `cells[1..]`. Las listas `- AC-n:` no cambian.

## Superficies

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/apto_coherence.rs` | `is_ac_status_header_cell` (L918–L936), `is_md_table_separator_row`, tablas en `scan_ac_matrix_body` (L946–L1003); vacunas `aut280_*` |
| `docs/fixes/aut-280/` | `spec.md` (Dedalo), este doc, `execution.md` |

## Decisiones

| ID | Hecho |
|----|-------|
| D1 | Primer token de cabecera en la lista blanca de veredicto |
| D2 | `status_col` por tabla; filas con id AC/CA leen solo ese índice |
| D3 | Columna ausente o índice inválido: loop `cells[1..]` |
| D4 | Reset de `status_col` al salir del bloque de tabla |
| D5 | Listas intactas |
| D6 | Vocabulario de tokens y `FRICTION_AC_PARTIAL` sin cambio |

## Tests

| ID | Expectativa |
|----|-------------|
| `aut280_descriptive_cell_fail_token_with_resultado_apto_passes` | Celdas de criterio/evidencia con token de fallo y veredicto apto: sin fricción |
| `aut280_resultado_*_still_blocks` | Token de fallo en la columna de veredicto: `FRICTION_AC_PARTIAL` |
| `aut280_estado_header_two_col_still_blocks` | Cabecera `Estado` a dos columnas: sigue bloqueando |
| `aut280_no_status_header_fail_closed_scans_all` | Sin cabecera de veredicto: el fallback sigue bloqueando |

`plan.md` no se emite: el spec lo declara fuera de alcance.
