---
feature_name: aut-333
created: "2026-12-22"
process: bug-fix
branch_name: fix/aut-333
persist_ref: docs/fixes/aut-333
tracker_ref: AUT-333
execution_id: "eb2270f6-9b01-4a8a-8bdc-a3b45c888748"
agent: tekton
phase: Ejecución
---

# Implementation — AUT-333

## Cambios

### D1 — Variantes aditivas `FrictionCodeDto`
- `ProcessInterrupted` y `CapabilityProviderMismatch` insertadas inmediatamente antes de `Unclassified`.
- `#[serde(rename_all = "SCREAMING_SNAKE_CASE")]` produce `PROCESS_INTERRUPTED` y `CAPABILITY_PROVIDER_MISMATCH`.
- `SCHEMA_VERSION` permanece `1.1.0`.

### D3 / D4 / D6 — `map_friction_code`
- Prefijo `validacion.md frontmatter YAML ilegible:` → `YamlFrontmatterInvalid`, junto a `validacion parse:` / `ValidacionManifest:`.
- Match exacto post-`trim`: `PROCESS_INTERRUPTED` y `CAPABILITY_PROVIDER_MISMATCH`.
- Afijos (`prefix PROCESS_INTERRUPTED`, `CAPABILITY_PROVIDER_MISMATCH extra`) siguen `Unclassified`.
- `raw_code: raw.to_string()` se conserva.
- Prefijos YAML previos, `validacion_unreadable` y `custom_noise` intactos.

### D2 — Schema de disco
- `definitions.FrictionCodeDto.enum` lista los tokens serde del DTO post-fix.
- Restaurados `CONTRABANDO_SUSTRATO`, `ESPERA_SINCRONA_O_SONDEO`, `PEGAMENTO_COGNITIVO`.
- Añadidos `PROCESS_INTERRUPTED` y `CAPABILITY_PROVIDER_MISMATCH`; `UNCLASSIFIED` al final.
- `$id`, `x-sddia.version` `1.1.0` y el resto del fichero conservados.

### D7 — Vacunas `--lib`
- `aut333_maps_process_interrupted_exact`
- `aut333_maps_capability_provider_mismatch_exact`
- `aut333_maps_validacion_yaml_ilegible_prefix`
- `aut333_exact_literals_reject_affixes`
- `aut333_serde_tokens_and_regression`

## Touchpoints

| Archivo | Acción |
|---------|--------|
| `SddIA/sddia-io/src/execution_telemetry_contracts.rs` | D1, D3, D4, D6, D7 |
| `SddIA/contracts/sddia.process.execution-telemetry.schema.json` | D2 enum |
| `docs/fixes/aut-333/oracle-red.log` | Ola 0 |
| `docs/fixes/aut-333/oracle-green.log` | vacunas y regresiones `--lib` |
| `docs/fixes/aut-333/implementation.md` | bitácora |
| `docs/fixes/aut-333/execution.md` | oráculos y veredicto |

## Conservado

- `execution_telemetry_build.rs` y emisores (`executor`, DI, `apto_coherence`, `phase_capsules`)
- vacunas `aut225_` / `aut227_` / `aut245_` / `aut253_` / `aut261_`
- `SCHEMA_VERSION` `1.1.0`
- cero `docs/todos/`
- cero rewrite de `.SddIA/telemetry/`
- `{persist}/_agent_handoff.md` no editado
