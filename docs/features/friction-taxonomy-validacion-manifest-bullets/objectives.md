---


feature_name: friction-taxonomy-validacion-manifest-bullets
created: "2026-12-15"
updated: "2026-12-15"
process: feature
purpose: "Objetivos estabilizados — tipificar ValidacionManifest: y bullets Shell libres en map_friction_code (AUT-253)"
branch_name: feat/friction-taxonomy-validacion-manifest-bullets
persist_ref: docs/features/friction-taxonomy-validacion-manifest-bullets
document_id: PBI-CORE-FRICTION-TAXONOMY-VALIDACION-MANIFEST-BULLETS
tracker_ref: AUT-253
related:
  - AUT-245
  - AUT-249
  - AUT-227
  - AUT-225
status: requisitos-estabilizados
phase: mayeuta-stabilization
agents: mayeuta
execution_id: "9d712939-9521-46a5-a5f7-7643b0a03195"
---
# Objetivos — friction-taxonomy-validacion-manifest-bullets

## Misión

Tipificar las **2** cubetas `UNCLASSIFIED` del rollup `2026-12-14` (`friction_pareto`) en `map_friction_code`: prefijo `ValidacionManifest:` → `YamlFrontmatterInvalid`, y bullet markdown libre de desbloqueo con `Shell` → `HeadlessShellDenied`; tests `--lib` + KA-TOR-01; sin regresión AUT-225/227/245.

Tracker **AUT-253** (`document_id: PBI-CORE-FRICTION-TAXONOMY-VALIDACION-MANIFEST-BULLETS`).

## Requisito estable (qué)

1. **Prefijo `ValidacionManifest:`** — todo `raw_code` que empiece por `ValidacionManifest:` (incl. el literal exacto `ValidacionManifest: missing field \`result\``) mapea a `FrictionCodeDto::YamlFrontmatterInvalid`, conservando `raw_code`.
2. **Bullet Shell libre** — el literal exacto `- Desbloqueo: Shell + re-oráculos T0–T4 + commits.` (y matcher mínimo Dedalo alineado a L-BULLET-SHELL) mapea a `FrictionCodeDto::HeadlessShellDenied`, conservando `raw_code`.
3. **Verificación** — tests unitarios `--lib` vía `sddia-qa run-cargo-test` cubren ambos literales del corpus + `custom_noise → Unclassified` + no-regresión AUT-225/227/245; KA-TOR-01 verde post-sellado release.
4. **Métrica** — esos dos `raw_code` dejan de aparecer como `UNCLASSIFIED` en Pareto tras tipificación/re-materialización; no reescritura manual de rollups/clusters históricos.

## Alcance

| Incluye | Excluye |
|---------|---------|
| `SddIA/sddia-io/src/execution_telemetry_contracts.rs` (`map_friction_code`) | Nuevo valor de `FrictionCodeDto` |
| Tests `--lib` corpus `2026-12-14` | Reescribir `.SddIA/telemetry/rollups/` / `clusters/` |
| KA-TOR-01 post build/sello | Ampliar taxonomía narrativa genérica / apto_coherence libre |
| Opcional: `execution_telemetry_build.rs` solo si L-EXTRACT | Mutar mensaje fuente en `validacion_manifest.rs` (no requerido) |
| Cascada `features-documentation-pattern` | Semillas KM en `docs/todos/`; bypass Cerbero |

## Criterios de aceptación

| ID | Criterio | Verificación |
|----|----------|--------------|
| **AC-VM** | Literal `ValidacionManifest: missing field \`result\`` → `YamlFrontmatterInvalid`. | Test `--lib` sddia-io. |
| **AC-BULLET** | Literal `- Desbloqueo: Shell + re-oráculos T0–T4 + commits.` → `HeadlessShellDenied`. | Test `--lib` sddia-io. |
| **AC-NONREG** | AUT-225 / AUT-227 / AUT-245 + `custom_noise` → `Unclassified` sin regresión. | Suites/oráculos existentes + nuevo test. |
| **AC-LIB** | Suite `--lib` relevante verde vía `sddia-qa run-cargo-test`. | Corrida autorizada; sin inventar APTO. |
| **AC-KA-TOR-01** | Sellado: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. | Evidencia KA-TOR-01. |

## Ley aplicada

- `features-documentation-pattern` — un `.md` por fase; frontmatter YAML obligatorio.
- Git exclusivamente vía `skill:git-manager` (o evidencia nativa equivalente).
- KM / `docs/todos/`: solo `agent:cumulo` o evento `Kaizen_Alert_Required`.
- Jerarquía: Acción → Agente → Skill → Tools.
- Verdad objetiva: no inventar éxito ni fabricar evidencia de tests/Cerbero.

## Dependencias

- **AUT-245** — bullets `Shell Rejected` / `Sin escritura de validacion.md` (no-regresión; extender familia Shell).
- **AUT-249** — origen del `ValidacionManifest:` en DCC.
- **AUT-225 / AUT-227** — prefijos/cubetas previas (no-regresión).
- Rutas locked: `SddIA/sddia-io/src/execution_telemetry_contracts.rs`, `SddIA/sddia-io/src/execution_telemetry_build.rs`, `SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/validacion_manifest.rs`, `.SddIA/telemetry/rollups/2026-12-14.json`.

## Handoff a Dedalo

Consumir este cuerpo + `clarify.md` como `refined_requirements`. Blueprint (`spec.md`, `plan.md`) con oráculos mecánicos previos a mutación productiva; matcher mínimo L-BULLET-SHELL; `extract_raw_codes` solo bajo L-EXTRACT.
