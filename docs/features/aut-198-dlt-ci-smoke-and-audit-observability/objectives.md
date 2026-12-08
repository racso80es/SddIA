---
feature_name: aut-198-dlt-ci-smoke-and-audit-observability
created: "2026-12-08"
process: feature
branch_name: feat/aut-198-dlt-ci-smoke-and-audit-observability
persist_ref: docs/features/aut-198-dlt-ci-smoke-and-audit-observability
document_id: PBI-CORE-DLT-CI-SMOKE-AND-AUDIT-OBSERVABILITY
tracker_ref: AUT-198
related:
  - AUT-197
  - e1-iota-ci
execution_id: "dab93da7-a60d-41cb-a89e-9c658cfb2c9a"
refinement: pending
project_slug: core
priority: medium
effort_est: S
value_class: BLINDAJE
type: kaizen
tracker_column: backlog
---

# Objetivos — aut-198-dlt-ci-smoke-and-audit-observability

## Objetivo

Cerrar **falsos verdes** de CI y observabilidad del bus tras AUT-197: el smoke IOTA debe ser fail-closed en simulado (digest `lab-sim-*` + sello DLT), el job físico no puede reportar success sin secreto, y `event-bus-audit` debe detectar `PullRequest_Merged` sin sello tras gracia con cutoff post-AUT-197 (#503..#522 fuera).

## Alcance

1. **`SddIA/tools/sddia-qa/src/iota_ci_smoke.rs`** — eliminar tragar `success:false` en simulate; exigir digest `lab-sim-*` no vacío en simulate y `get_dlt_seal` en simulate y físico.
2. **`.github/workflows/sddia-index-qa.yml`** — `eda-iota-physical` skipped explícito sin secreto; fail-closed con secreto / main protegida.
3. **`SddIA/tools/event-bus-audit`** — regla determinista `get_dlt_seal` + `Kaizen_Alert_Required` para `PullRequest_Merged` sin sello tras ventana de gracia (default 1h), cutoff excluye #503..#522.
4. **Vacunas** — `--lib` vía `sddia-qa run-cargo-test` (`memory_mock` cutoff); `KA-TOR-01` limpia; 0 rutas `.SddIA/` en `origin/main...HEAD`.

## Fuera de alcance

- Backfill histórico de sellos DLT.
- `DltAnchorPort`.
- `route_domain_core` (AUT-197).

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| AC-1 | `iota_ci_smoke` fail-closed en simulado (no tragar `success:false`); exigir digest `lab-sim-*` no vacío y sello DLT vía `EventManagerPort::get_dlt_seal`. |
| AC-2 | `eda-iota-physical` sin falso verde: skipped explícito sin secreto; fail-closed con secreto o rama protegida. |
| AC-3 | `event-bus-audit` regla determinista `get_dlt_seal` + `Kaizen_Alert_Required` en `PullRequest_Merged` sin sello tras ventana de gracia, con cutoff posterior a AUT-197 (#503..#522 fuera). |

## Métrica de mejora

0 falsos verdes smoke/physical; detección de merge sin sello post-cutoff; 0 alertas en merges pre-cutoff (#503..#522); vacunas `--lib` vía `sddia-qa run-cargo-test` (`memory_mock` cutoff); `KA-TOR-01` limpia; 0 rutas `.SddIA/` en `origin/main...HEAD`.

## Ley aplicada

- `features-documentation-pattern` — un `.md` por fase con frontmatter YAML mínimo.
- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
- Semillas Kaizen solo `agent:cumulo` / evento `Kaizen_Alert_Required` (Tekton/Argos no escriben `docs/todos/`).

## Dependencias

- AUT-197, e1-iota-ci — related.
- Rutas locked: `SddIA/tools/sddia-qa/src/iota_ci_smoke.rs`, `.github/workflows/sddia-index-qa.yml`, `SddIA/tools/event-bus-audit/src/main.rs`, `SddIA/sddia-core/src/ports/event_manager/port.rs` (`get_dlt_seal`).
