---
feature_name: ppr-ci-gate-details-url
created: "2026-12-22"
updated: "2026-12-22"
process: feature
branch_name: feat/ppr-ci-gate-details-url
persist_ref: docs/features/ppr-ci-gate-details-url
pbi_ref: AUT-331
tracker_ref: AUT-331
document_id: AUT-331
uuid: a8f3c21e-9d47-4b6a-8e15-2c70f4d91a63
execution_id: "b781e90d-fb29-418f-bff6-fe24a01029da"
refinement_execution_id: "0891ec77-52e4-4c87-a20e-bffc12323942"
norm_ref: features-documentation-pattern
status: requisitos-estabilizados
mayeuta_verdict: ok
laudo: ppr-ci-gate-pre-llm-and-details-url
phase: Estabilización de Requisitos
agents: mayeuta
depends_on: []
type: kaizen
size: S
priority: high
---

# Objetivos — ppr-ci-gate-details-url

## Misión

Evaluar el **CI remoto** de `pull-request-review` **antes** de invocar agentes LLM de revisión, y exponer **`details_url`** (y **`workflow_name`** si el rollup lo trae) en cada objeto de **`checks[]`**, conservando el gate vigente en `ppr-handoff-accept-pr`.

**Por qué:** hoy `assess_for_accept_merge` en PPR solo corre en el handoff final, después de Triaje documental, Triaje técnico, Certificación RBAC y Veredicto. Si el CI remoto ya está en rojo o pendiente (`remote_ci_checks_failed` / `remote_ci_checks_pending`), el LLM de revisión gasta ~300 s y tokens para un merge que el gate bloqueará. Además, `checks[]` se aplana a `name`/`status`/`conclusion` y omite `detailsUrl`/`workflowName`, de modo que un `CI_ROJO` obliga a diagnóstico externo; `sddia-qa pr-ci-status --json` hereda esa omisión.

## Punto objetivo

> **O-AUT-331:** PPR corta antes del LLM cuando el assessment remoto está failed o pending (0 invocaciones LLM de revisión); el handoff sigue gateando; `checks[]` y `pr-ci-status --json` exponen `details_url`/`workflow_name` sin romper `name`/`status`/`conclusion`; cápsulas saneadas sin conteo mágico.

## Alcance

| Dentro | Fuera |
|--------|-------|
| Pre-check `assess_for_accept_merge` + `resolve_lab_skip_remote_pr_ci` antes del LLM de revisión | Sustituir o retirar el gate de `ppr-handoff-accept-pr` |
| Cortocircuito ante `remote_ci_checks_failed` y `remote_ci_checks_pending` (0 LLM) | Polling/espera hasta CI verde |
| Propagar `details_url` / `workflow_name` en `checks[]` si vienen en `statusCheckRollup` | Renombrar o eliminar `name`/`status`/`conclusion` |
| Herencia automática en `sddia-qa pr-ci-status --json` | Nuevos subcomandos F3 o cambio de transporte `gh` |
| Conservar skip lab del gate remoto | Relajar merge de `accept-pr` |
| Tests unitarios + suite crates + KA-TOR-01 | Materializar PBI en `docs/todos/` |

## Objetivos medibles

| ID | Objetivo | Criterio |
|----|----------|----------|
| **O1** | Gate CI remoto pre-LLM | AC-1 |
| **O2** | 0 LLM si CI failed/pending | AC-2 |
| **O3** | Gate de handoff conservado | AC-3 |
| **O4** | `details_url` / `workflow_name` en checks | AC-4 |
| **O5** | Tests unitarios de ambos módulos | AC-5 |
| **O6** | Suite + cápsulas saneadas | AC-6 |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1** | `pull-request-review` evalúa `assess_for_accept_merge` (respetando `resolve_lab_skip_remote_pr_ci`) antes de invocar agentes LLM de revisión. |
| **AC-2** | Ante `remote_ci_checks_failed` o `remote_ci_checks_pending`, el cortocircuito pre-LLM deja 0 invocaciones LLM de revisión. |
| **AC-3** | El gate vigente en `ppr-handoff-accept-pr` se conserva. |
| **AC-4** | `checks[]` de `accept_pr_remote_ci` y `sddia-qa pr-ci-status --json` preserva `details_url` cuando el rollup trae `detailsUrl`, y `workflow_name` cuando trae `workflowName`, manteniendo `name`/`status`/`conclusion`. |
| **AC-5** | Tests unitarios en `accept_pr_remote_ci.rs` verifican preservación de `details_url` y 0 roturas en casos existentes; tests en `pull_request_review.rs` verifican el cortocircuito pre-LLM. |
| **AC-6** | `cargo test -p execute-process -p sddia-qa` en verde; `binary_count` igual a `crate_count`, `stale_count` 0, `missing_count` 0, `success` true; prohibido fijar un conteo numérico de binarios. |

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Tracker | **AUT-331** (Linear; canal `.SddIA/state/tracker-outbound/AUT-331.jsonl`) |
| Semilla | Kaizen refinada (`refine-item` `0891ec77-52e4-4c87-a20e-bffc12323942`, verdict `refined`) |
| Dependencias | ninguna (`depends_on: []`) |
| Hueco vivo | Gate CI solo en `ppr-handoff-accept-pr`; `checks.push` sin `detailsUrl`/`workflowName` |
| Superficie | `pull_request_review.rs`, `accept_pr_remote_ci.rs`; consumo F3 `pr_ci_status.rs` |
| Relacionado | AUT-146 (gate CI remoto), AUT-314 (state/OIDs en assessment; no cierra este hueco) |
| Baseline DoR | `ef177fb4` (semilla); hueco reconfirmado en árbol vivo |
| Clarificaciones | `clarify.md` (laudos L-*; veredicto **ok**) |
| Continuidad | Dedalo: `spec.md` / `plan.md` |
| `execution_id` | `b781e90d-fb29-418f-bff6-fe24a01029da` |

## No objetivos

- Sustituir el gate de handoff PPR o el de Fusión Soberana de `accept-pr`.
- Esperar a que CI pase de pending a green dentro de la revisión.
- Reescribir F3, flags CLI o el cliente `gh`.
- Cambiar la semántica de `ci_green` / `blocked` más allá del pre-check y de los campos aditivos de `checks[]`.
- Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos.

## Dependencias

- Ninguna bloqueante (`depends_on: []`).
- SSOT vivo: `accept_pr_remote_ci.rs`, `pull_request_review.rs`, `pr_ci_status.rs`.
- Norma `features-documentation-pattern`.
- Clarificaciones canónicas: `clarify.md`.

## Ley aplicada

- Norma `features-documentation-pattern` (un `.md` por fase + frontmatter)
- Proceso `feature`; Git exclusivamente vía `skill:git-manager`
- Jerarquía: Acción → Agente → Skill → Tools
- Tracker Linear: cierre documental sin fichero nuevo en `docs/todos/`
- Clarificaciones canónicas: `clarify.md`
