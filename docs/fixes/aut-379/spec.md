---
feature_name: aut-379
created: "2027-01-01"
process: bug-fix
phase: design
agent: dedalo
branch_name: fix/aut-379
persist_ref: docs/fixes/aut-379
pbi_ref: AUT-379
tracker_ref: AUT-379
base: "b7a60e48"
head: "b7a60e48"
status: ready_for_execution
norm_ref: features-documentation-pattern
dedalo_verdict: ok
execution_id: "2a98a4f8-9cbf-493a-8b73-6522eefddb4e"
scope: "sddia-aduana: desglose determinista llm_usage por (phase, provider, model) sin last-wins; extractor result.usage antigravity; rollup by_provider_model desde desglose"
---
# Spec — AUT-379: desglose determinista de `llm_usage` y soporte `result.usage` de antigravity

Entrada: `docs/fixes/aut-379/objectives.md` + `objectives.json` + `async_inputs.json`. Tracker Linear `AUT-379` (opaco en instancia; sin rutas de host en este expediente). Fichero local `AUT-379` ausente. `docs/audits/AUT-379.md` en cola de auditoría según baseline F2.

Los nombres `CC-*` de `objectives.md` / `objectives.json` están truncados por génesis (`NAME_MAX_CHARS`). Dedalo **no** reescribe esos artefactos. El diseño cierra cada CC con el prefijo visible + evidencia de código vivo + semilla `bug_summary`. Dedalo no produce código. Se emite `plan.md` porque el fix tiene Ola 0, varios touchpoints (aduana, `sddia-io`, schema, rollup) y oráculos `--lib`. Persistencia de este expediente: **V2** (`objectives.json` presente). `spec.md` permanece solo `.md`. `plan.md` es slot pareado: el intercept MCP debe emitir el par.

Raíces: `ADU = SddIA/engine/sddia-aduana/src/engine`; `IO = SddIA/sddia-io/src`; `ROLL = SddIA/engine/sddia-telemetry-rollup/src`; `EP = SddIA/engine/execute-process/src/engine`; `AGY = SddIA/skills/antigravity-cli-executor/src`.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión + CC-1..CC-6 (`open`; nombres truncados) |
| `objectives.json` | OK — mismos CC `open`; `derived.open_ids` = CC-1..CC-6 |
| Semilla `async_inputs.bug_summary` | OK — desglose determinista por `(phase, provider, model)` sin sobrescritura + soporte `result.usage` de antigravity |
| Canal `AUT-379.jsonl` | OK — último `bug-fix` @ `2027-01-01T20:20:40Z`; sin cuerpo SSOT |
| Fichero PBI `AUT-379` | **Ausente** |
| Código vivo | OK — anclas abajo |
| Baseline git (MCP `git_status` + refs) | Rama `fix/aut-379`; HEAD = `main` = `origin/main` (ref suelta) = `b7a60e484d5b2a8bf9ac63f30a8346f356bbf20c`. Ancla PBI `baseline_sha` `624c57b7` es DoR histórico; el diseño se ancla al HEAD vivo |
| Porcelain MCP | `?? docs/fixes/aut-379/` |
| Oráculos de diseño (esta sesión) | Ver tabla de baseline |
| `plan.md` | **Emitido** (blueprint Tekton) |

### Baseline de diseño (live, sin inventar)

| Oráculo | Resultado |
|---------|-----------|
| `SddIA/target/release/sddia-qa verify-process-integrity` | `verify-process-integrity: OK` |
| `sddia-qa run-cargo-test --json -- -p sddia-aduana --lib` | **114 passed / 0 failed** |
| `sddia-qa run-cargo-test --json -- -p sddia-telemetry-rollup --lib` | **88 passed / 0 failed** |
| `sddia-qa run-cargo-test --json -- -p sddia-io --lib llm_usage` | **6 passed** |
| `sddia-qa run-cargo-test --json -- -p execute-process --lib aut346` | **4/4** |
| `sddia-qa run-cargo-test --json -- -p execute-process --lib aut354_ac3_p7_line_budget` | ok |
| `sddia-qa verify-compiled-capsules --json` | `binary_count==crate_count==43`, `stale_count: 0`, `missing_count: 0`, `success: true` |
| `sddia-qa verify-contracts-parity --json` | `ok: true`, `checked_schemas: 19` |

