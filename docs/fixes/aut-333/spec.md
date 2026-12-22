---
feature_name: aut-333
created: "2026-12-22"
process: bug-fix
phase: design
branch_name: fix/aut-333
persist_ref: docs/fixes/aut-333
pbi_ref: AUT-333
tracker_ref: AUT-333
execution_id: "eb2270f6-9b01-4a8a-8bdc-a3b45c888748"
priority: high
effort_est: S
value_class: FRICCION
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - AUT-225
  - AUT-227
  - AUT-245
  - AUT-253
  - AUT-261
  - AUT-230
  - AUT-312
impacts_doc: false
dedalo_verdict: ok
---

# Spec — AUT-333: tipificar `PROCESS_INTERRUPTED`, `CAPABILITY_PROVIDER_MISMATCH` y YAML ilegible de `validacion.md`

Entrada: `objectives.md` (misión inyectada) + semilla de runtime **AUT-333**. PersistKind::Fix → `docs/fixes/aut-333` (`sw_cycle_persist` `resolve_persist_ref` kind `bug-fix` slug `aut-333` → `canonical: docs/fixes/aut-333`).
Este `spec.md` más `plan.md` son el contrato de Tekton. Hay blueprint porque el arreglo tiene Ola 0, variantes aditivas de enum, sync de schema, mapper, vacunas `--lib` y rebuild de consumidores de `sddia-io`.

La misión en `objectives.md` queda recortada en «cubrir los». La semilla del runtime completa: «cubrir los 3 casos y regresiones con tests unitarios `--lib` en `sddia-io`». ACs anclados a esa semilla completa + árbol.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — rama `fix/aut-333`, `persist_ref`, `execution_id`. Misión truncada en disco; se completa con la semilla del prompt. |
| Semilla runtime AUT-333 | OK — añadir `ProcessInterrupted` y `CapabilityProviderMismatch` a `FrictionCodeDto`; sync `SddIA/contracts/sddia.process.execution-telemetry.schema.json`; mapear `PROCESS_INTERRUPTED`, `CAPABILITY_PROVIDER_MISMATCH` y el prefijo `validacion.md frontmatter YAML ilegible:` → `YamlFrontmatterInvalid`; vacunas `--lib` en `sddia-io`. |
| Cuerpo Linear AUT-333 | Canal `.SddIA/state/tracker-outbound/AUT-333.jsonl` sólo registra refine/lifecycle. Texto del issue no materializado vía MCP. |
| `SddIA/sddia-io/src/execution_telemetry_contracts.rs` | OK — enum sin las dos variantes; `map_friction_code` no cubre los tres `raw_code`; sí cubre `validacion parse:`, `ValidacionManifest:`, `validacion_unreadable`. |
| Schema en disco | OK — enum hasta `PARENTAL_CLOSE_GATE_BLOCKED` + `UNCLASSIFIED`. Faltan `CONTRABANDO_SUSTRATO`, `ESPERA_SINCRONA_O_SONDEO`, `PEGAMENTO_COGNITIVO` (DTO Rust ya los tiene, AUT-261) y faltarán las dos variantes nuevas. |
| `execution_telemetry_build.rs` `extract_raw_codes` | OK — recoge `di_gate_code`, `di_resolve_code`, `error_code`, `failed_phase_code`; si `status==blocked` también `message`. |
| Emisores | OK — `apply_interrupt_to_entry` pone `error_code=PROCESS_INTERRUPTED`; DI gate/resolver emiten `CAPABILITY_PROVIDER_MISMATCH`; `check_validacion_global_schema` produce `validacion.md frontmatter YAML ilegible: {e}` y `capsule_feature_pbi_archive` lo publica en `message` con `status: blocked`. |
| Rollup `.SddIA/telemetry/rollups/2026-12-22.json` | OK — Pareto `UNCLASSIFIED`: `PROCESS_INTERRUPTED` (freq 2), prefijo YAML ilegible (freq 1), `CAPABILITY_PROVIDER_MISMATCH` (freq 5). |
| `sddia-telemetry-rollup` `normalize_friction_entry` | OK — reclasifica `Unclassified` vía `map_friction_code` al agrupar. Cero rewrite manual de rollups. |
| MCP `git_status` | `?? docs/fixes/aut-333/` |
| MCP `sw_cycle_persist` | `persist_ref: docs/fixes/aut-333`, `legacy_alias: false`. |
| `sddia-qa` / `cargo` / `rg` en Diseño | `rg`/`grep` denegados por Cerbero MCP. `sddia-qa` ausente de PATH. Oráculos de compilación quedan a Tekton en host autorizado. |

