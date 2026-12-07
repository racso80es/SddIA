---
feature_name: aut-185-dcc-fail-closed-early-abort
created: "2026-12-07"
process: feature
branch_name: feat/aut-185-dcc-fail-closed-early-abort
persist_ref: docs/features/aut-185-dcc-fail-closed-early-abort
document_id: PBI-CORE-DCC-FAIL-CLOSED-EARLY-ABORT
tracker_ref: AUT-185
related:
  - AUT-38
  - AUT-130
  - AUT-143
execution_id: "2bcf6dda-24f1-495a-91a3-fb716b922da3"
refinement: pending
project_slug: core
priority: medium
effort_est: S
value_class: BLINDAJE
type: kaizen
tracker_column: backlog
---

# Objetivos — aut-185-dcc-fail-closed-early-abort

## Objetivo

Generalizar el **corte temprano fail-closed** en `delivery_close::run`: cuando cualquier aduana **previa** a Publicación remota devuelva `blocked` o `failed`, abortar de inmediato el bucle y marcar el resto de fases como `skipped` con `reason` determinista que identifique la aduana causante — sin sello intermedio posterior, push, PR ni `PullRequest_Presented`. Mantener el comportamiento actual de Gate suite pre-PR / Publicación remota (`halt_after_push`, `prior_push_not_ok`) y el camino nominal.

## Alcance

1. **Control de flujo en `delivery_close::run`** — ampliar el halt para toda fase anterior a `Publicación remota` con status `blocked`\|`failed` (Snapshot final, Impacto SddIA condicional, Materializar evolution, Aduana evolution, Aduana EDA genómica, Aduana integridad índices, Sello diff validacion, Gate pre-PR QA, Gate suite pre-PR).
2. **Skips deterministas** — fases restantes con `status: skipped`, `skipped: true`, `reason: prior_aduana_not_ok:<phase_name>` (nombre exacto de la fase causal).
3. **Preservar** — `halt_after_push` / `prior_push_not_ok` para suite y Publicación remota; camino nominal sin skips nuevos.
4. **Vacunas** — tests unitarios `--lib` vía `sddia-qa run-cargo-test` + paridad `KA-TOR-01`.

## Fuera de alcance

- Reordenar fases del codex `delivery-close-cycle`.
- Nuevos eventos EDA.
- Cambios en accept-pr / atestación diferida (AUT-143).
- Relajar o redefinir semántica de las aduanas existentes.

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| AC-1 | Aduana previa a Publicación remota en `blocked`\|`failed` → fases restantes `skipped` con `reason: prior_aduana_not_ok:<phase_name>`. |
| AC-2 | 0 ejecuciones de Publicación remota / Apertura en forja / Sello Presentación ECST tras ese corte. |
| AC-3 | Sin regresión de `halt_after_push` (suite/push → `prior_push_not_ok`). |
| AC-4 | Camino nominal sin skips indebidos. |
| AC-5 | Tests `--lib` vía `sddia-qa run-cargo-test`; `KA-TOR-01` limpia. |

## Métrica de mejora

0 ejecuciones de Publicación remota / Apertura en forja / Sello Presentación ECST tras aduana previa `blocked`/`failed`; 100 % de fases posteriores `skipped` con causa identificable; sin regresión de `halt_after_push`; vacunas unitarias verdes y `KA-TOR-01` limpia.

## Ley aplicada

- `features-documentation-pattern` — un `.md` por fase con frontmatter YAML mínimo.
- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
- Semillas Kaizen solo `agent:cumulo` / evento `Kaizen_Alert_Required` (Tekton/Argos no escriben `docs/todos/`).

## Dependencias

- AUT-38, AUT-130, AUT-143 — related (gates DCC existentes).
- Rutas locked: `SddIA/engine/execute-process/src/engine/delivery_close.rs`, `SddIA/library/codexes/codex-software-engineering/process/delivery-close-cycle.md`.
