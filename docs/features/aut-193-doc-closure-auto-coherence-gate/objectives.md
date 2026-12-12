---
feature_name: aut-193-doc-closure-auto-coherence-gate
created: "2026-12-12"
process: feature
branch_name: feat/aut-193-doc-closure-auto-coherence-gate
persist_ref: docs/features/aut-193-doc-closure-auto-coherence-gate
document_id: PBI-CORE-DOC-CLOSURE-AUTO-COHERENCE-GATE
tracker_ref: AUT-193
related:
  - MAN-44
  - MAN-53
  - AUT-166
  - AUT-184
  - AUT-185
execution_id: "783213a2-a7f9-4655-bd84-4e39f04b5e20"
refinement: pending
project_slug: core
priority: medium
effort_est: S
value_class: BLINDAJE
type: kaizen
tracker_column: backlog
mayeuta_verdict: ok
phase: mayeuta-stabilization
agents: mayeuta
norm_ref: features-documentation-pattern
---

# Objetivos — aut-193-doc-closure-auto-coherence-gate

## Objetivo

Instalar un **gate determinista fail-closed** en la fase `doc_closure` de los procesos **`feature` y `bug-fix`**, **antes** de consolidar el cierre documental / avanzar a `delivery-close-cycle` (DCC): rechazar `plan.md`/`execution.md` con YAML top-level duplicado, fases de plan no cerradas en `execution.md`, o literales `NO EJECUTADO` / `PARCIAL` / `Shell Rejected` en el cuerpo de `execution.md`. **Reutilizar y ampliar** `apto_coherence` (conservando C2–C5 cuando `global: APTO`) con vacunas `--lib` y paridad **KA-TOR-01**.

## Alcance

1. **Hook en `doc_closure`** — invocar el gate ampliado en feature y bug-fix antes del archivado PBI / handoff a DCC.
2. **Extensión `apto_coherence`** — checks estructurales siempre (YAML dup, fases, literales); contraste APTO existente intacto.
3. **Reuso** — semántica YAML-dup de AUT-184; literales de AUT-166 + `PARCIAL`.
4. **Vacunas** — tests unitarios `--lib` vía `sddia-qa run-cargo-test` + `KA-TOR-01`.

## Fuera de alcance

- Rediseño done-gate Linear vs file.
- Nuevos eventos EDA.
- Relajar puertas DCC / diff_seal / PPR de coherencia ya existentes.
- Semillas Kaizen bajo `docs/todos/` desde Mayeuta/Tekton/Argos.

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| AC-1 | YAML top-level duplicado en `plan.md` o `execution.md` → `doc_closure` blocked/failed; no DCC. |
| AC-2 | Fases de `plan.md` sin cierre en `execution.md` → blocked/failed en `doc_closure`. |
| AC-3 | Literales `NO EJECUTADO` / `PARCIAL` / `Shell Rejected` en cuerpo de `execution.md` → blocked/failed. |
| AC-4 | Persist coherente permite completar `doc_closure` y pasar a DCC. |
| AC-5 | AC-1…AC-3 disparan **sin** exigir `global: APTO`. |
| AC-6 | Tests `--lib` vía `sddia-qa run-cargo-test`; `KA-TOR-01` limpia. |

## Métrica de mejora

0 avances a DCC con `execution.md`/`plan.md` sucios (YAML dup, fases abiertas o literales prohibidos); 100 % de rechazos con `friction_id` accionable (sin `System_Fracture_Detected`); regresión APTO C2–C5 verde; `KA-TOR-01` limpia.

## Ley aplicada

- `features-documentation-pattern` — un `.md` por fase con frontmatter YAML mínimo.
- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
- Semillas Kaizen solo `agent:cumulo` / evento `Kaizen_Alert_Required` (Tekton/Argos/Mayeuta no escriben `docs/todos/`).

## Dependencias

- AUT-193 (tracker); clarificaciones: `clarify.md` (laudos L-*).
- MAN-44 / MAN-53 (`apto_coherence`); AUT-166 (oráculos incompletos); AUT-184 (YAML dup); AUT-185 (fail-closed de referencia).
- Rutas locked: `SddIA/engine/execute-process/src/engine/phase_capsules.rs`, `apto_coherence.rs`, `lifecycle_phase_action.rs`, `handlers/forge_pbi/preflight.rs`, `SddIA/library/codexes/codex-software-engineering/process/{feature,bug-fix}.md`.