Carga Dedalo: `SddIA/core/cumulo.paths.json` leído (SSOT topológico); `features-documentation-pattern` v1.3.0 + proceso `bug-fix` como pack activo; RBAC Tekton (`ecosystem-evolution`, `filesystem-ops`, `source-control`, `system-operations`) cubre `skill:filesystem-manager`, `skill:git-manager` y `skill:shell-executor`. Requisitos mecanizables: no escala a Mayeuta.

## Problema

`map_friction_code` deja tres señales vivas del motor en `Unclassified`:

```text
phase.error_code = PROCESS_INTERRUPTED
  → extract_raw_codes recoge error_code
  → map_friction_code → Unclassified

phase.di_gate_code | di_resolve_code = CAPABILITY_PROVIDER_MISMATCH
  → extract_raw_codes recoge esos keys
  → map_friction_code → Unclassified

phase.status=blocked + message = "validacion.md frontmatter YAML ilegible: …"
  → extract_raw_codes recoge message
  → map_friction_code → Unclassified
    (el reason validacion_unreadable sí mapearía, pero extract_raw_codes no lee reasons)
```

El Pareto del día agrupa esas tres familias como `UNCLASSIFIED` + `raw_code`. `FrictionCodeDto` tampoco puede serializar cubetas propias para las dos señales SCREAMING. El schema en disco queda detrás del DTO.

Impacto: fricción de interrupción, mismatch DI y YAML ilegible de `validacion.md` invisibles en taxonomía; huella de anomalía usa el `raw` normalizado en lugar del token canónico; rollup no agrupa por código estable.

## Reproducción (locked)

1. `fs_read` `execution_telemetry_contracts.rs` → `FrictionCodeDto` termina en `PegamentoCognitivo` + `Unclassified`; el `match trimmed` no lista `PROCESS_INTERRUPTED` ni `CAPABILITY_PROVIDER_MISMATCH`; la cadena de prefijos YAML no incluye `validacion.md frontmatter YAML ilegible:`.
2. `fs_read` `sddia.process.execution-telemetry.schema.json` → `FrictionCodeDto.enum` sin los dos tokens nuevos (y sin los tres AUT-261 ya presentes en Rust).
3. `fs_read` rollup `2026-12-22.json` → las tres familias aparecen como `UNCLASSIFIED`.
4. En host autorizado: `map_friction_code("PROCESS_INTERRUPTED")`, `map_friction_code("CAPABILITY_PROVIDER_MISMATCH")` y `map_friction_code("validacion.md frontmatter YAML ilegible: mapping values are not allowed in this context at line 56 column 127")` → hoy `Unclassified`.

Ola 0 captura este rojo **antes** de mutar producto.

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| Emisor interrupción | `executor.rs` `apply_interrupt_to_entry`: `status=interrupted`, `error_code=PROCESS_INTERRUPTED` |
| Emisor DI | `capability_di_gate` / `capability_di_resolver`: `as_str()` → `CAPABILITY_PROVIDER_MISMATCH`; executor escribe `di_gate_code` / `di_resolve_code` |
| Emisor YAML | `apto_coherence.rs` `check_validacion_global_schema`: `message = format!("validacion.md frontmatter YAML ilegible: {e}")`; archive lo copia a fase `blocked` |
| Ingesta | `extract_raw_codes` ya entrega esos literales al mapper. Doctrina L-EXTRACT AUT-253: el builder se conserva |
| Mapper | `map_friction_code` cae al `_ => Unclassified` |
| Enum / schema | DTO sin variantes nuevas; schema de disco además omite tokens AUT-261 ya serializables |
| Rollup | `friction_normalize` re-mapea `Unclassified`; el arreglo del mapper basta para el Pareto posterior |

