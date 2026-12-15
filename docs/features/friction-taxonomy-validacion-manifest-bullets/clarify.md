---


feature_name: friction-taxonomy-validacion-manifest-bullets
created: "2026-12-15"
purpose: "Estabilización de requisitos — tipificar ValidacionManifest: y bullets markdown libres Shell en map_friction_code (AUT-253)"
process: feature
branch_name: feat/friction-taxonomy-validacion-manifest-bullets
persist_ref: docs/features/friction-taxonomy-validacion-manifest-bullets
document_id: PBI-CORE-FRICTION-TAXONOMY-VALIDACION-MANIFEST-BULLETS
tracker_ref: AUT-253
related:
  - AUT-245
  - AUT-249
  - AUT-227
  - AUT-225
phase: mayeuta-stabilization
agents: mayeuta
status: requisitos-estabilizados
execution_id: "9d712939-9521-46a5-a5f7-7643b0a03195"
---
# Clarificación — friction-taxonomy-validacion-manifest-bullets

Semilla Kaizen **AUT-253** (`document_id: PBI-CORE-FRICTION-TAXONOMY-VALIDACION-MANIFEST-BULLETS`; `refine-item` `b18d1663…`, verdict `refined`). Tracker Linear; sin PBI file-tracker. Este artefacto fija laudos de requisitos; no es blueprint.

## D0 — Problema

Tras AUT-245, el rollup `.SddIA/telemetry/rollups/2026-12-14.json` (`friction_pareto`) aún muestra **2** cubetas `UNCLASSIFIED` (impacto combinado `399045 ms`):

| # | `raw_code` exacto | Origen | Impacto |
|---|-------------------|--------|---------|
| 1 | `ValidacionManifest: missing field \`result\`` | `validacion_manifest.rs` L78 (`format!("ValidacionManifest: {e}")`) vía DCC `0a4b5162` (AUT-249) | `53136 ms` |
| 2 | `- Desbloqueo: Shell + re-oráculos T0–T4 + commits.` | `report["message"]` blocked (`execution_telemetry_build.rs` L37–42) en bug-fix `40d05fd6` | `345909 ms` |

`map_friction_code` solo tipifica `"validacion parse:"` / `"validacion_unreadable"` y `contains("Shell Rejected")` / bullets AUT-245; estos dos literales caen en `UNCLASSIFIED` y alimentan clusters efímeros `UNCLASSIFIED_*`.

## D1 — Laudos

