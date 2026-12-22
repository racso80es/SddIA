---
uuid: "4c448c82-de41-460f-b24f-82a84fa5ed69"
name: "features-documentation-pattern"
version: "1.3.0"
nature: "tactical-norm"
author: "norm-creator"
scope: "agnostic"
category: "workflow"
dependencies: []
hash_signature: "sha256:13e04556b55f2cee22e233375817ccd2020872a107a376dec5c62e0957e3e5f4"
---

## Propósito

La documentación de tareas (features y fixes) sigue el mismo patrón que skills, tools, actions y process del ecosistema SddIA: **un único archivo `.md` por fase de acción**, con **frontmatter YAML** (metadatos machine-readable) y **cuerpo Markdown** (contenido legible). Los datos estructurados residen en el frontmatter. Para **patrón v1** (históricos y fases solo narrativa) no se mantienen `.json` paralelos. Para **patrón v2** (`schema_version: "2.0.0"` en el envelope dual del Core) están autorizados **únicamente** los cuatro pares pareados: `objectives`, `plan`, `execution` y `validacion` (cada uno `.json` estado + `.md` narrativa). Las fases `clarify`, `spec` e `implementation` permanecen **solo** `.md`.

Cada fase del ciclo de tarea produce exclusivamente su `.md` canónico bajo la ruta resuelta por Cúmulo (`directories.documentation` / paths de feature o fix según manifiesto):

| Acción | Archivo | Frontmatter mínimo | Cuerpo |
|--------|---------|-------------------|--------|
| objectives | objectives.md | feature_name, created, process | Objetivo, alcance, ley aplicada |
| spec | spec.md | feature_name, created, base, scope (opc.) | Especificación técnica |
| clarify | clarify.md | feature_name, created, purpose | Clarificaciones y decisiones |
| planning | plan.md | feature_name, created, phases | Plan de implementación |
| implementation | implementation.md | feature_name, created, items | Touchpoints y propuestas |
| execution | execution.md | feature_name, created, items_applied | Registro de ejecución |
| validate | validacion.md | feature_name, branch, global, checks, git_changes, pbi_archived; opc.: pr_url, merged_pr, merge_commit, closed | Informe de validación |
| finalize-process | finalize-process.md (opc.) | feature_name, pr_url, timestamp | Resumen de cierre |

La validación opcional `sddia_frontmatter_valid` aplica a los `.md` de tarea cuando el diff los toque. Las tareas existentes con `.json` deben migrarse consolidando el contenido en el frontmatter del `.md` correspondiente y eliminando el `.json`. Las nuevas documentaciones cumplen este patrón desde el inicio.

## Validación en fase única — pre-merge (`validacion.md`)

`validacion.md` se completa **una sola vez**, en la rama del PR, **antes** del merge en `main` (features, fixes y refactorizations). El merge en forja cierra la tarea; no se exige un segundo PR ni commit documental a `main`.

| Campo | Obligatorio | Valor típico |
|-------|-------------|--------------|
| `global` | Sí | `APTO` \| `NO_APTO` |
| `branch` | Sí | Rama de trabajo (`fix/*`, `feat/*`, `docs/*`) |
| `checks` | Sí | Mapa de criterios de aceptación |
| `git_changes` | Sí | Lista de paths tocados |
| `pbi_archived` | Sí* | Con provider `file`: `true` y el PBI en `docs/todos/done/` en esta rama. Con provider `linear`: el issue está en `state_map.done` y no se exige fichero nuevo en `pending/` ni `done/`. `validacion.md` APTO sigue en ambos. |
| `pr_url` | Recomendado | URL tras `delivery-close-cycle` (puede añadirse en el mismo PR antes del merge) |
| `merged_pr` | No | Opcional auditoría; **no** gate de Done |
| `merge_commit` | No | Inferible vía GitHub / `git log` |
| `closed` | No | Opcional |

**Definición de Done (documental):**

```text
Done = un único PR mergeado en main
     + validacion.md APTO en el diff de ese PR
     + cierre según tracker.provider:
       · file: pbi_archived: true + PBI en docs/todos/done/ en la rama del PR
       · linear: issue en state_map.done + validacion APTO, sin fichero nuevo en pending/ ni done/
```

### CA de CI (GitHub Actions)

Un criterio de aceptación cuyo medio de verificación sea un check de CI / GitHub Actions **no** puede marcarse `APTO` en `checks` ni contribuir a `global: APTO` sin `run_id` o URL de run verde. Si el check aún no existe, el valor es `PENDIENTE-CI` y `global` no es `APTO` mientras ese CA sea gate.

**Restricciones:**

- Prohibido exigir `merged_pr` / `merge_commit` obligatorios para declarar la tarea cerrada.
- Prohibido abrir un PR `docs/cerrar-pbi-*` solo para rellenar campos post-merge (Kaizen 2026-05-22).
- Prohibido `pbi_archived: true` si el PBI sigue solo en `docs/todos/pending/`.

### Migración desde v1.1.0 (Fase B)

Los artefactos históricos con `merged_pr` / `merge_commit` en `validacion.md` permanecen válidos como auditoría. Las tareas nuevas aplican **v1.3.0** desde el merge de AUT-326 (dual v2 opcional por envelope); el corte v1.2.0 permanece como histórico.

### Trazabilidad de merge (fuera del frontmatter obligatorio)

- Número de PR y OID de merge: GitHub API, `gh pr view`, o commit de merge en `main`.
- No duplicar en `validacion.md` salvo necesidad de auditoría explícita del operador.

## Resoluciones y elevación de `global: APTO` (MAN-44 / KZ-1)