## Directrices (D1–D8)

| ID | Decisión |
|----|----------|
| **D1** | Variantes aditivas en `FrictionCodeDto`, inmediatamente antes de `Unclassified`: `ProcessInterrupted`, `CapabilityProviderMismatch`. `#[serde(rename_all = "SCREAMING_SNAKE_CASE")]` produce `PROCESS_INTERRUPTED` y `CAPABILITY_PROVIDER_MISMATCH`. `SCHEMA_VERSION` permanece `1.1.0` (aditivo, igual que AUT-245/AUT-261). |
| **D2** | Sync de schema: el enum de disco lista **todos** los tokens serde del `FrictionCodeDto` post-fix. Incluye los dos nuevos y restaura `CONTRABANDO_SUSTRATO`, `ESPERA_SINCRONA_O_SONDEO`, `PEGAMENTO_COGNITIVO` ya presentes en Rust. `verify-contracts-parity` solo compara `required`/`properties`; el oráculo de enum es `fs_read` + vacuna de token serde. Conservar `$id`, `x-sddia.version` `1.1.0` y el resto del fichero. |
| **D3** | `PROCESS_INTERRUPTED` y `CAPABILITY_PROVIDER_MISMATCH`: literal exacto tras `trim` (doctrina AUT-261). Prefijo o sufijo → `Unclassified`. Conservar `raw_code` = string original (no solo trimmed). |
| **D4** | Prefijo `validacion.md frontmatter YAML ilegible:` → `YamlFrontmatterInvalid`. Insertar junto a `validacion parse:` / `ValidacionManifest:`. El sufijo de error YAML forma parte del `raw_code`. `validacion_unreadable` sigue igual. El literal `execution.md frontmatter YAML ilegible` (sin el prefijo de `validacion.md` + `:`) queda fuera. |
| **D5** | Conservar `execution_telemetry_build.rs`, emisores (`executor`, DI, `apto_coherence`, `phase_capsules`) y `SCHEMA_VERSION`. El mapper es el único punto de tipificación. |
| **D6** | Precedencia: prefijos YAML existentes intactos; los dos literales exactos viven en el `match trimmed` junto a `CONTRABANDO_SUSTRATO` y pares. `custom_noise` y narrativas fuera de matcher (`**Veredicto: blocked.**`, etc.) siguen `Unclassified`. |
| **D7** | Vacunas `--lib` prefijo `aut333_` en `execution_telemetry_contracts.rs`. Cubrir los 3 casos + trim + rechazo de prefijo en literales exactos + tokens serde + regresiones `aut225_` / `aut227_` / `aut245_` / `aut253_` / `aut261_` / `custom_noise`. Nombres ≤ 128 B. |
| **D8** | Rebuild KA-TOR-01 de consumidores que enlazan `sddia-io` (`execute-process`, `sddia-qa`, `sddia-telemetry-rollup`; debug + release). KZ-PRM-05: `cargo build --workspace` y `--release` si el diff toca crate de binario residente. Cero rewrite de `.SddIA/telemetry/`. Cero `docs/todos/`. |

Mapa locked post-fix:

| `raw_code` (post-`trim` para el match) | `FrictionCodeDto` | Cable |
|----------------------------------------|-------------------|-------|
| `PROCESS_INTERRUPTED` | `ProcessInterrupted` | `PROCESS_INTERRUPTED` |
| `CAPABILITY_PROVIDER_MISMATCH` | `CapabilityProviderMismatch` | `CAPABILITY_PROVIDER_MISMATCH` |
| prefijo `validacion.md frontmatter YAML ilegible:` | `YamlFrontmatterInvalid` | `YAML_FRONTMATTER_INVALID` |
| `prefix PROCESS_INTERRUPTED` / `CAPABILITY_PROVIDER_MISMATCH x` | `Unclassified` | `UNCLASSIFIED` |
| `custom_noise` | `Unclassified` | `UNCLASSIFIED` |

## Solución

### Ola 0 — oráculo en rojo (antes de mutar producto)

Tekton materializa `{persist_ref}/oracle-red.log` con evidencia **real**:

