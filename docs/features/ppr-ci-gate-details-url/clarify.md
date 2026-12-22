---
feature_name: ppr-ci-gate-details-url
created: "2026-12-22"
updated: "2026-12-22"
process: feature
purpose: Estabilización Mayeuta — gate CI remoto pre-LLM en pull-request-review y exposición de details_url/workflow_name en checks[]
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/ppr-ci-gate-details-url
persist_ref: docs/features/ppr-ci-gate-details-url
pbi_ref: AUT-331
document_id: AUT-331
uuid: a8f3c21e-9d47-4b6a-8e15-2c70f4d91a63
execution_id: "b781e90d-fb29-418f-bff6-fe24a01029da"
refinement_execution_id: "0891ec77-52e4-4c87-a20e-bffc12323942"
norm_ref: features-documentation-pattern
mayeuta_verdict: ok
laudo: ppr-ci-gate-pre-llm-and-details-url
open_decisions: 0
depends_on: []
---

# Clarificación — ppr-ci-gate-details-url

Transcript Mayeuta (2026-12-22). Fase **Estabilización de Requisitos** del proceso `feature`.
Semilla refinada: tracker **AUT-331** (`refine-item` `0891ec77-52e4-4c87-a20e-bffc12323942`, verdict `refined`, `open_questions: []`).
Provider Linear: sin copia nueva bajo `docs/todos/`. Canal leído: `.SddIA/state/tracker-outbound/AUT-331.jsonl`.
Baseline DoR declarado en semilla: `ef177fb4`. Workspace-init recreó rama `feat/ppr-ci-gate-details-url` desde `main`; Filtro A reconfirmó el hueco en el árbol vivo.
Prompt de runtime llegó con `pbi_ref` vacío; el tracker canónico es **AUT-331** (`objectives.md` de workspace-init + `refine-item`).
Esta parada: `clarify.md` + `objectives.md`; diseño Dedalo después.

---

## D0 — Apertura formal

| Pregunta | Decisión |
|----------|----------|
| Proceso | `feature` |
| `feature_name` | `ppr-ci-gate-details-url` |
| Rama | `feat/ppr-ci-gate-details-url` |
| `persist_ref` | `docs/features/ppr-ci-gate-details-url` |
| Tracker | **AUT-331** (Linear) |
| `execution_id` | `b781e90d-fb29-418f-bff6-fe24a01029da` |
| Refine previo | `0891ec77-52e4-4c87-a20e-bffc12323942` — DoR feature cerrado |
| Dependencias | ninguna (`depends_on: []`) |
| Stop planning | esta parada: estabilización; Dedalo produce `spec.md` / `plan.md` |

**Toll:** un `persist_ref`, un PR.

---

## D1 — Estado actual (Filtro A, no narrativa)

| Hecho | Evidencia |
|-------|-----------|
| Proceso `feature` reparte fases: estabilización → `agent:mayeuta` (`clarify.md`/`objectives.md`); diseño → `agent:dedalo` | `SddIA/library/codexes/codex-software-engineering/process/feature.md` |
| `pull-request-review` ordena: Preparación de rama → Triaje documental (`agent:argos`) → Triaje técnico → Certificación RBAC (`agent:cerbero`) → Veredicto (`agent:argos`) → Cosecha Kaizen → Handoff materialización | `process/pull-request-review.md` v2.4.0 |
| Handlers nativos PPR cubren solo Preparación, Triaje documental `docs-only`, Triaje técnico y Handoff; el resto cae a residual/LLM | `execute_pull_request_review_phase` en `pull_request_review.rs` |
| `assess_for_accept_merge` en PPR solo se invoca dentro de `handoff_accept_pr` (`ppr-handoff-accept-pr`), después de triajes, RBAC y veredicto | `pull_request_review.rs` — único call-site PPR de `accept_pr_remote_ci::assess_for_accept_merge`; skip lab vía `resolve_lab_skip_remote_pr_ci` |
| El mismo assessment sigue vigente en handoff (bloqueo → `accept_pr_handoff_status: blocked` + `remote_ci_checks`) y en `accept-pr` Fusión Soberana | `handoff_accept_pr`; `accept_pr.rs` fase `Fusión Soberana` |
| Cada entrada de `statusCheckRollup` se aplana con `checks.push` solo a `name`, `status`, `conclusion` | `accept_pr_remote_ci.rs` — bucle de `items`; no copia `detailsUrl` ni `workflowName` |
| `gh pr view --json` ya pide `statusCheckRollup` (campos `state,headRefOid,mergeCommit,statusCheckRollup`) | `GH_PR_VIEW_JSON_FIELDS`; AUT-314 ya expuso state/OIDs |
| `sddia-qa pr-ci-status --json` reutiliza `assessment.checks` vía `assessment_json` | `SddIA/tools/sddia-qa/src/pr_ci_status.rs` — `"checks": assessment.checks` |
| Fricciones locked de CI no verde: `remote_ci_checks_failed`, `remote_ci_checks_pending` | `assess_remote_pr_ci`; semilla AUT-331 |
| Semilla canónica | `.SddIA/workspaces/refine-item/0891ec77-52e4-4c87-a20e-bffc12323942/item.refined.md` |
| Canal tracker | `.SddIA/state/tracker-outbound/AUT-331.jsonl` (refine-item + lifecycle feature) |
| Git workspace | MCP `git_status`: único dirty `?? docs/features/ppr-ci-gate-details-url/`; workspace-init materializó checkout/fetch/pull en `phase_reports.json` |

