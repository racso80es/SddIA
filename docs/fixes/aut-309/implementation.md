---
feature_name: aut-309
created: "2026-12-20"
process: bug-fix
phase: Ejecución
branch_name: fix/aut-309
persist_ref: docs/fixes/aut-309
pbi_ref: AUT-309
tracker_ref: AUT-309
execution_id: "94b53626-3aaf-47a1-9066-e834df13740c"
agent: tekton
---

# Implementation — AUT-309

## Resumen

Se eliminó el falso positivo `EVIDENCE_EROSION_DETECTED` cuando el cuerpo refinado cita en `## Dependencias` (u otras secciones) refs `AUT-*`/`MAN-*` ya declaradas en frontmatter (`depends_on`, `tracker_ref` propio), sin debilitar erosión real ni inyección de refs no declaradas.

## Cambios

### `SddIA/engine/execute-process/src/engine/handlers/refine_item/dor.rs`

- `normalize_tracker_ref_tokens`: extrae/dedupe ordenado de tokens `\b(?:AUT|MAN)-\d+\b`.
- `with_additional_tracker_refs`: unión para DTO/materialize (D3).
- `assert_evidence_preserved(locked, body, additional_allowed_tracker_refs)`:
  - `missing` solo sobre tokens de `locked` (body origen).
  - `injected` = refs en body no presentes en `locked.tracker_refs ∪ additional_allowed`.
- Tests O-1…O-4 (`aut309_*`); call-sites legacy pasan `&[]`.

### `SddIA/engine/execute-process/src/engine/handlers/refine_item/run.rs`

- `tracker_refs_declared_in_frontmatter(fm)`: lee `tracker_ref` + `depends_on` (escalar o secuencia).
- Extracción: `locked_body` = body-only; `fm_declared_refs` desde FM; `locked` = unión para DTO/Mayeuta.
- Gate: `assert_evidence_preserved(&locked_body, &refined_body, &fm_declared_refs)`.

## Fuera de alcance (respetado)

- `prepare.rs`, adaptadores Linear, prompts Mayeuta, blueprint/`plan.md`, `docs/todos/`.