1. `fs_read` del enum y de `map_friction_code` mostrando ausencia de las dos variantes y de los tres matchers.
2. `fs_read` del schema de disco mostrando el enum incompleto.
3. `fs_read` del Pareto `2026-12-22` con las tres familias en `UNCLASSIFIED`.
4. Vacuna `aut333_` en rojo (añadida antes del parche) **o** aserción equivalente en host autorizado.

Queda prohibido mutar enum, mapper o schema hasta capturar ese rojo.

### L1 — Enum + mapper (AC-1, AC-2, AC-3)

En `execution_telemetry_contracts.rs`:

1. Insertar `ProcessInterrupted` y `CapabilityProviderMismatch` antes de `Unclassified`.
2. En la cadena de prefijos YAML, añadir `trimmed.starts_with("validacion.md frontmatter YAML ilegible:")` → `YamlFrontmatterInvalid`.
3. En el `match trimmed`, añadir:

```text
"PROCESS_INTERRUPTED" => FrictionCodeDto::ProcessInterrupted,
"CAPABILITY_PROVIDER_MISMATCH" => FrictionCodeDto::CapabilityProviderMismatch,
```

`raw_code: raw.to_string()` se conserva.

### L2 — Schema (AC-4)

Actualizar `definitions.FrictionCodeDto.enum` para igualar el conjunto de tokens serde del DTO post-fix (D2). Orden sugerido: tokens actuales + AUT-261 faltantes + los dos nuevos, `UNCLASSIFIED` al final. Prohibido bump de SemVer del schema.

### L3 — Vacunas (AC-1…AC-5)

Vacunas `--lib` en `sddia-io`, prefijo `aut333_`:

| Vacuna | Oráculo |
|--------|---------|
| `aut333_maps_process_interrupted_exact` | `PROCESS_INTERRUPTED` y `  PROCESS_INTERRUPTED  ` → `ProcessInterrupted`; `raw_code` = input original. |
| `aut333_maps_capability_provider_mismatch_exact` | `CAPABILITY_PROVIDER_MISMATCH` (con trim) → `CapabilityProviderMismatch`; `raw_code` intacto. |
| `aut333_maps_validacion_yaml_ilegible_prefix` | literal del Pareto `validacion.md frontmatter YAML ilegible: frontmatter yaml: mapping values are not allowed in this context at line 56 column 127` → `YamlFrontmatterInvalid`; `raw_code` intacto. Prefijo + otro sufijo también tipifica. |
| `aut333_exact_literals_reject_affixes` | `prefix PROCESS_INTERRUPTED` y `CAPABILITY_PROVIDER_MISMATCH extra` → `Unclassified`. |
| `aut333_serde_tokens_and_regression` | serde de las dos variantes = tokens SCREAMING; `custom_noise` → `Unclassified`; al menos un literal `validacion parse:`, `ValidacionManifest:`, `validacion_unreadable`, `loop_detected` y `CONTRABANDO_SUSTRATO` siguen tipificados. |

Regresión: re-ejecutar filtros existentes `aut225_`, `aut227_`, `aut245_`, `aut253_`, `aut261_`.

Comandos (host autorizado; Cerbero MCP deniega `cargo`):

```text
sddia-qa run-cargo-test --json -- -p sddia-io --lib aut333_
sddia-qa run-cargo-test --json -- -p sddia-io --lib aut225_
sddia-qa run-cargo-test --json -- -p sddia-io --lib aut227_
sddia-qa run-cargo-test --json -- -p sddia-io --lib aut245_
sddia-qa run-cargo-test --json -- -p sddia-io --lib aut253_
sddia-qa run-cargo-test --json -- -p sddia-io --lib aut261_
```

Rebuild KA-TOR-01:

```text
cargo build --manifest-path SddIA/Cargo.toml --workspace
cargo build --release --manifest-path SddIA/Cargo.toml --workspace
sddia-qa verify-compiled-capsules --json
```

Cierre de métrica (no gate único): re-materializar rollup del día tras el mapper; las tres familias dejan de contar como `UNCLASSIFIED`. Prohibido editar a mano `.SddIA/telemetry/rollups/`.

## Criterios de aceptación