`sddia-qa` no está en PATH de `run_check`; se invocó el ELF `SddIA/target/release/sddia-qa`. `cargo` directo y `rg` no están en la whitelist.

## Problema

El peaje de Aduana agrega `llm_usage` de todas las fases en un único DTO plano. Los tokens se suman; `provider` y `model` distintos se pisan con **last-wins**. El rollup `by_provider_model` atribuye **todos** los tokens del run al par plano superviviente. En ejecuciones homogéneas (p. ej. ledger AUT-382: design+argos, ambos `cursor` / `Grok 4.7 256K High`) el last-wins coincide por casualidad. En ejecuciones heterogéneas el desglose queda falso.

Además, `skill:antigravity-cli-executor` emite envelope v2 con `result.usage` (y `result.telemetry_receipt.provider = antigravity-cli-executor`). El extractor del peaje solo lee `/data/usage` y `/result/data/usage`. Un `runtime_response` con forma skill (`result.usage`) no aporta literales: el ledger cae a `unavailable` o pierde métricas.

Evidencia de forma de fase homogénea (ledger histórico en instancia): `runtime_response.data.usage` con `provider`/`model` en fases design+argos del mismo par; el ledger sella un único par plano. `refine-item` persiste `llm_usage.source = unavailable` sin `runtime_response` en `phase_reports`: AUT-377, fuera de alcance.

## Causa raíz (HEAD `b7a60e48`)

| Pieza | Hecho verificado |
|-------|------------------|
| Last-wins | `ADU/execution_telemetry_peaje.rs` `merge_usage_object`: si `model`/`provider` previos ≠ nuevo literal → inserta el último. Comentario: «varios distintos → último con usage». Test `provider_usage_sums_multi_phase_literals` **afirma** `model == m2` tras fases `m1` luego `m2`. |
| Extractor incompleto | `provider_usage_from_state`: `rr.pointer("/data/usage").or_else("/result/data/usage")`. **No** lee `/result/usage`. |
| DTO plano | `IO/execution_telemetry_contracts.rs` `LlmUsageDto`: `source` + tokens + `cost_usd` + `model` + `provider`. Sin campo de desglose. `deny_unknown_fields`. `SCHEMA_VERSION = 1.1.0`. |
| Schema | `SddIA/contracts/sddia.process.execution-telemetry.schema.json` `LlmUsageDto.additionalProperties: false`; sin propiedad de desglose. |
| Builder | `build_llm_usage_from_provider` copia `usage.model`/`usage.provider` del objeto **ya mergeado**. No ve fases. |
| Rollup | `ROLL/engine/llm_coverage.rs` L100+: cubo `(provider, model)` solo si el par plano del run está completo; tokens del cubo = tokens **totales** del run. |
| Reexport | `EP/execution_telemetry_peaje.rs` = `pub use sddia_aduana::…::*` + 4 tests AUT-346. |
| Antigravity | `AGY/main.rs` `map_agy_result`: `result.usage = parsed.usage` (puede no traer `provider`/`model`); éxito añade `result.telemetry_receipt = { provider: "antigravity-cli-executor", llm_model, provider_latency_ms }`. Mock: `usage: {}`. |
| AUT-346 | Prohibe copiar `data.resolved_model` / `phase.llm_provider`. Esa guarda se conserva. |

Consecuencia: CC-1 exige persistir el desglose; CC-2 exige omitir el par plano ante heterogeneidad; CC-3 exige que el rollup lea el desglose; CC-4 exige normalizar `result.usage`. Hoy ninguna de esas cuatro piezas existe.

