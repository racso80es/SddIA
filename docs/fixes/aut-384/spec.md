---
feature_name: aut-384
created: "2027-01-02"
process: bug-fix
phase: design
agent: dedalo
branch_name: fix/aut-384
persist_ref: docs/fixes/aut-384
pbi_ref: AUT-384
tracker_ref: AUT-384
base: "9eb1d701"
head: "9eb1d701"
status: ready_for_execution
norm_ref: features-documentation-pattern
dedalo_verdict: ok
execution_id: "095eec21-868f-4aaa-a382-e07e33fb571d"
scope: "map_friction_code clasifica seis literales Persistencia v2 del rollup 2027-01-01 reutilizando variantes existentes; SCHEMA_VERSION 1.1.0 y DTOs intactos"
---
# Spec — AUT-384: clasificar literales de Persistencia v2 en `map_friction_code`

Entrada: `docs/fixes/aut-384/objectives.md` + `objectives.json` + `async_inputs.json`. PBI refinado: `.SddIA/workspaces/refine-item/76eb7e73-0028-4559-b02c-e0065adf60eb/item.refined.md`. Canal tracker: `.SddIA/state/tracker-outbound/AUT-384.jsonl` (solo operaciones). Fichero local `AUT-384` ausente. `docs/audits/AUT-384.md` ausente en esta fase.

Dedalo no produce código. Se emite `plan.md` porque el fix tiene Ola 0, mapeo exacto y oráculos `--lib` en `sddia-io`. Persistencia de este expediente: **V2** (`objectives.json` presente). `spec.md` permanece solo `.md`. `plan.md` es slot pareado: el intercept MCP debe emitir el par.

Raíces: `SIO = SddIA/sddia-io/src/execution_telemetry_contracts.rs`; `SWCP = SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src`; `EP = SddIA/engine/execute-process/src/engine`.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión Persistencia v2 + AC-1..AC-3 (`open`) |
| `objectives.json` | OK — mismos AC `open`; `derived.open_ids` = AC-1..AC-3 |
| Semilla `async_inputs.bug_summary` | OK — seis literales SSOT; tests `--lib`; ABI 1.1.0 |
| PBI refinado AUT-384 | OK — raw exactos del rollup `2027-01-01`; variantes `AptoCoherenceOpenPhases` / `DocCoherence` / `YamlFrontmatterInvalid` |
| Canal `AUT-384.jsonl` | OK — último `bug-fix` @ `2027-01-02T14:42:42Z`; sin cuerpo SSOT |
| Fichero PBI `AUT-384` | **Ausente** |
| Código vivo | OK — anclas abajo |
| Baseline git (MCP `git_status` + refs) | Rama `fix/aut-384`; HEAD = `main` = `origin/main` = `9eb1d701d34136d81cbd8031849ff1967dba61f9` |
| Porcelain MCP | `?? docs/fixes/aut-384/` |
| Oráculos de diseño (esta sesión) | Ver tabla de baseline |
| `plan.md` | **Emitido** (blueprint Tekton) |

### Baseline de diseño (live, sin inventar)

| Oráculo | Resultado |
|---------|-----------|
| `sddia-qa verify-process-integrity` | `verify-process-integrity: OK` |
| `sddia-qa run-cargo-test --json -- -p sddia-io --lib` | **62 passed / 0 failed** |
| `sddia-qa run-cargo-test --json -- -p execute-process --lib aut354_ac3_p7_line_budget` | ok |
| `sddia-qa verify-contracts-parity --json` | `ok: true`, `checked_schemas: 19` |
| `sddia-qa verify-compiled-capsules --json` | `binary_count: 3`, `crate_count: 43`, `stale_count: 40`, `missing_count: 0`, `success: false` |

`cargo` directo y `rg` no están en la whitelist de `run_check`; los tests se oracularon vía `SddIA/target/release/sddia-qa`. KA-TOR-01 no está verde en esta sesión de diseño: Tekton lo restablece en L3; Dedalo no inventa `stale_count: 0`.

## Problema

El rollup `.SddIA/telemetry/rollups/2027-01-01.json` registra seis cubetas `UNCLASSIFIED` cuyos `raw_code` son literales deterministas de Persistencia v2. `map_friction_code` (`SIO`) no tiene ramas para esos raw: caen al `match` exacto, fallan, y `classify_agent_prose` devuelve `Unclassified`.

Consecuencia: `friction_pareto` fragmenta fallos de gate v2 (fases abiertas, integridad dual, sello sin APTO, AC abiertos) como ruido no clasificado. El enum `FrictionCodeDto` y el schema `sddia.process.execution-telemetry` 1.1.0 ya tienen cubetas canónicas suficientes.

