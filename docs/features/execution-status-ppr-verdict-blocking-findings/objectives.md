---
feature_name: execution-status-ppr-verdict-blocking-findings
created: "2026-12-23"
updated: "2026-12-23"
process: feature
branch_name: feat/execution-status-ppr-verdict-blocking-findings
persist_ref: docs/features/execution-status-ppr-verdict-blocking-findings
pbi_ref: AUT-336
document_id: PBI-CORE-QA-PPR-BLOCKING-FINDINGS
execution_id: "11980d40-d770-4e6f-9fe2-7b04f4035b53"
refinement_execution_id: "2c196db6-26f5-4753-8f16-a29b27108877"
norm_ref: features-documentation-pattern
status: requisitos-estabilizados
mayeuta_verdict: ok
laudo: execution-status-ppr-verdict-blocking-findings-additive-da2
phase: Estabilización de Requisitos
agents: mayeuta
depends_on:
  - AUT-335
---

# Objetivos — execution-status-ppr-verdict-blocking-findings

## Misión

Extender `sddia-qa execution-status --json --execution-id <ID>` para que, cuando la ejecución consultada esté `blocked` o `failed` y disponga de reporte estructurado de fases en su `workspace_path`, proyecte de forma sanitizada (DA-2) los campos `verdict`, `blocked_phase` y `blocking_findings` (o `null` / `[]` si no aplican) dentro del contrato JSON de salida.

**Por qué:** tras AUT-335 los PPR `cli-detach` ya existen en `active-executions.json` con `workspace_path` y estado `blocked`/`failed`, pero `execution-status` solo devuelve `entry` + `lifecycle`. `runtime-proofs-status` solo lee `qa-attestation/1.0` emitida tras aprobación. Diagnosticar un PPR bloqueado empuja a lecturas manuales de `.SddIA/workspaces/…` (`CONTRABANDO_SUSTRATO`). El PPR vivo `007d8393-a74b-43f0-85e0-ed771efcd3cd` está `blocked` en `Pre-check CI remoto` **sin** `verdict.json`; el diagnóstico debe salir del reporte estructurado, no de `detached.log`.

## Punto objetivo

> **O-QA-PPR-BLOCK:** Una llamada `sddia-qa execution-status --json --execution-id <ID>` diagnostica un PPR `blocked`/`failed` con `verdict`, `blocked_phase` y `blocking_findings` sanitizados, sin leer sustrato a mano; el payload vigente se conserva; `--lib` verde; cápsulas saneadas.

## Alcance

| Dentro | Fuera |
|--------|-------|
| Proyección aditiva en `execution-status` de `verdict`, `blocked_phase`, `blocking_findings` | Nuevo subcomando QA |
| Aplicar cuando `status` ∈ {`blocked`,`failed`}; centinelas `null` / `[]` si no aplica | Extender `runtime-proofs-status` |
| Fuente: reporte estructurado bajo `workspace_path` (+ ReviewVerdictDto si existe) | Lectura de `detached.log` |
| Caso rector `pull-request-review`; misma regla para cualquier ejecución indexada `blocked`/`failed` | Reabrir indexación AUT-335 |
| Sanitización DA-2 (0 rutas absolutas de host) | Volcar `execution_report` / `body_markdown` / `remote_ci_checks` |
| Tests `--lib` TempDir + regresión `aut290_*` / `aut330_*` | Mutar índice, workspace o Git desde `execution-status` |
| Invariante cápsulas post-forja (sin conteo numérico mágico) | Materializar PBI en `docs/todos/` |

## Objetivos medibles