## Directrices (D1–D12)

| ID | Decisión |
|----|----------|
| **D1** | Campo aditivo en `LlmUsageDto`: `by_phase: Vec<LlmPhaseUsageDto>` con `#[serde(default, skip_serializing_if = "Vec::is_empty")]`. `deny_unknown_fields` se mantiene. `SCHEMA_VERSION` / `x-sddia.version` **permanecen `1.1.0`**. Ledgers históricos sin la clave siguen deserializando. |
| **D2** | `LlmPhaseUsageDto`: `phase: String`, `provider: Option<String>`, `model: Option<String>`, métricas opcionales (`input_tokens`, `output_tokens`, `total_tokens`, `cached_tokens`, `cost_usd`). `phase` = `phase_name` o `phase_id`; si falta → `"unknown"`. Orden determinista por `(phase, provider, model)`. Misma clave fusiona sumando literales. |
| **D3** | Totales planos (`input_tokens`, …) siguen siendo la suma de literales de todas las fases (Filtro A: campo nunca visto → `None`, nunca `0` sintético). |
| **D4** | Par plano `provider`/`model`: un único par completo distinto (ambos strings no vacíos) entre slices → ese par. Cero pares completos → se conserva AUT-346 (omitir lo ausente; no inventar). Dos o más pares completos distintos → ambos `None`. Fases con tokens y sin par **no** cuentan como par distinto. **Prohibido** last-wins. |
| **D5** | Extractor por fase, primer objeto gana: `/data/usage`, luego `/result/data/usage`, luego `/result/usage`. Nodo no-objeto → skip fail-soft. `usage: {}` sin literales no crea slice ni `provider_reported`. |
| **D6** | Sello Filtro A en el slice: `provider`/`model` literales del objeto `usage`; si faltan, copiar del `telemetry_receipt` hermano del mismo nodo (`data` o `result`): `provider`, y `llm_model` o `model`. **Prohibido** copiar `resolved_model`, `phase.llm_provider`, `data.backend`. Receipt sin usage con métricas **no** crea usage. |
| **D7** | Rollup: si `by_phase` no está vacío, `by_provider_model` se agrega **solo** desde slices con par completo (métricas del slice, sin sumar encima totales planos). Si `by_phase` está vacío → fallback al par plano. Totales globales del rollup salen de los campos planos del run (sin doble conteo). |
| **D8** | El peaje construye totales vía `build_llm_usage_from_provider` y **asigna** `by_phase`. `unavailable_llm` deja `by_phase` vacío (omitido al serializar). |
| **D9** | Persistencia del ledger no cambia de ruta: serializa el DTO. Cards/rollups heredan vía `aggregate_llm`. |
| **D10** | P7 de este PBI: CC-1 **autoriza** mutar `sddia-io` y el schema (campo aditivo). Barrera residual: `0` cambios en `SddIA/sddia-core/`; `0` handlers ni deps nuevas en `execute-process`; `aut354_ac3_p7_line_budget` ≤ `109000`. Preferente: `0` LOC productivas en `execute-process/src` (peaje reexportado). Actualizar literales `LlmUsageDto { … }` en tests/`src` que dejen de compilar. |
| **D11** | CC-5: tests `--lib` deterministas, sin red ni reloj. El `< 1 ms` aplica a los tests puros de merge/extract/aggregate (mismo espíritu que `invoke_capability_*_under_1ms`), no al compile de cargo. Nombres `aut379_*` ≤ 128 bytes. |
| **D12** | Fuera de alcance: cablear `usage` en `refine-item` (AUT-377). Dedalo / Tekton / Argos **no** cierran a mano `objectives.*`. Git de producto solo `skill:git-manager`. KM: `0` writes `docs/todos/**`. No mutar genoma `bug-fix.md`. No mutar `antigravity-cli-executor` salvo que un oráculo CC-4 demuestre que el envelope vivo no expone `result.usage` (hoy sí lo expone). |