## Causa raíz (HEAD `9eb1d701`)

| Pieza | Hecho verificado |
|-------|------------------|
| `map_friction_code` | Prefijos AUT-225/227/333/365 y `match` exacto de tokens históricos. Ninguno de los seis raw del rollup aparece. Default: `classify_agent_prose` → `Unclassified`. |
| `Plan v2 con fases abiertas` | SSOT `SWCP/ops/epoch_gates.rs` `check_phases`: `message: "Plan v2 con fases abiertas"`. Familia C3 / `AptoCoherenceOpenPhases`. |
| `APTO v2 con criterios o checks abiertos` | SSOT `evaluate_apto_coherence_v2`: `message: "APTO v2 con criterios o checks abiertos"`. Familia C5 / `DocCoherence` (igual que `global APTO incoherente con matriz AC/CA no cerrada:`). |
| Integridad dual | `V2SlotError` Display = `{slot}: {variant}: {error}`. `CycleArtifactStoreError`: `state integrity mismatch: state_sha256` / `narrative integrity mismatch: narrative_sha256`. Rollup: `plan: StateIntegrityMismatch: …`, `objectives: NarrativeIntegrityMismatch: …`, `execution: NarrativeIntegrityMismatch: …`. |
| Sello sin APTO | SSOT `EP/diff_seal.rs` `validacion_ready_for_seal` v2: `Err("global no apto; se exige apto")`. El builder normaliza prosa (`normalize_friction_prose` recorta `;`) y el rollup guarda `global no apto se exige apto`. |
| ABI | `ProcessExecutionTelemetryDto::SCHEMA_VERSION = "1.1.0"`. Schema enum ya incluye `APTO_COHERENCE_OPEN_PHASES`, `DOC_COHERENCE`, `YAML_FRONTMATTER_INVALID`. Test `schema_version_is_v110` verde. |
| Tests actuales | `sddia-io --lib` 62 passed. Cero tests `aut384_*`. |

`YamlFrontmatterInvalid` queda en el catálogo permitido por el PBI; **ninguno** de los seis literales es parse YAML. No se usa esa variante en este fix.

## Directrices (D1–D10)

| ID | Decisión |
|----|----------|
| **D1** | `map_friction_code` clasifica los seis raw del rollup `2027-01-01` (tras `trim`) a variantes **existentes**. Cero variantes nuevas en `FrictionCodeDto`. |
| **D2** | Tabla vinculante: `Plan v2 con fases abiertas` → `AptoCoherenceOpenPhases`. `APTO v2 con criterios o checks abiertos` → `DocCoherence`. Los tres Display de integridad del rollup → `DocCoherence`. `global no apto se exige apto` → `DocCoherence`. |
| **D3** | El productor vivo del sello emite `global no apto; se exige apto`. `map_friction_code` acepta **ambas** formas exactas (con y sin `;`) hacia `DocCoherence`, porque `CODE_KEYS` puede entregar el mensaje crudo y el builder de fase blocked entrega la prosa normalizada. |
| **D4** | Matching **exacto** tras `trim`. Padding de espacios se acepta (mismo patrón AUT-333). Prefijo o sufijo extra → `Unclassified` (AC-2 affixes). No usar `starts_with` / `contains` sobre estos literales. |
| **D5** | Hermanos de integridad no listados en el rollup (`objectives: StateIntegrityMismatch: …`, `validacion: NarrativeIntegrityMismatch: …`, etc.) quedan **fuera de alcance**. No ampliar a patrón de slot. |
| **D6** | `SCHEMA_VERSION` permanece `1.1.0`. Cero cambio de DTOs, serde, schema JSON ni `FrictionCodeDto`. `raw_code` conserva el input original (sin reescribir). |
| **D7** | Superficie de producto: solo `SIO` (`map_friction_code` + tests `--lib` `aut384_*`). `0` en `sddia-core/`, `0` en `execute-process/Cargo.toml`, `0` gates v2, `0` rollup. Permiso P7 acotado a `sddia-io` (PBI). |
| **D8** | Tests `--lib` en `sddia-io`: cubren los seis literales del rollup, la forma SSOT con `;`, padding, affixes rechazados, y ABI (`SCHEMA_VERSION` + deny unknown fields ya existente). |
| **D9** | Ola 0: añadir tests `aut384_*` **antes** de mutar `map_friction_code`; capturar rojo en `docs/fixes/aut-384/oracle-red.log`. Prohibido inventar rojo si el test ya pasa. |
| **D10** | Dedalo / Tekton / Argos **no** cierran a mano `objectives.*`. Git de producto solo `skill:git-manager`. KM: `0` writes `docs/todos/**`. No mutar genoma `bug-fix.md`. |

