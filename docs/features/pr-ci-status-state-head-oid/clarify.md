---
feature_name: pr-ci-status-state-head-oid
created: "2026-12-21"
updated: "2026-12-21"
process: feature
purpose: Estabilización Mayeuta — exponer state/headRefOid/mergeCommit en RemoteCiAssessment y pr-ci-status --json para retirar bypass gh pr view
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/pr-ci-status-state-head-oid
persist_ref: docs/features/pr-ci-status-state-head-oid
pbi_ref: AUT-314
document_id: AUT-314
uuid: c7e4a91b-3f28-4d6a-9b15-8a2e6f0d4c73
execution_id: "6ff11c3a-928c-47cd-81f8-5a5440006065"
refinement_execution_id: "9aee1fcb-ecb0-4983-9af7-3f1192fdbc67"
norm_ref: features-documentation-pattern
mayeuta_verdict: ok
laudo: pr-ci-status-remote-ci-state-head-oid-no-bypass
open_decisions: 0
depends_on: []
---

# Clarificación — pr-ci-status-state-head-oid

Transcript Mayeuta (2026-12-21). Fase **Estabilización de Requisitos** del proceso `feature`.
Semilla refinada: tracker **AUT-314** (`refine-item` `9aee1fcb-ecb0-4983-9af7-3f1192fdbc67`, verdict `refined`, `open_questions: []`).
Provider Linear: sin copia nueva bajo `docs/todos/`. Canal leído: `.SddIA/state/tracker-outbound/AUT-314.jsonl`.
Baseline DoR: `8ef775ac` (workspace-init recreó rama `feat/pr-ci-status-state-head-oid` desde `main`).
Esta parada: `clarify.md` + `objectives.md`; diseño Dedalo después.

---

## D0 — Apertura formal

| Pregunta | Decisión |
|----------|----------|
| Proceso | `feature` |
| `feature_name` | `pr-ci-status-state-head-oid` |
| Rama | `feat/pr-ci-status-state-head-oid` |
| `persist_ref` | `docs/features/pr-ci-status-state-head-oid` |
| Tracker | **AUT-314** (Linear) |
| `execution_id` | `6ff11c3a-928c-47cd-81f8-5a5440006065` |
| Refine previo | `9aee1fcb-ecb0-4983-9af7-3f1192fdbc67` — DoR feature cerrado |
| Dependencias | ninguna (`depends_on: []`) |
| Stop planning | esta parada: estabilización; Dedalo produce `spec.md` / `plan.md` |

**Toll:** un `persist_ref`, un PR.

---

## D1 — Estado actual (Filtro A, no narrativa)

| Hecho | Evidencia |
|-------|-----------|
| `RemoteCiAssessment` solo expone `ci_green`, `pr_url`, `friction_id`, `checks`, `blocked` | `SddIA/engine/execute-process/src/engine/accept_pr_remote_ci.rs` — struct `RemoteCiAssessment` |
| `assess_remote_pr_ci` invoca `gh pr view <url> --json statusCheckRollup` (sin `state` / `headRefOid` / `mergeCommit`) | mismo archivo, llamada `invoke_shell_executor` con `--json` + `statusCheckRollup` |
| `assessment_json` / `pr-ci-status --json` solo serializa `ci_green`/`blocked`/`pr_url`/`friction_id`/`checks` | `SddIA/tools/sddia-qa/src/pr_ci_status.rs` — `assessment_json` + `collect_pr_ci_status` |
| Superficie locked DoR | `accept_pr_remote_ci.rs` (zona `assess_remote_pr_ci` / L125–L167 DoR) y `pr_ci_status.rs` (`collect_pr_ci_status` / L90–L175 DoR) |
| Fricción operativa | cierre gobernado F3 obligó `[BYPASS_PROVISIONAL_IDE]` `gh pr view` manual (6/7 PBIs ciclo `2026-12-P`) para decidir `MERGED_EDA` vs `accept-pr` |
| Semilla canónica | `.SddIA/workspaces/refine-item/9aee1fcb-ecb0-4983-9af7-3f1192fdbc67/item.refined.md` |
| Canal tracker | `.SddIA/state/tracker-outbound/AUT-314.jsonl` (refine-item + lifecycle feature) |
| Baseline DoR | `8ef775ac` |

---

## D2 — Fisuras / tentaciones (triadas)

| ID | Tentación | Clasificación | Resolución |
|----|-----------|---------------|------------|
| L-01 | Ampliar CLI F3 con flags nuevos o reescribir resolución de rama/PR | *Acreción* | **L-SCOPE** — solo ampliar campos de assessment/JSON; flags/CLI existentes intactos. |
| L-02 | Sustituir `ci_green`/`blocked`/`checks` por un schema nuevo | *Romper F3 / retrocompat* | **L-COMPAT** — campos nuevos son aditivos; contrato previo se mantiene. |
| L-03 | Consultar GitHub API REST / SDK distinto de `gh pr view` | *Contaminación de transporte* | **L-GH** — misma vía `invoke_shell_executor` + `gh`; solo ampliar `--json`. |
| L-04 | Emitir rutas absolutas de host en JSON | *DA-2* | **L-DA2** — 0 abs host; reutilizar sanitizers/`json_has_absolute_host_paths` existentes. |
| L-05 | Materializar PBI en `docs/todos/` | *Provider Linear* | **L-TRACKER** — `pbi_ref: AUT-314`; KM solo `agent:cumulo` / `Kaizen_Alert_Required`. |
| L-06 | Fijar conteo mágico de binarios en ACs/docs | *Oráculo frágil* | **L-CAPSULE** — `binary_count == crate_count`, `stale/missing: 0`, `success: true`. |
| L-07 | Dejar el bypass IDE como workaround documentado | *Deuda operativa* | **L-NO-BYPASS** — métrica: `0` bypasses F3 `gh pr view` por PBI tras el corte. |

