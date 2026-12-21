---
feature_name: pr-ci-status-state-head-oid
created: "2026-12-21"
updated: "2026-12-21"
process: feature
branch_name: feat/pr-ci-status-state-head-oid
persist_ref: docs/features/pr-ci-status-state-head-oid
pbi_ref: AUT-314
document_id: AUT-314
uuid: c7e4a91b-3f28-4d6a-9b15-8a2e6f0d4c73
execution_id: "6ff11c3a-928c-47cd-81f8-5a5440006065"
refinement_execution_id: "9aee1fcb-ecb0-4983-9af7-3f1192fdbc67"
norm_ref: features-documentation-pattern
status: requisitos-estabilizados
mayeuta_verdict: ok
laudo: pr-ci-status-remote-ci-state-head-oid-no-bypass
phase: Estabilización de Requisitos
agents: mayeuta
depends_on: []
---

# Objetivos — pr-ci-status-state-head-oid

## Misión

Exponer **`pr_state`**, **`head_ref_oid`** y **`merge_commit_oid`** en **`RemoteCiAssessment`** y en el JSON de **`sddia-qa pr-ci-status --json`**, ampliando la consulta `gh pr view` a `state,headRefOid,mergeCommit,statusCheckRollup`, para retirar el bypass provisional `gh pr view` en el cierre F3 al decidir entre `MERGED_EDA` y `accept-pr`.

**Por qué:** hoy `assess_remote_pr_ci` solo pide `statusCheckRollup` y el assessment/JSON F3 no transporta estado de PR ni OIDs de head/merge. Sin esos campos, el operador/IDE debe reconsultar `gh` a mano (fricción `[BYPASS_PROVISIONAL_IDE]` en 6/7 PBIs del ciclo `2026-12-P`).

## Punto objetivo

> **O-AUT-314:** `pr-ci-status --json` y `RemoteCiAssessment` incluyen `pr_state` / `head_ref_oid` / `merge_commit_oid` (aditivos sobre `ci_green`/`blocked`/`checks`); la consulta `gh` pide los cuatro campos; tests unitarios + 0 DA-2; cápsulas KA-TOR-01 saneadas; `0` bypasses F3 `gh pr view` por PBI.

## Alcance

| Dentro | Fuera |
|--------|-------|
| Ampliar `--json` de `assess_remote_pr_ci` a `state,headRefOid,mergeCommit,statusCheckRollup` | Nuevos subcomandos / flags CLI F3 |
| Campos `pr_state`, `head_ref_oid`, `merge_commit_oid` en struct + `assessment_json` | Romper/renombrar `ci_green`/`blocked`/`checks` |
| Tests unitarios en ambos módulos locked | Redesign de resolución de rama/PR o proofs EDA |
| Retrocompat del JSON existente; 0 DA-2 | Sustituir transporte `gh` por API REST/SDK |
| KA-TOR-01 sin conteo mágico de binarios | Materializar PBI en `docs/todos/` |

## Objetivos medibles

| ID | Objetivo | Criterio |
|----|----------|----------|
| **O1** | Consulta `gh` ampliada | AC-1 |
| **O2** | Struct con state/OIDs | AC-2 |
| **O3** | JSON F3 aditivo | AC-3 |
| **O4** | Tests + DA-2 limpio | AC-4 |
| **O5** | Cápsulas saneadas | AC-5 |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1** | `assess_remote_pr_ci` solicita `state,headRefOid,mergeCommit,statusCheckRollup` vía `gh pr view --json`. |
| **AC-2** | `RemoteCiAssessment` expone `pr_state`, `head_ref_oid` y `merge_commit_oid` poblados desde la respuesta `gh`. |
| **AC-3** | `pr-ci-status --json` incluye esos tres campos bajo `pr_ci` sin eliminar `ci_green`/`blocked`/`checks`/`pr_url`/`friction_id`. |
| **AC-4** | Tests unitarios en `accept_pr_remote_ci.rs` y `pr_ci_status.rs` cubren los campos nuevos; salida sin fugas DA-2. |
| **AC-5** | `binary_count` igual a `crate_count`, `stale_count` 0, `missing_count` 0, `success` true; prohibido fijar un conteo numérico de binarios. |

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Tracker | **AUT-314** (Linear; canal `.SddIA/state/tracker-outbound/AUT-314.jsonl`) |
| Semilla | Kaizen refinada (`refine-item` `9aee1fcb-…`, verdict `refined`) |
| Hueco vivo | `--json statusCheckRollup` + assessment sin state/OIDs → bypass IDE |
| Superficie | `accept_pr_remote_ci.rs`, `pr_ci_status.rs` |
| Baseline DoR | `8ef775ac` |
| Clarificaciones | `clarify.md` (laudos L-*; veredicto **ok**) |
| Continuidad | Dedalo: `spec.md` / `plan.md` |
| `execution_id` | `6ff11c3a-928c-47cd-81f8-5a5440006065` |

## No objetivos

- Reescribir F3 (`pr-ci-status`) más allá de exponer los tres campos.
- Cambiar la semántica de `ci_green` / `blocked` / fricciones de rollup.
- Sustituir `gh`/`invoke_shell_executor` por otro cliente GitHub.
- Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos.

## Dependencias

- Ninguna bloqueante (`depends_on: []`).
- SSOT vivo: `accept_pr_remote_ci.rs`, `pr_ci_status.rs`.
- Norma `features-documentation-pattern`.
- Clarificaciones canónicas: `clarify.md`.

## Ley aplicada

- Norma `features-documentation-pattern` (un `.md` por fase + frontmatter)
- Proceso `feature`; Git exclusivamente vía `skill:git-manager`
- Jerarquía: Acción → Agente → Skill → Tools
- Tracker Linear: cierre documental sin fichero nuevo en `docs/todos/`
- Clarificaciones canónicas: `clarify.md`