## Solución (Tekton)

### L0 — Ola 0 (oráculo rojo)

Antes de mutar `map_friction_code`:

1. Añadir en `SIO` tests `aut384_*` que fallen contra HEAD (los seis raw → hoy `Unclassified`).
2. Capturar rojo en `docs/fixes/aut-384/oracle-red.log`.
3. Reejecutar baseline de diseño (tabla arriba) y anexar.

### L1 — Ramas exactas en `map_friction_code`

Tras `let trimmed = raw.trim();`, añadir igualdades exactas **antes** de `classify_agent_prose` (pueden vivir en el `match trimmed` existente):

```text
"Plan v2 con fases abiertas"
  -> AptoCoherenceOpenPhases
"APTO v2 con criterios o checks abiertos"
  -> DocCoherence
"plan: StateIntegrityMismatch: state integrity mismatch: state_sha256"
  -> DocCoherence
"objectives: NarrativeIntegrityMismatch: narrative integrity mismatch: narrative_sha256"
  -> DocCoherence
"execution: NarrativeIntegrityMismatch: narrative integrity mismatch: narrative_sha256"
  -> DocCoherence
"global no apto se exige apto"
  -> DocCoherence
"global no apto; se exige apto"
  -> DocCoherence
```

No reordenar prefijos AUT-225/227. No tocar `FrictionCodeDto`.

### L2 — Tests `--lib` (AC-2 / AC-3)

Filtro `aut384` en `sddia-qa run-cargo-test --json -- -p sddia-io --lib aut384`.

| Test | Esperado |
|------|----------|
| `aut384_six_persistence_v2_literals_are_classified` | Los seis raw del rollup → variante D2; ninguno `Unclassified`; `raw_code` intacto |
| `aut384_seal_ssot_semicolon_form_maps_doc_coherence` | `global no apto; se exige apto` → `DocCoherence` |
| `aut384_trimmed_padding_still_classifies` | padding de espacios en al menos un literal de cada cubeta D2 → misma variante; `raw_code` conserva el padding |
| `aut384_exact_literals_reject_affixes` | prefijo o sufijo extra sobre cada uno de los seis → `Unclassified` |
| `aut384_schema_version_and_dto_abi_unchanged` | `SCHEMA_VERSION == "1.1.0"`; serde de `AptoCoherenceOpenPhases` / `DocCoherence` intacto; `FrictionCodeEntryDto` sigue denegando campo extra |

Regresión: `aut225_*`, `aut227_*`, `aut333_*`, `aut365_*`, `schema_version_is_v110`, `friction_unclassified_preserves_raw`.

### L3 — Higiene

| Gate | Criterio |
|------|----------|
| Tests | `sddia-qa run-cargo-test --json -- -p sddia-io --lib` verde; filtro `aut384` cubre L2 |
| ABI | schema `sddia.process.execution-telemetry` 1.1.0 sin edición; `verify-contracts-parity --json` → `ok: true` |
| P7 | `0` `sddia-core/`; `0` `execute-process/Cargo.toml`; `aut354_ac3_p7_line_budget` ≤ `109000`; diff de producto limitado a `sddia-io` |
| KA-TOR-01 | Recompilar dependientes de `sddia-io` (`sddia-io` no es cápsula; sí lo son consumidores release+debug: `execute-process`, `sddia-qa`, `sddia-telemetry-rollup` y el resto stale). `verify-compiled-capsules --json` → `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` |
| Genoma | `0` mutación `bug-fix.md` / agents / norms |
| KM | `0` writes `docs/todos/**` |
| Persist | `implementation.md` + `execution.md` (+ json V2) + `oracle-green.log` de **este** `execution_id` |

## Criterios de aceptación