| ID | Objetivo | Criterio |
|----|----------|----------|
| **O1** | Proyección aditiva de diagnóstico en `execution-status` | AC-1 |
| **O2** | Centinelas cuando no aplica o no hay reporte | AC-2 |
| **O3** | 0 rutas absolutas de host en JSON | AC-3 |
| **O4** | Diagnóstico PPR sin contrabando de sustrato | AC-4 |
| **O5** | Oráculo `--lib` + regresión | AC-5 |
| **O6** | Cápsulas saneadas | AC-6 |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1** | `sddia-qa execution-status --json --execution-id <ID>` sobre una ejecución `blocked` o `failed` con reporte estructurado en `workspace_path` incluye `verdict`, `blocked_phase` y `blocking_findings` además de `entry` y `lifecycle`. |
| **AC-2** | Si no hay reporte estructurado o el campo no aplica, `verdict` y `blocked_phase` son `null` y `blocking_findings` es `[]`. |
| **AC-3** | El JSON de salida tiene 0 rutas absolutas de host (DA-2). |
| **AC-4** | Diagnosticar un PPR `blocked`/`failed` no requiere lectura manual de `.SddIA/workspaces/` ni de `detached.log`. |
| **AC-5** | Tests `--lib` de `sddia-qa` cubren proyección de `verdict` / `blocked_phase` / `blocking_findings` (con y sin `verdict.json`) e invariante 0 DA-2; regresión `aut290_*` / `aut330_*` intacta. |
| **AC-6** | `binary_count` igual a `crate_count`, `stale_count` 0, `missing_count` 0, `success` true; prohibido fijar un conteo numérico de binarios. |

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Tracker | **AUT-336** (Linear; canal `.SddIA/state/tracker-outbound/AUT-336.jsonl`) |
| Semilla | **PBI-CORE-QA-PPR-BLOCKING-FINDINGS** refinada (`refine-item` `2c196db6-26f5-4753-8f16-a29b27108877`, verdict `refined`) |
| Dependencia | **AUT-335** — `validacion.md` **APTO**; PPR indexados con `workspace_path` |
| Hueco vivo | `execution_status.rs` L105–L119 emite `entry`+`lifecycle`; stdout vivo de `007d8393…` confirma `status: blocked` sin los tres campos |
| Caso pre-F5 | Workspace PPR `007d8393…` solo tiene `execution_report.json`; fase `Pre-check CI remoto` / `blocked` / `friction_id: remote_ci_checks_pending` |
| Caso post-F5 | `verdict.json` ReviewVerdictDto aporta `verdict` + `blocking_findings` |
| Contraste | `runtime-proofs-status` no cubre PPR bloqueado (attestation post-aprobación) |
| Baseline vivo | `f43028b047c1b5abcadaba25088c9cd3125da416` (`main` / rama feature); semilla contrastaba `12a1af3a` |
| Clarificaciones | `clarify.md` (laudos L-*; veredicto **ok**) |
| Continuidad | Dedalo: `spec.md` / `plan.md` |
| `execution_id` | `11980d40-d770-4e6f-9fe2-7b04f4035b53` |

## No objetivos

- Extender `runtime-proofs-status` o reabrir el contrato de attestation.
- Reabrir AUT-335 / indexación `cli-detach`.
- Mutar el proceso `pull-request-review` o `accept-pr`.
- Alterar flags `lifecycle` ya alineados (AUT-330).
- Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos.

## Dependencias

- **AUT-335** — PPR `cli-detach`/residual indexados con `workspace_path`.
- Índice `.SddIA/state/active-executions.json` / `lookup_active_execution`.
- Reportes estructurados de workspace (`execution_report.json`, `phase_reports.json`, `verdict.json`).
- Sanitización DA-2 vigente de `execution-status`.
- Norma `features-documentation-pattern`.
- Clarificaciones canónicas: `clarify.md`.

## Ley aplicada

- Norma `features-documentation-pattern` (un `.md` por fase + frontmatter)
- Proceso `feature`; Git exclusivamente vía `skill:git-manager`
- Jerarquía: Acción → Agente → Skill → Tools
- Tracker Linear: cierre documental sin fichero nuevo en `docs/todos/`
- Clarificaciones canónicas: `clarify.md`
