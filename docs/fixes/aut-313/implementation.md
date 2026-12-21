---

feature_name: aut-313
created: "2026-12-21"
process: bug-fix
phase: execution
branch_name: fix/aut-313
persist_ref: docs/fixes/aut-313
pbi_ref: AUT-313
tracker_ref: AUT-313
document_id: IMPL-FIX-CHECK-OPEN-ACS-NON-BLOCKING-TOKEN
agent: tekton
execution_id: "7890f57e-c3aa-46b6-bae4-61506b4e44ce"
---
# Implementation — AUT-313

## Resumen

En `check_open_acs`, el predicado de exención `non_blocking_findings` pasó de igualdad exacta `id == &c.id` a emparejado estricto por token/prefijo acotado (`finding_covers_check_id`), conservando `global: APTO` y la semántica AUT-274/AUT-241.

## Cambios

| Archivo | Qué |
|---------|-----|
| `SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/check_open_acs.rs` | Helper D1 + predicado D2 + tests T1–T6 |

### Helper `finding_covers_check_id`

1. Trim de `finding` y `check_id`.
2. `check_id` vacío → `false` (fail-closed).
3. Igualdad exacta → `true` (regresión AUT-274 bare).
4. Búsqueda de substring con frontera de token a ambos lados: continuación de ID = ASCII alfanumérico / `_` / `-`.
5. Case-sensitive.

### Predicado L36 (antes)

```text
global_apto && non_blocking_findings.iter().any(|id| id == &c.id)
```

### Predicado (después)

```text
global_apto && non_blocking_findings.iter().any(|f| finding_covers_check_id(f, &c.id))
```

## Tests añadidos

| ID | Nombre | Cubre |
|----|--------|-------|
| T1 | `aut313_prose_finding_exempts_check_with_global_apto` | prosa `AC-1: …` exime |
| T2/T3 | `aut313_substring_does_not_false_positive_ac1_vs_ac10` | `AC-10` exime; `AC-1` no |
| T4 | `aut313_bare_foo_regression_aut274` | bare `foo` |
| T5 | `aut313_prose_does_not_exempt_without_global_apto` | sin global APTO no exime |
| T6 | `aut313_finding_covers_check_id_matrix` | matriz D3 |

## Fuera de alcance (sin tocar)

- Política Argos / `apto_coherence`
- `open_check_ids()` / parental gate consumidores
- Ignore-case en IDs; genoma; `docs/todos/`
- `plan.md` / `_agent_handoff.md`
