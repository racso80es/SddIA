---
feature_name: execution-status-ppr-verdict-blocking-findings
created: "2026-12-23"
updated: "2026-12-23"
process: feature
persist_ref: docs/features/execution-status-ppr-verdict-blocking-findings
pbi_ref: AUT-336
tracker_ref: AUT-336
document_id: PBI-CORE-QA-PPR-BLOCKING-FINDINGS
execution_id: "11980d40-d770-4e6f-9fe2-7b04f4035b53"
phase: Ejecución
agents: tekton
---

# Implementación — execution-status-ppr-verdict-blocking-findings

## Blast radius

| Área | Cambio |
|------|--------|
| `SddIA/tools/sddia-qa/src/execution_status.rs` | Proyección aditiva AUT-336: `verdict`, `blocked_phase`, `blocking_findings` |
| Resto del monorepo | Sin mutaciones productivas |

## Diseño aplicado (spec D-*)

- Superficie CLI inalterada: `execution-status --json --execution-id <ID>`.
- Centinelas fuera de `blocked`/`failed`: `null`, `null`, `[]`.
- Resolución RO de `workspace_path` con rechazo de `..` y escape del repo.
- Allowlist: `execution_report.json`, `phase_reports.json`, `verdict.json` (sin `detached.log`).
- Orden de reporte: `execution_report.phases[]` luego `phase_reports.json` array.
- DTO ReviewVerdictDto cuando `schema == sddia.agent.review-verdict`.
- Hallazgos sin DTO: `friction_id:`, `reason:`, `message:` desde la fase bloqueada/fallida elegida.
- `collect_execution_status` testeable sin `process::exit`.
- Schema emitido: `sddia.qa.execution-status.output/1.0.0` (aditivo).

## Vacunas

Prefijo `aut336_` en `--lib` (11 tests): PPR sin/con DTO, `failed`, `phase_reports.json`, centinelas, DA-2, skip `detached.log`, fases `skipped` sin ruido.