| ID | Criterio | Oráculo mecánico ejecutable (Ola 0) |
|----|----------|-------------------------------------|
| **AC-1** | `map_friction_code` clasifica los seis literales SSOT/rollup sin `UNCLASSIFIED`, reutilizando variantes existentes | `sddia-qa run-cargo-test --json -- -p sddia-io --lib aut384_six_persistence_v2_literals_are_classified` + `aut384_seal_ssot_semicolon_form_maps_doc_coherence` |
| **AC-2** | Tests unitarios `--lib` en `sddia-io` cubren los seis literales y affixes rechazados | `--lib aut384_six_persistence_v2_literals_are_classified` + `aut384_exact_literals_reject_affixes` + `aut384_trimmed_padding_still_classifies` |
| **AC-3** | `SCHEMA_VERSION` 1.1.0 y DTOs sin cambios (retrocompat ABI) | `--lib aut384_schema_version_and_dto_abi_unchanged` + `schema_version_is_v110` + `verify-contracts-parity --json` |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SIO` (`execution_telemetry_contracts.rs`) | Ramas exactas D2/D3; tests `aut384_*` |
| `SddIA/contracts/sddia.process.execution-telemetry.schema.json` | `0` |
| `FrictionCodeDto` / DTOs telemetry | `0` |
| `sddia-core/`, `sw-cycle-persist`, `execute-process` gates | `0` |
| `execute-process/Cargo.toml` | `0` |
| `docs/fixes/aut-384/` | artefactos de ciclo; Dedalo escribe `spec.md` + `plan.md` |

## Fuera de alcance

- Inflar `FrictionCodeDto` o subir `SCHEMA_VERSION`.
- Reescribir gates Persistencia v2, `normalize_friction_prose` o el rollup.
- Clasificar hermanos de integridad no presentes en el rollup `2027-01-01`.
- Mapear `APTO v2 sin ejecución o con elementos bloqueados` (no está en los seis).
- Usar `YamlFrontmatterInvalid` para estos literales.
- Cierre manual de `objectives.*` de AUT-384.
- Semillas Kaizen bajo `docs/todos/`.
- Push / force-push / edición de `_agent_handoff.md`.
- Mutar `sddia-core` o genoma.

## Riesgos / no-regresión

- Prefijos existentes (`apto_coherence`, `FAIL_F2_DOC`, `validacion parse:`) no deben capturar estos raw; las igualdades D2 van en el `match` exacto.
- `custom_noise` sigue `Unclassified`.
- Affix `Plan v2 con fases abiertas extra` debe seguir `Unclassified` (D4).
- El mensaje SSOT con `;` y el raw del rollup sin `;` deben ambos clasificar (D3).
- Porcelain `?? docs/fixes/aut-384/` es persist in-scope.
- PBI local ausente: cuerpo tomado del refine `item.refined.md`; no inventar Linear.
- KA-TOR-01 live de diseño está rojo (`stale_count: 40`); no es regresión de este diff aún inexistente; L3 lo cierra.

## Dependencias

| Ítem | Relación |
|------|----------|
| AUT-225 / AUT-227 | prefijos y cubetas `map_friction_code` |
| AUT-333 / AUT-365 | literales exactos + rechazo de affixes |
| AUT-371 | gates v2 y mensajes `Plan v2…` / `APTO v2…` |
| AUT-372 | sello v2; `validacion_ready_for_seal` |
| AUT-163 | schema telemetry 1.1.0 |

## Remisiones

| Ítem | Destino |
|------|---------|
| Mapper | `SIO` `map_friction_code` |
| Mensaje fases | `SWCP/ops/epoch_gates.rs` `check_phases` |
| Mensaje AC | `SWCP/ops/epoch_gates.rs` `evaluate_apto_coherence_v2` |
| Display integridad | `SWCP/ops/epoch_gates.rs` `V2SlotError` + `SddIA/sddia-core/src/ports/cycle_artifact_store/error.rs` |
| Sello sin APTO | `EP/diff_seal.rs` `validacion_ready_for_seal` |
| Normalización | `SIO` `normalize_friction_prose`; `SddIA/sddia-io/src/execution_telemetry_build.rs` |
| Rollup evidencia | `.SddIA/telemetry/rollups/2027-01-01.json` `friction_pareto` |
| Schema | `SddIA/contracts/sddia.process.execution-telemetry.schema.json` version `1.1.0` |

## Nota blueprint

Se emite `plan.md`: Ola 0 + L1–L3, oráculos y superficies. Tekton lo consume como contrato de ejecución.

## Ley aplicada

- `features-documentation-pattern`; proceso `bug-fix`; Dedalo no produce código de producto.
- Git de producto exclusivamente vía `skill:git-manager`. Evidencia de esta fase: MCP `git_status` + refs `.git` materializadas (cápsula `git-manager` no se invocó como tool; no se invocó git raw).
- KM / `docs/todos/`: esta fase no escribe semillas.
- Aduana MCP `sddia-workspace-server` para artefactos bajo `persist_ref` (`PersistKind::Fix` → `docs/fixes/aut-384`).
