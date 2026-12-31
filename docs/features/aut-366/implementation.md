---
feature_name: aut-366
process: feature
phase: Ejecución
agent: tekton
pbi_ref: AUT-366
execution_id: "94ebb9e8-3a8b-4f0e-83f5-b1fd7429c90f"
persist_ref: docs/features/aut-366
branch_name: feat/aut-366
updated: "2026-12-31"
---

# Implementación — AUT-366

## Cambios productivos

### execute-process (`handlers/refine_item/run.rs`)
- `Instant` al abrir `run`; tras flush final F1, `emit_refine_ledger` reutiliza `build_peaje_execution_telemetry` + `persist_execution_telemetry` (solo tramo ledger, sin `thermodynamic::run`).
- Estados terminales `completed` / `blocked` / `failed` → escritura; `awaiting_agents` → skip.
- Fail-soft: `data.execution_telemetry_ledger_error` relativizado; éxito del refine inalterado.
- Vacunas `aut366_refine_ledger_*` en `mod aut366_refine_ledger`.

### sddia-qa (`execution_status.rs`)
- Proyección aditiva refine-item: `load_refine_verdict`, `load_refine_brief`, integración en `success_payload` (`open_questions`, `brief`; schema `1.0.0`).
- Vacunas `aut366_refine_*` + `aut366_non_refine_unchanged`.

## Sin diff (spec)
`engine/mod.rs`, peaje completo, `sddia-io`, manifiesto `io_contracts`, `load_review_verdict`.

## Pendiente sellado (host)
Rebuild release `execute-process` + `sddia-qa`, `--seal-capsules`, `verify-compiled-capsules` hasta `stale_count: 0` (hoy `source_drift` en ambos).
