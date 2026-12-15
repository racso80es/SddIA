---

feature_name: friction-taxonomy-validacion-manifest-bullets
created: "2026-12-15"
updated: "2026-12-15"
process: feature
purpose: "Spec mecanizable — tipificar ValidacionManifest: y bullet Desbloqueo Shell en map_friction_code (AUT-253)"
base: main
scope: extender map_friction_code en sddia-io; tests --lib; sellado KA-TOR-01; sin nuevo FrictionCodeDto ni rewrite de rollups
branch_name: feat/friction-taxonomy-validacion-manifest-bullets
persist_ref: docs/features/friction-taxonomy-validacion-manifest-bullets
document_id: PBI-CORE-FRICTION-TAXONOMY-VALIDACION-MANIFEST-BULLETS
tracker_ref: AUT-253
related:
  - AUT-245
  - AUT-249
  - AUT-227
  - AUT-225
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
impacts_doc: false
execution_id: "9d712939-9521-46a5-a5f7-7643b0a03195"
---
# Especificación técnica — friction-taxonomy-validacion-manifest-bullets (`AUT-253`)

Laudos bloqueados: `L-CORPUS`..`L-SCOPE-OUT` (`clarify.md` / `objectives.md`). Esta spec fija matchers, precedencia, touchpoints y oráculos; **no** reabre el laudo.

## 0. Inventario de evidencia (pre-blueprint)

| Hecho | Evidencia |
|-------|-----------|
| Corpus UNCLASSIFIED ×2 | `.SddIA/telemetry/rollups/2026-12-14.json` `friction_pareto`: (1) `ValidacionManifest: missing field \`result\``; (2) `- Desbloqueo: Shell + re-oráculos T0–T4 + commits.` |
| Emisor VM | `validacion_manifest.rs` — `format!("ValidacionManifest: {e}")` (AUT-249 / DCC) |
| Ingesta message blocked | `execution_telemetry_build.rs` `extract_raw_codes` L37–42: si `status=="blocked"` y `message` no vacío → push **literal intacto** |
| Mapper actual | `execution_telemetry_contracts.rs` `map_friction_code`: tipifica `"validacion parse:"` / `validacion_unreadable` y `contains("Shell Rejected")` / bullets AUT-245; **no** `ValidacionManifest:` ni `- Desbloqueo:` |
| Predecesores | AUT-225 / AUT-227 / AUT-245 (no-regresión obligatoria) |

### Decisión L-EXTRACT (cerrada)

**No mutar** `execution_telemetry_build.rs`. El literal del bullet llega intacto al mapper vía `message`+`blocked`. Solo `map_friction_code` (+ tests). Reabrir L-EXTRACT solo si Ola 0 demuestra que el string no alcanza el mapper.

### Decisión L-SOURCE-MSG (cerrada)

**No mutar** el formato en `validacion_manifest.rs`. Tipificación telemetría-only.

## 1. Mapeo canónico (`AC-VM` / `AC-BULLET`)

| Señal `raw_code` (post-`trim`) | Matcher mínimo | `FrictionCodeDto` | Conservar `raw_code` |
|--------------------------------|----------------|-------------------|----------------------|
| Prefijo `ValidacionManifest:` (incl. literal exacto del corpus) | `trimmed.starts_with("ValidacionManifest:")` | `YamlFrontmatterInvalid` | Sí (string original, no solo trimmed) |
| Bullet desbloqueo Shell (literal exacto del corpus) | `trimmed.starts_with("- Desbloqueo:") && trimmed.contains("Shell")` | `HeadlessShellDenied` | Sí |

### 1.1 Pseudocódigo de inserción (orden)

1. Tras el ramal `trimmed.starts_with("validacion parse:")` (familia YAML frontmatter), añadir el prefijo `ValidacionManifest:` → misma DTO.
2. Extender el ramal Shell existente **sin** exigir `Shell Rejected`:

```text
contains("Shell Rejected")
  OR (starts_with("- Desbloqueo:") AND contains("Shell"))
  → HeadlessShellDenied
```

3. Conservar intactos matchers AUT-225 / AUT-227 / AUT-245 (`ParentalCloseGateBlocked`, `Sin escritura de \`validacion.md\``, etc.).
4. `custom_noise` y cualquier no-match → `Unclassified`.
5. **Prohibido** nuevo valor de `FrictionCodeDto` / entrada schema nueva (`L-SCOPE-OUT`).

### 1.2 Fuera de matcher (no abrir NLP)