| Ref | Pregunta | Laudo |
|-----|----------|-------|
| **L-CORPUS** | ¿Qué literales son gate? | Exactamente los dos `raw_code` de `friction_pareto` en `2026-12-14.json` (incl. backticks en `result`). Oráculo de tipificación = esos strings literales. |
| **L-VM-PREFIX** | ¿Cómo tipificar errores `ValidacionManifest:`? | Prefijo determinista `ValidacionManifest:` → `FrictionCodeDto::YamlFrontmatterInvalid` (misma familia que `validacion parse:` / `validacion_unreadable`). No nuevo enum. |
| **L-BULLET-SHELL** | ¿Cómo tipificar el bullet de desbloqueo? | Clasificar bullets markdown libres que mencionen `Shell` en contexto de bloqueo/desbloqueo headless → `FrictionCodeDto::HeadlessShellDenied`. Debe cubrir el literal exacto `- Desbloqueo: Shell + re-oráculos T0–T4 + commits.` sin exigir la subcadena `Shell Rejected`. Dedalo elige matcher mínimo (p. ej. bullet `-` + `Shell` / prefijo `- Desbloqueo:` con `Shell`) sin abrir clasificador NLP. |
| **L-NO-OPEN-REWRITE** | ¿«Agrupar variantes apto_coherence / validacion»? | **Fuera** de esta feature salvo que un tercer `UNCLASSIFIED` del mismo rollup lo exija. Prefijos AUT-225/227/245 ya tipifican esas familias; no reabrir taxonomía genérica. |
| **L-EXTRACT** | ¿Mutar `extract_raw_codes`? | Preferente: solo `map_friction_code`. Tocar `execution_telemetry_build.rs` solo si Dedalo demuestra que el literal no llega intacto al mapper. |
| **L-SOURCE-MSG** | ¿Cambiar mensaje en `validacion_manifest.rs`? | No obligatorio. La tipificación es en telemetría; el formato `ValidacionManifest: {e}` puede permanecer. |
| **L-TESTS** | ¿Oráculo? | Tests `--lib` en `sddia-io` (vía `sddia-qa run-cargo-test`): (a) ambos literales exactos del rollup → DTO esperado; (b) `custom_noise` → `Unclassified`; (c) no-regresión AUT-225 / AUT-227 / AUT-245. |
| **L-METRIC** | ¿Métrica de mejora? | Tras tipificación + re-materialización de telemetría: `UNCLASSIFIED` de esos dos `raw_code` = 0 en Pareto del corpus `2026-12-14` (o reconstrucción equivalente). No reescribir blobs históricos a mano. |
| **L-KA-TOR-01** | ¿Cierre de sellado? | Tras build release acotado + sello de cápsulas: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. |
| **L-TRUTH** | ¿Se inventa éxito? | No. Sin test verde / sin evidencia KA-TOR-01, no APTO. |
| **L-SCOPE-OUT** | ¿Fuera? | Nuevo `FrictionCodeDto`; reescritura de rollups/clusters persistidos; mutar mensajes de `parental_close_gate` / DCC; semillas KM en `docs/todos/`; bypass Cerbero / git raw destructivo. |

## D2 — Criterios observables

| ID | Criterio |
|----|----------|
| **AC-VM** | `map_friction_code("ValidacionManifest: missing field \`result\`")` → `YamlFrontmatterInvalid`; `raw_code` intacto. |
| **AC-BULLET** | `map_friction_code("- Desbloqueo: Shell + re-oráculos T0–T4 + commits.")` → `HeadlessShellDenied`; `raw_code` intacto. |
| **AC-NONREG** | Suites/oráculos AUT-225 / AUT-227 / AUT-245 + `custom_noise` → `Unclassified` siguen verdes. |
| **AC-LIB** | `sddia-qa run-cargo-test` (filtro `--lib` del crate `sddia-io` / test dedicado) verde. |
| **AC-KA-TOR-01** | Sellado post-release: contadores KA-TOR-01 en verde. |

## D3 — Fuera de alcance

- Ampliar taxonomía a todas las variantes narrativas de agentes.
- Reescribir `.SddIA/telemetry/rollups/` o `clusters/` históricos.
- Cambiar contrato de `ValidacionManifest` / schema salvo necesidad demostrada de tipificación (no prevista).
- Forjar semillas bajo `docs/todos/` desde Mayeuta/Tekton/Argos.

## D4 — Dependencias / evidencia verificada

| Hecho | Evidencia |
|-------|-----------|
| Corpus UNCLASSIFIED ×2 | `.SddIA/telemetry/rollups/2026-12-14.json` `friction_pareto` |
| Emisor `ValidacionManifest:` | `validacion_manifest.rs` L78 |
| Mapper actual | `execution_telemetry_contracts.rs` L119–178 |
| Ingesta `message` blocked | `execution_telemetry_build.rs` L37–42 |
| Predecesor tipificación bullets | AUT-245 (`Shell Rejected`, `Sin escritura de validacion.md`) |
| DoR refinada | refine-item workspace `b18d1663…` / `item.refined.md` |

## D5 — Handoff Dedalo

Consumir este cuerpo + `objectives.md` como `refined_requirements`. Blueprint (`spec.md`, `plan.md`) con oráculos rojos previos a mutación productiva; matcher mínimo L-BULLET-SHELL; tocar `extract_raw_codes` solo bajo L-EXTRACT.