Contraste con semilla locked (`pull_request_review.rs:758-785`, `accept_pr_remote_ci.rs:226-246`): el árbol vivo conserva el mismo comportamiento (call-site único en handoff; `checks.push` de tres campos). AUT-314 añadió identidad de PR; no cerró este hueco.

---

## D2 — Fisuras / tentaciones (triadas)

| ID | Tentación | Clasificación | Resolución |
|----|-----------|---------------|------------|
| L-01 | Sustituir el gate de handoff por el pre-check | *Regresión AUT-146* | **L-KEEP-HANDOFF** — el gate vigente en `ppr-handoff-accept-pr` se conserva. |
| L-02 | Esperar/polling hasta CI verde antes de revisar | *Alcance / termodinámica* | **L-NO-WAIT** — `remote_ci_checks_pending` es fail-fast; no hay espera. |
| L-03 | Pre-check solo si `failed`, dejando `pending` pasar al LLM | *Contrato DoR roto* | **L-PRE-LLM** — cortocircuito ante `remote_ci_checks_failed` **y** `remote_ci_checks_pending`; 0 invocaciones LLM de revisión. |
| L-04 | Ignorar `resolve_lab_skip_remote_pr_ci` | *Lab roto* | **L-LAB-SKIP** — el pre-check respeta el mismo skip (`lab_skip_remote_pr_ci_gate` / `SDDIA_LAB_SKIP_REMOTE_PR_CI_GATE`). |
| L-05 | Renombrar o quitar `name`/`status`/`conclusion` | *Retrocompat* | **L-COMPAT** — campos previos intactos; `details_url` / `workflow_name` son aditivos. |
| L-06 | Inventar `details_url` cuando GitHub no lo trae | *Alucinación* | **L-FIELDS** — copiar `detailsUrl`→`details_url` y `workflowName`→`workflow_name` solo si están presentes. |
| L-07 | Reescribir F3 o el transporte `gh` | *Acreción* | **L-SCOPE** — superficie: assessment + consumo `pr-ci-status --json` + pre-check PPR. |
| L-08 | Relajar el gate de merge en `accept-pr` | *Fuera de misión* | **L-ACCEPT** — no alterar política de fusión; `accept-pr` consume `checks[]` enriquecidos por el mismo assessment. |
| L-09 | Fijar conteo mágico de binarios | *Oráculo frágil* | **L-CAPSULE** — `binary_count == crate_count`, `stale/missing: 0`, `success: true`. |
| L-10 | Emitir rutas absolutas de host | *DA-2* | **L-DA2** — 0 abs host en JSON de checks / F3. |
| L-11 | Materializar PBI en `docs/todos/` | *Provider Linear* | **L-TRACKER** — `pbi_ref: AUT-331`; KM solo `agent:cumulo` / `Kaizen_Alert_Required`. |
| L-12 | Diseñar el punto exacto de inserción o el envelope de bloqueo | *Jurisdicción Mayeuta* | **L-STOP** — el qué queda cerrado; el cómo lo fija Dedalo. |

---

## D3 — Decisiones estabilizadas