- Bullets genéricos con `Shell` que **no** empiecen por `- Desbloqueo:` (salvo los ya cubiertos por `Shell Rejected`).
- Variantes narrativas `apto_coherence` / validacion libres (`L-NO-OPEN-REWRITE`).

## 2. Touchpoints productivos

| Path (repo-relative) | Acción |
|----------------------|--------|
| `SddIA/sddia-io/src/execution_telemetry_contracts.rs` | Matchers §1 + test `--lib` dedicado |
| `SddIA/sddia-io/src/execution_telemetry_build.rs` | **Sin cambio** (L-EXTRACT cerrado) |
| Schema / enum `FrictionCodeDto` | **Sin cambio** |
| `validacion_manifest.rs` | **Sin cambio** |
| `.SddIA/telemetry/rollups/` / `clusters/` | **Sin rewrite manual** |

## 3. Criterios de aceptación + oráculos (Ola 0)

> Cada AC declara oráculo mecánico. Captura en rojo (`oracle-red.log` bajo `persist_ref`) **antes** de mutación productiva (KZ-PRM-01).

| ID | Criterio | Oráculo mecánico ejecutable (Ola 0) |
|----|----------|-------------------------------------|
| **AC-VM** | `map_friction_code("ValidacionManifest: missing field \`result\`")` → `YamlFrontmatterInvalid`; `raw_code` idéntico al input. | `sddia-qa run-cargo-test` — crate `sddia-io`, filtro test `aut253_validacion_manifest_and_bullet_shell` (o nombre forjado equivalente); aserción VM en rojo pre-fix. |
| **AC-BULLET** | `map_friction_code("- Desbloqueo: Shell + re-oráculos T0–T4 + commits.")` → `HeadlessShellDenied`; `raw_code` intacto. | Mismo test `--lib`; aserción bullet en rojo pre-fix. |
| **AC-NONREG** | AUT-225 / AUT-227 / AUT-245 + `custom_noise` → `Unclassified` sin regresión. | Re-ejecutar tests existentes `aut225_*` / `aut227_*` / `aut245_three_unclassified_rollup_buckets` + aserción `custom_noise` en el test AUT-253. |
| **AC-LIB** | Suite `--lib` relevante verde. | `sddia-qa run-cargo-test` (filtro `--lib` / test dedicado `sddia-io`); evidencia real; sin inventar APTO. |
| **AC-KA-TOR-01** | Post build release acotado + sello: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. | `verify-compiled-capsules` / flujo sellado canónico post-rebuild `-p` stale; evidencia KA-TOR-01. |

### 3.1 Nombre de test canónico

`aut253_validacion_manifest_and_bullet_shell` en `execution_telemetry_contracts.rs` `mod tests`:

1. Literal VM del corpus → `YamlFrontmatterInvalid` + `raw_code` round-trip.
2. Literal bullet del corpus → `HeadlessShellDenied` + `raw_code` round-trip.
3. `custom_noise` → `Unclassified`.
4. Smoke no-regresión: al menos un literal AUT-245 Shell Rejected y un prefijo AUT-225 (`validacion parse:`) siguen tipificados.

## 4. Métrica (L-METRIC)

Tras tipificación + **re-materialización** de telemetría (no edición manual de blobs): esos dos `raw_code` dejan de aparecer como `UNCLASSIFIED` en Pareto del corpus `2026-12-14` (o reconstrucción equivalente). Gate de cierre documental = oráculos §3, no el rewrite del rollup.

## 5. Impacto en Documentación

`impacts_doc: false` — sin README/manuales de usuario; cascada `features-documentation-pattern` bajo `persist_ref` únicamente.

## 6. Declaración de Impacto de Artefactos (DIA)

| Clase | Impacto |
|-------|---------|
| Genoma indexado (`agents/` `skills/` `process/` `norms/` …) | Ninguno |
| Schema capability / `FrictionCodeDto` | Ninguno (reuso DTOs) |
| Crate `sddia-io` | Sí — `map_friction_code` + tests |
| Telemetría histórica persistida | Ninguno (no rewrite) |
| EDA coverage / entity-manager | N/A (sin entidades nuevas) |

## 7. Invariantes

- Git solo `skill:git-manager` (o evidencia nativa PPR equivalente).
- KM / `docs/todos/`: solo `agent:cumulo` o `Kaizen_Alert_Required`.
- Verdad objetiva (`L-TRUTH`): sin test verde / sin evidencia KA-TOR-01 → no `global: APTO`.
- No bypass Cerbero; no `SDDIA_SKIP_HOOKS` global.