## Solución (Tekton)

### L0 — Ola 0 (oráculo rojo)

Antes de mutar producto:

1. Añadir tests `--lib` `aut379_*` que fallen contra HEAD (last-wins; extractor ciego a `/result/usage`; DTO sin desglose; rollup que atribuye todos los tokens al par plano).
2. Capturar rojo en `docs/fixes/aut-379/oracle-red.log`.
3. Reejecutar baseline de diseño (tabla arriba) y anexar.

Prohibido inventar un rojo si el test ya pasa; prohibido parchear producto antes de Ola 0. El test vivo `provider_usage_sums_multi_phase_literals` hoy es **verde con last-wins**: en Ola 0 se añade el `aut379_*` que exige omitir el par; el test viejo se reescribe en L3, no se usa como rojo histórico.

### L1 — Contrato DTO + schema (`sddia-io` + contracts)

1. Añadir `LlmPhaseUsageDto` y `by_phase` en `LlmUsageDto` (`SCHEMA_VERSION = "1.1.0"`).
2. Actualizar `unavailable_llm`, `build_llm_usage_from_provider` y todos los literales del struct.
3. Emitir/alinear `sddia.process.execution-telemetry.schema.json` (propiedad aditiva; **sin** bump de versión).
4. `verify-contracts-parity --json` → `ok: true`.

### L2 — Peaje Aduana (extractor + merge + desglose)

En `provider_usage_from_state` / `build_peaje_execution_telemetry`:

1. Por cada `phase_reports[]`, resolver usage con D5; sellar par con D6; construir slice con `phase_name`.
2. Acumular totales (D3) y lista de slices; fusionar claves iguales (D2); ordenar.
3. Derivar par plano con D4 (eliminar last-wins de `merge_usage_object`).
4. Builder → DTO; asignar `by_phase` si hubo ≥1 slice con literales; si no, `Vec::new()` (omitido al serializar).
5. Conservar fallback `thermodynamic_cost` cuando no hay usage de fases.

### L3 — Rollup + tests `--lib` (CC-3 / CC-5)

`aggregate_llm` implementa D7. Tests mínimos:

| Test | Esperado |
|------|----------|
| `aut379_heterogeneous_phases_persist_breakdown` | dos fases, pares distintos → `by_phase` con 2 entradas ordenadas; tokens por fase exactos |
| `aut379_heterogeneous_omits_flat_pair` | mismos fixtures → `llm_usage.provider` y `.model` = `None`; totales = suma |
| `aut379_homogeneous_keeps_flat_pair` | dos fases mismo par → par plano exacto; desglose presente |
| `aut379_extracts_result_usage_antigravity` | `runtime_response.result.usage` con métricas + `result.telemetry_receipt.provider` → `provider_reported`, provider sellado, tokens exactos |
| `aut379_extracts_data_usage_and_result_data_usage` | regresión de los dos punteros ya soportados |
| `aut379_does_not_copy_resolved_model` | regresión AUT-346 S3 |
| `aut379_rollup_buckets_from_breakdown` | un run heterogéneo → dos cubos con tokens **del slice**, no el total del run en cada cubo |
| `aut379_rollup_fallback_flat_pair` | ledger histórico sin desglose + par plano → un cubo como hoy |
| `aut379_empty_agy_usage_object_ignored` | `result.usage = {}` sin receipt útil → no inventa `provider_reported` |

Reescribir `provider_usage_sums_multi_phase_literals` para que deje de exigir last-wins. Conservar AUT-346 S1–S4 y `aut346_mixed_provider_model_buckets` (fallback).

Filtros: `-p sddia-aduana --lib aut379`, `-p sddia-telemetry-rollup --lib aut379`, `-p sddia-io --lib`, `-p execute-process --lib aut346` (regresión reexport).

### L4 — Higiene