Tokens de **hito** o **diferimiento** **no** son canónicos para elevar `global` a `APTO` ni para sostener el sello/fusión del epílogo. En particular:

- `resolution` ∈ denylist: `PASS_H1_MILESTONE` y cualquier `PASS_*_MILESTONE`
- `milestone` elevador: `H*-only` (p. ej. `H1-only`)
- flags `*_deferred: true` sobre hijos/fases del plan (p. ej. `h2_h6_deferred: true`)

La aduana de coherencia (`apto_coherence`) invalida `global: APTO` si detecta estas señales, o si `execution` está blocked/parcial, o si quedan fases de `plan.md` sin evidencia de cierre. El rechazo es fricción accionable; no emite `System_Fracture_Detected`.

## Oráculo primero (Ola 0) y Baseline Hermético (`KZ-PRM-01`, `KZ-PRM-03`)

- **Oráculo primero (`spec.md` / `plan.md`):** Cada `AC-1..AC-N` debe declarar su **Oráculo mecánico ejecutable** (test unitario/integración o subcomando `sddia-qa`) y contar con captura en rojo (`oracle-red.log` bajo `persist_ref`) **antes** de autorizar cambios productivos en Ola 1. Ningún AC puede tener como único método de verificación un `grep` manual ad-hoc al cierre.
- **Baseline hermético Ola 0 (`execution.md`):** Antes de modificar código productivo, registrar en `execution.md`: (1) `git status --porcelain` vacío; (2) ausencia física de `.events`, `orchestration`, `telemetry` y `_lab` en la raíz; (3) estado de `systemctl --user list-units 'sddia-*'`; (4) baseline de tests con entorno limpio (`env -u SDDIA_EVENT_STORE -u SDDIA_EXECUTE_PROCESS_BIN cargo test ...`).

## Obligaciones de aduana

- Prohibido generar o mantener `spec.json`, `clarify.json`, `implementation.json` o `finalize-process.json` como fuente de verdad paralela al `.md` de la misma acción.
- Prohibido pares `.json` fuera de los cuatro slots pareados v2 (`objectives`, `plan`, `execution`, `validacion`) o con `schema_version` distinto de `"2.0.0"`.
- Prohibido mezcla parcial v1/v2 en un mismo expediente (regla `MixedSchemaVersion` del Core).
- Prohibido omitir el bloque frontmatter YAML (`---` … `---`) en cualquier artefacto de tarea.
- Prohibido producir más de un archivo por acción de fase (un `.md` por acción, sin duplicados ni variantes JSON).
- Prohibido almacenar en el cuerpo Markdown datos que deban ser machine-readable si pueden declararse en frontmatter según la tabla canónica.
- Prohibido crear nuevas tareas que violen este patrón; la migración de legado es la única excepción temporal y debe cerrarse eliminando el `.json`.
- Prohibido `global: APTO` cuando un CA de CI/GitHub Actions carece de `run_id`/URL de check verde; usar `PENDIENTE-CI` en ese check.

## Artefactos efímeros (inputs runtime)

Los `.md` de fase siguen siendo la fuente de verdad documental. Los **inputs JSON de runtime** (smokes one-shot, hooks, cierres ad hoc) **no** forman parte del patrón de fase:

| Tipo | Convención | Versionado |
|------|------------|------------|
| Fixture plantilla | `_smoke-<escenario>.json` en `persist_ref` | Sí — plantilla reproducible en el PR de la feature |
| Input operativo | `.tmp/<proceso>-<uuid>.json` vía `_write_ephemeral_json` en `hook_common.sh` | No — borrar tras `execute-process` |
| Cierre ciclo ad hoc | Copiar plantilla a `.tmp/`; prohibido `_close-cycle-*.json` suelto en `persist_ref` | No |

Ver `SddIA/norms/git-operations.md` §3 y Kaizen `kaizen-higiene-ficheros-temporales`.

## Ruido de Sistema — Cobertura EDA genómica

Cuando una feature muta entidades bajo `SddIA/` (skills, events, process, agents, tools, actions, norms, codexes):

- Toda entidad indexada debe estar en el SSOT `SddIA/core/eda-coverage.json` (`coverage_matrix[entity_uuid].is_covered == true`).
- El gate **Aduana EDA genómica** (`--scan`) consulta **solo** `eda-coverage.json`; el bus local (`eda_bus`) es transporte, no fuente de verdad para `orphan_count`.
- `emit-domain-mutation` ejecuta upsert SSOT **antes** de escribir en `pending/`.
- Backfill one-shot: cadena `entity-manager` → `emit-domain-mutation` con manifiesto Fase C (`backfill-manifest.json`; sin emitir al bus directo).
- El gate **Aduana EDA genómica** en `delivery-close-cycle` invoca `sddia-qa audit-eda-coverage --scan --json`.
- **Ruido de Sistema (block):** `orphan_count > 0` — entidad indexada sin cobertura en SSOT.
- **Excepción backfill-manifest (warn):** si `{persist_ref}/backfill-manifest.json` declara `correlation_id` y **no** tiene `merkle_anchored: true`, la Aduana EDA degrada el veredicto de `block` a `warn` con `argos_noise: "backfill Fase C en curso"`. El backfill canónico sigue siendo `entity-manager` → `emit-domain-mutation`; el manifiesto no sustituye el sello final.
- Forja directa de `.md` sin pasar por `entity-manager` → huérfana EDA hasta backfill Fase C o emit con sello.

Referencia implementación: `docs/features/eda-coverage-ssot-bus-isolation/` (2026-05-25).