| ID | Decisión |
|----|----------|
| **L-MISSION** | Evaluar CI remoto **antes** de invocar agentes LLM de `pull-request-review`, y exponer `details_url` (y `workflow_name` si viene) en `checks[]`. |
| **L-PRE-LLM** | Pre-check fail-fast con `assess_for_accept_merge`, respetando `resolve_lab_skip_remote_pr_ci`. Ante `remote_ci_checks_failed` o `remote_ci_checks_pending`: 0 invocaciones LLM de revisión. |
| **L-GATE-SEMANTICS** | El pre-check usa la misma función y el mismo skip que el handoff. Si el assessment queda `blocked`, no se gasta LLM; las fricciones distintas de failed/pending conservan la semántica fail-closed ya vigente del assessment. |
| **L-KEEP-HANDOFF** | El gate en `ppr-handoff-accept-pr` permanece. |
| **L-NO-WAIT** | CI pendiente no se espera ni se reintenta en este corte. |
| **L-LAB-SKIP** | Skip lab del gate remoto se honra igual que hoy. |
| **L-FIELDS** | Cada objeto de `checks[]` puede incluir `details_url` y `workflow_name` cuando el rollup los trae. |
| **L-COMPAT** | `name`, `status`, `conclusion` se mantienen. |
| **L-F3** | `sddia-qa pr-ci-status --json` hereda los campos nuevos porque serializa `assessment.checks`. |
| **L-ACCEPT** | No se cambia la política de merge de `accept-pr`; sí se enriquece el assessment compartido. |
| **L-TESTS** | Unitarios: preservación de `details_url` y 0 roturas en `accept_pr_remote_ci.rs`; cortocircuito pre-LLM (0 LLM) ante failed/pending en `pull_request_review.rs`. Suite: `cargo test -p execute-process -p sddia-qa`. |
| **L-CAPSULE** | Post-forja: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. |
| **L-DA2** | 0 rutas absolutas de host. |
| **L-TRACKER** | Canal **AUT-331**; sin fichero nuevo en `docs/todos/`. |
| **L-GIT** | Git solo vía `skill:git-manager`. |
| **L-STOP** | Esta invocación cierra estabilización; handoff a Dedalo (`spec` / `plan`). |

---

## D4 — Criterios de aceptación (contrato de Done)

| ID | Criterio |
|----|----------|
| **AC-1** | `pull-request-review` evalúa `assess_for_accept_merge` (respetando `resolve_lab_skip_remote_pr_ci`) **antes** de invocar agentes LLM de revisión. |
| **AC-2** | Ante `remote_ci_checks_failed` o `remote_ci_checks_pending`, el cortocircuito pre-LLM deja **0** invocaciones LLM de revisión. |
| **AC-3** | El gate vigente en `ppr-handoff-accept-pr` se conserva. |
| **AC-4** | `checks[]` de `accept_pr_remote_ci` (y `sddia-qa pr-ci-status --json`) preserva `details_url` cuando el rollup trae `detailsUrl`, y `workflow_name` cuando trae `workflowName`, manteniendo `name`/`status`/`conclusion`. |
| **AC-5** | Tests unitarios en `accept_pr_remote_ci.rs` verifican preservación de `details_url` y 0 roturas en casos existentes; tests en `pull_request_review.rs` verifican el cortocircuito pre-LLM. |
| **AC-6** | `cargo test -p execute-process -p sddia-qa` en verde; `binary_count` igual a `crate_count`, `stale_count` 0, `missing_count` 0, `success` true; prohibido fijar un conteo numérico de binarios. |

Oráculos mecánicos (para Dedalo/plan, no implementación aquí): fixtures de rollup con/sin `detailsUrl`/`workflowName`; mock/spy de invocación LLM en PPR ante failed/pending; assert de que handoff sigue llamando al assessment; `verify-compiled-capsules` / KA-TOR-01.

---

## D5 — Preguntas abiertas

Ninguna. DoR feature ya cerrado en refine-item; Filtro A confirma anclaje (gate solo en handoff; `checks.push` de tres campos; `pr-ci-status` reutiliza `assessment.checks`; skip lab existente). Punto exacto de inserción pre-LLM, forma del envelope de bloqueo temprano, omisión vs `null` cuando faltan `detailsUrl`/`workflowName`, y tratamiento `docs-only` los fija Dedalo respetando **L-PRE-LLM** / **L-KEEP-HANDOFF** / **L-LAB-SKIP** / **L-FIELDS** / **L-COMPAT** / **L-NO-WAIT**.

---

## D6 — Handoff a Dedalo

Entradas: semilla `item.refined.md` (AUT-331), este `clarify.md`, `objectives.md`, `process/pull-request-review.md`, `pull_request_review.rs`, `accept_pr_remote_ci.rs`, `pr_ci_status.rs`, `accept_pr.rs` (consumo del mismo assessment), canal tracker AUT-331.

Restricciones no relajables: pre-check antes del LLM de revisión; skip lab intacto; handoff gate intacto; pending fail-fast sin espera; campos aditivos; F3 hereda `checks[]`; sin cambiar política de merge `accept-pr`; KA-TOR-01 sin número mágico; 0 abs host; sin KM desde Mayeuta/Tekton/Argos; sin materializar `docs/todos/`.

Continúa en `spec.md` / `plan.md`.

## Ley aplicada

- `features-documentation-pattern` (un `.md` por fase + frontmatter)
- `CONSTITUTION_CORE` — Triaje C/A/B; Verdad Objetiva
- Proceso `feature`; Git vía `skill:git-manager`
- Tracker Linear: sin materializar PBI en `docs/todos/`