| Gate | Criterio |
|------|----------|
| Tests | `--lib` verde en `sddia-aduana`, `sddia-io`, `sddia-telemetry-rollup`; filtros `aut379`; regresión `aut346` |
| Schema | `verify-contracts-parity --json` → `ok: true` |
| P7 | `0` `sddia-core/`; `0` handlers/deps `execute-process`; `aut354_ac3_p7_line_budget` |
| KA-TOR-01 | Recompilar dependientes (`sddia-io`, `sddia-aduana`, `execute-process`, `sddia-telemetry-rollup`, `sddia-qa`) release+debug; `verify-compiled-capsules --json` → `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` |
| Genoma | `0` mutación `bug-fix.md` / agents / norms |
| KM | `0` writes `docs/todos/**` |
| Persist | `implementation.md` + `execution.md` (+ json V2) + `oracle-green.log` de **este** `execution_id` |

## Criterios de aceptación

| ID | Criterio | Oráculo mecánico |
|----|----------|------------------|
| **CC-1** | Ejecuciones multifase con proveedores/modelos distintos persisten el desglose determinista por `(phase, provider, model)` en el campo aditivo opcional de `LlmUsageDto` | `sddia-qa run-cargo-test --json -- -p sddia-aduana --lib aut379_heterogeneous_phases_persist_breakdown` |
| **CC-2** | `llm_usage.provider` y `llm_usage.model` conservan el par exacto en ejecuciones homogéneas y se omiten (`None`) cuando concurren múltiples pares | `--lib aut379_homogeneous_keeps_flat_pair` + `aut379_heterogeneous_omits_flat_pair` |
| **CC-3** | `ROLL/engine/llm_coverage.rs` agrega `by_provider_model` desde el nuevo desglose, con fallback retrocompatible al par plano | `-p sddia-telemetry-rollup --lib aut379_rollup_buckets_from_breakdown` + `aut379_rollup_fallback_flat_pair` |
| **CC-4** | El extractor normaliza `data.usage`, `result.data.usage` y `result.usage` (formato `antigravity-cli-executor`) con `provider` y métricas exactas | `-p sddia-aduana --lib aut379_extracts_result_usage_antigravity` + `aut379_extracts_data_usage_and_result_data_usage` |
| **CC-5** | Tests `--lib` deterministas en verde cubriendo agregación multifase heterogénea, omisión del par plano, conservación homogénea, extractor antigravity y fallback rollup | suites `--lib` + filtros `aut379` de L3 |
| **CC-6** | Fuera de alcance: `usage` en `refine-item` (AUT-377). Diff de producto no toca handlers `refine-item`. Ancla DoR `624c57b7` documentada; HEAD de trabajo `b7a60e48`. Talla M; este ciclo se detiene en design (`stop_after: ["design"]`) | diff Tekton sin `refine-item`; Argos verifica |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `IO/execution_telemetry_contracts.rs` | `LlmPhaseUsageDto` + `by_phase`; literales; tests serde retrocompat |
| `IO/execution_telemetry_build.rs` | Solo si un literal `LlmUsageDto` deja de compilar |
| `SddIA/contracts/sddia.process.execution-telemetry.schema.json` | Propiedad `by_phase` aditiva; versión `1.1.0` |
| `ADU/execution_telemetry_peaje.rs` | Extractor D5/D6; desglose; D4; tests `aut379_*`; eliminar last-wins |
| `ROLL/engine/llm_coverage.rs` | D7 + tests `aut379_*` |
| `ROLL/src/lib.rs` tests / literales `LlmUsageDto` | `by_phase: Vec::new()` |
| `EP/agent_runtime.rs` `extract_observed_usage_provider` | Fallback `/result/usage/provider` (paridad antigravity) |
| `EP/tests/telemetry_reactive.rs` | Literales `LlmUsageDto` + regresión reactiva |
| `EP/execution_telemetry_peaje.rs` | **0** productivo; reexport AUT-346 |
| `AGY/main.rs` | **0** (D12) |
| Handlers `refine-item` | **0** (CC-6 / AUT-377) |
| `SddIA/sddia-core/`, `execute-process/Cargo.toml`, `bug-fix.md` | **0** |
| `docs/fixes/aut-379/` | artefactos de ciclo; Dedalo escribe `spec.md` + `plan.md` |