| ID | Criterio | Oráculo mecánico |
|----|----------|------------------|
| **AC-1** | `map_friction_code("PROCESS_INTERRUPTED")` → `ProcessInterrupted`; trim conserva mapeo; `raw_code` original. | Vacuna `aut333_maps_process_interrupted_exact`. Ola 0: hoy `Unclassified`. |
| **AC-2** | `map_friction_code("CAPABILITY_PROVIDER_MISMATCH")` → `CapabilityProviderMismatch`; trim; `raw_code` original. | Vacuna `aut333_maps_capability_provider_mismatch_exact`. Ola 0: hoy `Unclassified`. |
| **AC-3** | Prefijo `validacion.md frontmatter YAML ilegible:` → `YamlFrontmatterInvalid`; `raw_code` intacto. | Vacuna `aut333_maps_validacion_yaml_ilegible_prefix` con el literal del Pareto 2026-12-22. |
| **AC-4** | Enum DTO incluye las dos variantes aditivas; schema de disco lista los tokens serde del DTO post-fix (nuevos + AUT-261 ya existentes en Rust); `SCHEMA_VERSION` `1.1.0`. | `fs_read` de ambos ficheros; vacuna `aut333_serde_tokens_and_regression`; `verify-contracts-parity --json` verde en required/properties. |
| **AC-5** | Tres casos + regresiones `--lib` `sddia-io` verdes; literales exactos con afijo siguen `Unclassified`; cero `docs/todos/`; rebuild consumidores; KA-TOR-01. | `run-cargo-test` filtros D7; porcelain git-manager; `verify-compiled-capsules --json`. |

## Fuera de alcance

- Tipificar `CAPABILITY_NOT_INDEXED`, `CONTRACT_SCHEMA_MISMATCH`, `CAPABILITY_BINDING_MISSING`, narrativas `Veredicto: blocked` y el bullet `- Bloqueo:`.
- Mapear `execution.md frontmatter YAML ilegible` u otros artefactos distintos de `validacion.md`.
- Mutar `extract_raw_codes` para ingerir `friction_id` / `reasons`.
- Cambiar emisores DI, interrupción o `apto_coherence`.
- Mapear `status: interrupted` en `map_phase_status` (hoy cae a `Completed`; defecto distinto).
- Bump SemVer del schema / DTO.
- Reescribir telemetría histórica persistida.
- Semillas Kaizen bajo `docs/todos/`.
- Reescribir `{persist}/_agent_handoff.md`.
- Bypass `SDDIA_SKIP_HOOKS` / `SDDIA_LAB_ALLOW_DIRTY` / `SDDIA_LAB_SKIP_DIFF_SEAL*`.

## Touchpoints (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/sddia-io/src/execution_telemetry_contracts.rs` | D1, D3, D4, D6, D7 |
| `SddIA/contracts/sddia.process.execution-telemetry.schema.json` | D2 enum |
| `docs/fixes/aut-333/` | `oracle-red.log` en Ola 0; resto en fases posteriores |

**Conservar:** `execution_telemetry_build.rs`, emisores, tests `aut225_`/`aut227_`/`aut245_`/`aut253_`/`aut261_`, `SCHEMA_VERSION` `1.1.0`.

## Impacto en Documentación

- `impacts_doc: false`. El contrato vivo es el DTO + schema + esta spec.

## Remisiones

| Ítem | Destino |
|------|---------|
| Semilla | **AUT-333** |
| Prefijos YAML previos | **AUT-225**, **AUT-253** |
| Cubetas / literales exactos | **AUT-227**, **AUT-245**, **AUT-261** |
| Interrupción de proceso | **AUT-230**, **AUT-312** |
| Tormenta binaria | `KA-TOR-01` |
| Oráculo primero | `KZ-PRM-01` / `features-documentation-pattern` |

## Nota canal Linear

Cuerpo del issue **AUT-333** no materializado vía adaptador Linear/MCP. Diseño anclado en semilla inyectada + `objectives.md` (completar truncado) + evidencia de árbol y rollup.

## Veredicto Dedalo

`dedalo_verdict: ok` — blueprint mecanizable (talla S); handoff a Tekton vía `plan.md`.