---

## D3 — Decisiones estabilizadas

| ID | Decisión |
|----|----------|
| **L-MISSION** | Exponer `pr_state`, `head_ref_oid` y `merge_commit_oid` en `RemoteCiAssessment` y en el JSON de `sddia-qa pr-ci-status --json`, para decidir `MERGED_EDA` vs `accept-pr` sin bypass `gh pr view`. |
| **L-GH** | Ampliar la consulta de `assess_remote_pr_ci` a `--json state,headRefOid,mergeCommit,statusCheckRollup` (sustituye el `--json statusCheckRollup` actual). |
| **L-FIELDS** | Mapear `state` → `pr_state`, `headRefOid` → `head_ref_oid`, `mergeCommit` (oid) → `merge_commit_oid` en struct + `assessment_json`. |
| **L-COMPAT** | Mantener `ci_green`, `blocked`, `checks`, `pr_url`, `friction_id` sin renombrar ni eliminar. |
| **L-SCOPE** | Superficie locked: `accept_pr_remote_ci.rs` (`assess_remote_pr_ci`) y `pr_ci_status.rs` (`assessment_json` / `collect_pr_ci_status`); sin redesign F3 ni nuevos subcomandos. |
| **L-NO-BYPASS** | Criterio de mejora: `0` usos de `[BYPASS_PROVISIONAL_IDE]` `gh pr view` en cierre F3 por PBI. |
| **L-TESTS** | Tests unitarios en ambos módulos verificando los tres campos nuevos y ausencia de fugas DA-2. |
| **L-CAPSULE** | Post-forja: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` (KA-TOR-01). |
| **L-DA2** | 0 rutas absolutas de host en JSON de salida. |
| **L-TRACKER** | Canal **AUT-314**; sin fichero nuevo en `docs/todos/`. |
| **L-GIT** | Git solo vía `skill:git-manager`. |
| **L-STOP** | Esta invocación cierra estabilización; handoff a Dedalo (`spec` / `plan`). |

---

## D4 — Criterios de aceptación (contrato de Done)

| ID | Criterio |
|----|----------|
| **AC-1** | `assess_remote_pr_ci` solicita `state,headRefOid,mergeCommit,statusCheckRollup` vía `gh pr view --json`. |
| **AC-2** | `RemoteCiAssessment` expone `pr_state`, `head_ref_oid` y `merge_commit_oid` poblados desde la respuesta `gh`. |
| **AC-3** | `pr-ci-status --json` incluye esos tres campos bajo `pr_ci` sin eliminar `ci_green`/`blocked`/`checks`/`pr_url`/`friction_id`. |
| **AC-4** | Tests unitarios en `accept_pr_remote_ci.rs` y `pr_ci_status.rs` cubren los campos nuevos; salida sin fugas DA-2. |
| **AC-5** | Cierre de cápsulas: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; prohibido conteo numérico mágico de binarios. |

Oráculos mecánicos (para Dedalo/plan, no implementación aquí): fixtures/mocks de stdout `gh` con los tres campos; assert de `assessment_json`; assert `!json_has_absolute_host_paths`; `verify-compiled-capsules` / KA-TOR-01.

---

## D5 — Preguntas abiertas

Ninguna. DoR feature ya cerrado en refine-item; Filtro A confirma anclaje (struct sin state/oid; `--json statusCheckRollup` vivo; `assessment_json` sin los tres campos). Forma exacta del parseo de `mergeCommit` (objeto vs oid string) y tipado `Option` en early-return paths los fija Dedalo respetando **L-GH** / **L-FIELDS** / **L-COMPAT** / **L-DA2**.

---

## D6 — Handoff a Dedalo

Entradas: semilla `item.refined.md` (AUT-314), este `clarify.md`, `objectives.md`, `accept_pr_remote_ci.rs`, `pr_ci_status.rs`, canal tracker AUT-314.

Restricciones no relajables: superficie locked; campos aditivos; misma vía `gh`/`invoke_shell_executor`; 0 DA-2; KA-TOR-01 sin número mágico; sin KM desde Mayeuta/Tekton/Argos; sin materializar `docs/todos/`.

Continúa en `spec.md` / `plan.md`.

## Ley aplicada

- `features-documentation-pattern` (un `.md` por fase + frontmatter)
- `CONSTITUTION_CORE` — Triaje C/A/B; Verdad Objetiva
- Proceso `feature`; Git vía `skill:git-manager`
- Tracker Linear: sin materializar PBI en `docs/todos/`