## Fuera de alcance

- Captura/persistencia de `usage` en `refine-item` (AUT-377).
- Reescribir wrappers Cursor / `kalma2-agent-runtime-cursor.py`.
- Inventar tokens, `cost_usd` o pares desde `resolved_model`.
- Reescribir ledgers/cards históricos.
- Relajar `deny_unknown_fields` / `additionalProperties: false`.
- Semillas Kaizen bajo `docs/todos/`.
- Push / force-push / edición de `_agent_handoff.md`.
- Mutar `sddia-core` o genoma.
- Cierre manual de criterios en `objectives.md` / `objectives.json`.

## Riesgos / no-regresión

- Añadir campo a `LlmUsageDto` rompe literales exhaustivos: Tekton debe actualizarlos todos; no usar `..Default::default()` salvo que se derive `Default` de forma explícita.
- Schema `1.1.0` con `additionalProperties: false` exige emitir la propiedad `by_phase` en el JSON Schema junto al DTO (sin bump de versión del contrato).
- Rollup que sume tokens de run **y** de slices duplicaría cubos: D7 usa slices **o** fallback, nunca ambos.
- `result.usage = {}` del mock agy no debe sellar `provider_reported`.
- AUT-346 S3 sigue vigente: `resolved_model` local no entra al DTO.
- Porcelain `?? docs/fixes/aut-379/` es persist in-scope.
- PBI local ausente: no inventar cuerpo Linear.
- `stop_after: ["design"]`: Tekton no arranca en este ciclo; el spec queda `ready_for_execution`.

## Dependencias

| Ítem | Relación |
|------|----------|
| AUT-163 / AUT-169 | peaje, Filtro A, schema 1.1.0, suma multi-fase |
| AUT-346 | sello `provider`/`model`; rollup `by_provider_model`; prohibición de id local |
| AUT-377 | `usage` en `refine-item` — fuera de alcance |
| AUT-164 / AUT-165 | crate rollup y cards |

## Remisiones

| Ítem | Destino |
|------|---------|
| Last-wins | `ADU/execution_telemetry_peaje.rs` `merge_usage_object` + test `provider_usage_sums_multi_phase_literals` |
| Extractor | mismo fichero, `provider_usage_from_state` |
| DTO | `IO/execution_telemetry_contracts.rs` `LlmUsageDto` |
| Schema | `SddIA/contracts/sddia.process.execution-telemetry.schema.json` |
| Rollup L100 | `ROLL/engine/llm_coverage.rs` `aggregate_llm` |
| Envelope agy | `AGY/main.rs` `map_agy_result` / `telemetry_receipt` |
| Reexport | `EP/execution_telemetry_peaje.rs` |
| Ledger homogéneo | evidencia histórica multi-fase mismo par (instancia; no citar rutas de host en diff) |

## Nota blueprint

Se emite `plan.md`: Ola 0 + L1–L4, oráculos y superficies. Tekton lo consume como contrato de ejecución cuando el ciclo reanude tras `stop_after: design`.

## Ley aplicada

- `features-documentation-pattern`; proceso `bug-fix`; Dedalo no produce código de producto.
- Git de producto exclusivamente vía `skill:git-manager`. Evidencia de esta fase: MCP `git_status` + refs `.git` materializadas (cápsula `git-manager` no está en whitelist `run_check`; no se invocó git raw).
- KM / `docs/todos/`: esta fase no escribe semillas.
- Aduana MCP `sddia-workspace-server` para artefactos bajo `persist_ref` (`PersistKind::Fix` → `docs/fixes/aut-379`).
