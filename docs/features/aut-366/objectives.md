---
feature_name: aut-366
created: "2026-12-31"
updated: "2026-12-31"
process: feature
purpose: Objetivos estabilizados AUT-366 — telemetría de refine-item en el ledger diario y proyección verdict/open_questions/brief en execution-status
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/aut-366
persist_ref: docs/features/aut-366
pbi_ref: AUT-366
tracker_ref: AUT-366
execution_id: "94ebb9e8-3a8b-4f0e-83f5-b1fd7429c90f"
refinement_execution_id: "ceaaf32d-88a0-432c-be00-99c3dc1e63c5"
norm_ref: features-documentation-pattern
value_class: OBSERVABILIDAD
effort_est: S
priority: medium
mayeuta_verdict: ok
depends_on:
  - AUT-336
---

# Objetivos — aut-366

## Misión

Cerrar el punto ciego de observabilidad de `refine-item`: que cada ejecución cerrada deje registro en el ledger diario de telemetría y que `sddia-qa execution-status` permita conocer el resultado del refinamiento (`verdict`, `open_questions`, metadatos mínimos de `brief`) sin leer el workspace a mano.

## Objetivos

| ID | Objetivo | Métrica |
|----|----------|---------|
| O-1 | `refine-item` emite su registro al ledger diario reutilizando el peaje existente (`execution_id`, `tracker_ref`, `status`, `duration_ms`, `llm_usage` si hay evidencia de adaptador) | `sddia-qa telemetry-execution --execution-id <ID> --json` → `success: true`, 0 `NOT_FOUND` para ejecuciones cerradas tras el despliegue |
| O-2 | `execution-status` proyecta `verdict`, `open_questions` y `brief` (whitelist `item_ref`/`item_type`/`tracker_ref`) para `refine-item` en cualquier estado con workspace legible | `verdict` y `open_questions` no nulos en refine-item con workspace materializado |
| O-3 | Proyección aditiva sin romper AUT-336 ni contratos vigentes | Procesos distintos de refine-item sin cambios (salvo `open_questions: null`, `brief: null`); regresión `aut290_*`/`aut330_*`/`aut336_*`/`aut345_*` verde |
| O-4 | Calidad y gobernanza | `--lib` verde con `RUSTFLAGS="-Dwarnings"` en `execute-process` y `sddia-qa`; 0 rutas absolutas (DA-2); `verify-compiled-capsules` con `binary_count == crate_count`, `stale_count: 0`; Barrera P7 |

## Alcance

Dentro:

- `SddIA/engine/execute-process/src/engine/mod.rs` (rama `refine-item`, L293–L295) y/o `handlers/refine_item/` para enganchar el peaje.
- `SddIA/tools/sddia-qa/src/execution_status.rs` (lector RO de `verdict.json` / `brief.json` de refine-item; nuevas claves `open_questions` y `brief`).
- Manifiesto `io_contracts` de `execution-status` si cambia el `$id`.

Fuera:

- Backfill histórico del ledger.
- `refine-pbi` / `refine-hu` (stubs de renombrado).
- Cambios a ReviewVerdictDto (`sddia.agent.review-verdict`) o a `load_review_verdict`.
- Relajar L-WHEN de AUT-336 para otros procesos.
- `runtime-proofs-status`; mutación de índice o workspaces; semillas en `docs/todos/`.

## Criterios de aceptación

AC-1 a AC-7 en `clarify.md` (D4).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
- `features-documentation-pattern`; tracker Linear sin copia en `docs/todos/`.
