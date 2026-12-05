---
feature_name: aut-169-telemetry-llm-usage-capture
created: "2026-12-05"
process: feature
purpose: Blueprint mecanizable — captura real llm_usage desde CLI headless hacia ledger executions y agregados cards/rollups (Filtro A)
base: main
scope: wrapper kalma2-agent-runtime-cursor stream-json usage; peaje suma multi-fase; LlmUsage v1.1.0 cached_tokens/model/provider; rollup tokens_cached_total
branch_name: feat/aut-169-telemetry-llm-usage-capture
persist_ref: docs/features/aut-169-telemetry-llm-usage-capture
tracker_ref: AUT-169
document_id: PBI-CORE-TELEMETRY-LLM-USAGE-CAPTURE
depends_on:
  - AUT-165
related:
  - AUT-163
  - AUT-164
  - AUT-165
  - AUT-166
execution_id: "d7e91ee2-ef0b-4d65-a8c8-1c11b120c2dc"
refinement_execution_id: "75587133-9bd5-4e59-abb9-e7162412cb97"
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Especificación técnica — aut-169-telemetry-llm-usage-capture (`AUT-169`)

Laudos bloqueados: `L-CAPTURE`..`L-SCOPE` (`clarify.md`). Esta spec fija nombres, firmas, layouts y oráculos; **no** reabre el laudo.

## 0. Inventario de evidencia (pre-blueprint)

| Hecho | Evidencia |
|-------|-----------|
| Cards coverage 0.0 | `.SddIA/telemetry/cards/AUT-165.json` → `provider_reported_count: 0`, `unavailable_count: 48`, totales `null` |
| Peaje lee `/data/usage` last-wins | `execution_telemetry_peaje.rs` → `provider_usage_from_state` sobrescribe `usage` por fase; no suma |
| Builder Filtro A (sin ceros) | `sddia-io` `build_llm_usage_from_provider` — `Option` + `unavailable` si vacío |
| Schema/DTO v1.0.0 sin cached/model/provider | `sddia.process.execution-telemetry.schema.json` + `LlmUsageDto` (`source`, input/output/total, `cost_usd`) |
| Rollup ya separa unavailable | `sddia-telemetry-rollup` `llm_coverage.rs` + test `does_not_estimate_unavailable` |
| Wrapper sin usage / sin stream-json | `kalma2-agent-runtime-cursor.py`: `emit({success,data,error})`; `data_ok` sin clave `usage`; `resolve_cli` → `cursor-agent --print` (+ `--trust`); sin `--output-format` |
| CLI Cursor expone usage en cierre | Docs Cursor `--output-format stream-json\|json`; evento terminal `type=result` puede incluir `usage` (`inputTokens`/`outputTokens`/`cacheReadTokens`/`cacheWriteTokens` camelCase) cuando el proveedor lo reporta |
| Crate rollup canónico | `SddIA/engine/sddia-telemetry-rollup/`; CLI `sddia-qa telemetry-rollup` bajo `SddIA/tools/sddia-qa` (evidencia locked `SddIA/tools/sddia-telemetry-rollup` = superficie de consumo, no crate duplicado) |
| `runtime_response` ya cableado | `agent_runtime.rs` proyecta `runtime_response.data` desde el sobre del wrapper |

## 1. Captura en wrapper (`AC-1` / `AC-2` / `L-CAPTURE`)

### 1.1 Habilitar salida estructurada

En `resolve_cli` / `_ensure_noninteractive_agent_flags` (o helper hermano `_ensure_structured_output_flags`), para binarios `cursor-agent`\|`agent`:

| Flag | Valor | Notas |
|------|-------|-------|
| `--output-format` | `stream-json` | Preferente: NDJSON con evento terminal `result` + `usage` cuando exista |
| Fallback | `json` | Solo si el host CLI rechaza `stream-json` (detectar vía stderr/`--help` en lab; default producción = `stream-json`) |

**Prohibido** cambiar el contrato externo `emit` (`success`/`data`/`error`). **Prohibido** estimar tokens por caracteres.

Compat: flags MCP (`--approve-mcps`, `-f`) y `--trust` se conservan. Si el argv ya trae `--output-format`, no duplicar.

### 1.2 Parser puro — literales del proveedor

Nuevas funciones en el wrapper (testeables sin subprocess real):

```python
def parse_cli_structured_stdout(stdout: str) -> dict[str, Any]:
    """Parsea NDJSON stream-json o JSON único; devuelve {text, usage?, model?, provider?}."""

def normalize_provider_usage(raw: dict[str, Any] | None) -> dict[str, Any] | None:
    """camelCase/snake_case → canónico; omite claves ausentes; nunca 0 sintético."""
```

#### Algoritmo `parse_cli_structured_stdout`

1. Split por líneas no vacías.
2. Para cada línea: `json.loads`; si falla → ignorar (texto plano residual).
3. Acumular texto asistente desde eventos `assistant` / campo `result` del terminal.
4. Tomar **último** objeto con `type == "result"` (o único JSON raíz si formato `json`).
5. Extraer `usage` de `record.usage` o `record.message.usage` **solo si es objeto**.
6. Extraer `model` / `provider` literales si presentes en el record (string no vacío); si no → omitir.
7. Fallo total de parseo estructurado → tratar stdout como texto (comportamiento actual de veredicto); **sin** `usage`.

#### Mapa canónico `normalize_provider_usage`

| Entrada (cualquiera presente) | Salida canónica |
|-------------------------------|-----------------|
| `input_tokens` \| `inputTokens` \| `prompt_tokens` \| `tokens_in` | `input_tokens` (u64) |
| `output_tokens` \| `outputTokens` \| `completion_tokens` \| `tokens_out` | `output_tokens` (u64) |
| `total_tokens` \| `totalTokens` | `total_tokens` (u64) |
| `cached_tokens` \| `cacheReadTokens` \| `cache_read_tokens` \| `cache_read_input_tokens` | `cached_tokens` (u64) |
| `cost_usd` \| `cost` | `cost_usd` (f64) |
| `model` | `model` (str) — solo si se pasa aparte al builder peaje |
| `provider` | `provider` (str) |

Reglas:

- Solo copiar si el valor es número (int/float entero≥0 para tokens; float para coste) o string no vacío para atributos.
- `cacheWriteTokens` / `cache_write_tokens`: **no** sumar a `cached_tokens` (diagnóstico opcional omitido en v1.1.0; documentar en `implementation.md` si se observa).
- Si tras normalizar el objeto queda vacío → devolver `None` (omitir `usage`).
- **Nunca** rellenar con `0` por ausencia.

### 1.3 Emisión `data.usage`

En `run_agent_phase` tras `run_cli` / `run_sdk` exitoso:

1. `parsed = parse_cli_structured_stdout(out)` (CLI) o extracción SDK si el SDK expone usage literal (misma normalización; si no hay → omitir).
2. `usage = normalize_provider_usage(parsed.get("usage"))`.
3. Si `usage is not None`: `data_ok["usage"] = usage` (objeto canónico snake_case).
4. Si hay `model`/`provider` literales en el parseo y no están ya en `usage`, pueden ir como claves opcionales del mismo objeto **o** quedar solo en campos peaje vía extensión del builder (preferir incluir en `usage` solo tokens/coste; `model`/`provider` como hermanas opcionales en `data` **o** dentro de `usage` — **laudo L-FIELDS**: viven en `LlmUsageDto`; el peaje las lee del mismo objeto `usage` si están presentes).
5. Mock backend (`SDDIA_AGENT_RUNTIME_MOCK`): **no** inventar usage.

Veredicto (`parse_agent_verdict`) sigue operando sobre el texto asistente (campo `result` agregado o stdout texto).

## 2. Contrato `LlmUsage` v1.1.0 (`AC-SCHEMA` / `L-FIELDS`)

### 2.1 Bump SemVer

| Pieza | Antes | Después |
|-------|-------|---------|
| Schema `x-sddia.version` / `SCHEMA_VERSION` | `1.0.0` | `1.1.0` |
| Fichero | `SddIA/contracts/sddia.process.execution-telemetry.schema.json` | same + props nuevas |
| DTO | `SddIA/sddia-io/src/execution_telemetry_contracts.rs` | same |

Gate: `sddia-qa verify-contracts-parity --json` → `ok: true`. Mantener `additionalProperties: false` / `deny_unknown_fields`.

### 2.2 Campos aditivos `LlmUsageDto`

```rust
pub struct LlmUsageDto {
    pub source: LlmUsageSourceDto,
    pub input_tokens: Option<u64>,
    pub output_tokens: Option<u64>,
    pub total_tokens: Option<u64>,
    pub cached_tokens: Option<u64>,   // NEW
    pub cost_usd: Option<f64>,
    pub model: Option<String>,        // NEW
    pub provider: Option<String>,     // NEW
}
```

### 2.3 `build_llm_usage_from_provider` — extensión

- Alias tokens cache: `cached_tokens`, `cacheReadTokens`, `cache_read_tokens`, `cache_read_input_tokens`.
- Strings: `model`, `provider` (trim; vacío → `None`).
- Criterio `provider_reported` (**L-FILTER-A**): al menos un literal numérico (`input_tokens`\|`output_tokens`\|`total_tokens`\|`cached_tokens`\|`cost_usd`) **o** atributo (`model`\|`provider`) presente.
- Ausencia total → `source: unavailable` + todos `None` (nunca `0`).
- `total_tokens`: solo literal proveedor **o** suma `input+output` cuando **ambos** `Some` (regla AUT-163 intacta).
- `thermodynamic_cost` legacy: mismos alias numéricos; **no** inventar `model`/`provider` desde recibo.

## 3. Propagación peaje / ledger (`AC-1` / `AC-2` / `L-PROPAGATE` / MAN-30)

### 3.1 Camino existente (conservar)

1. Wrapper emite `data.usage`.
2. `agent_runtime` guarda `runtime_response` en `phase_reports`.
3. Al cierre: `provider_usage_from_state` → `build_llm_usage_from_provider` → ledger `.SddIA/telemetry/executions/<YYYY-MM-DD>/<exec_id>.json`.

### 3.2 Cambio obligatorio — suma multi-fase (no last-wins)

Reemplazar la sobrescritura ciega en `provider_usage_from_state`:

```rust
/// Acumula literales de /data/usage|/result/data/usage de todas las fases.
/// Numéricos: suma saturada de Option presentes.
/// model/provider: único valor distinto → ese; varios distintos → último con usage.
pub(crate) fn provider_usage_from_state(state: &Value) -> (Option<Value>, Option<Value>)
```

Algoritmo cerrado:

1. Iterar `phase_reports[]` en orden.
2. Por cada `runtime_response`, leer puntero `/data/usage` o `/result/data/usage`.
3. Si el nodo no es objeto → skip (fail-soft).
4. Acumular:
   - tokens/coste: `acc[k] = acc[k].unwrap_or(0) + v` **solo** cuando `v` es número presente (la suma de literales no inventa fases ausentes; el DTO final sigue usando `Option` — si **ninguna** fase aportó un campo, ese campo queda ausente en el objeto mergeado).
5. Tras merge: si el objeto acumulado está vacío → `usage = None`.
6. `thermodynamic_cost` (recibos): conservar last-wins actual **solo** como fallback de coste/tokens si usage fases vacío (compat AUT-163); no inventar.

**Prohibido** en `execute-process/src/`: lógica nueva de agregación cards/rollups (MAN-30). Solo propagación/suma de literales al DTO peaje.

### 3.3 Ledger observable

| Caso | `llm_usage` en `<exec_id>.json` |
|------|----------------------------------|
| ≥1 literal/atributo | `source: "provider_reported"` + campos exactos |
| Ninguno | `source: "unavailable"` sin tokens/`cost_usd`/`model`/`provider` (null/omitidos) |

## 4. Agregación rollup (`AC-3` / `L-ROLLUP` / `L-PATH`)

Crate: `SddIA/engine/sddia-telemetry-rollup/`. CLI: `sddia-qa telemetry-rollup --tracker-ref <ITEM> --json`.

### 4.1 Verificar (ya existe)

- `aggregate_llm` solo suma `ProviderReported` con literales `Some`.
- `Unavailable` incrementa `unavailable_count` sin contaminar totales con `0`.
- Expone `provider_reported_count`, `unavailable_count`, `coverage`.

### 4.2 Extensión `cached_tokens`

| Pieza | Cambio |
|-------|--------|
| `LlmUsageRollupDto` | `tokens_cached_total: Option<u64>` |
| `aggregate_llm` | Si `provider_reported` y `cached_tokens: Some(v)` → sumar; si ningún literal cache → `None` |
| Cards / window reports | Heredan el campo vía serialización existente |

`model`/`provider`: **no** se agregan numéricamente.

## 5. Tests deterministas (`AC-4` / `L-TEST`)

| Suite | Casos |
|-------|-------|
| Wrapper (pytest o unittest del `.py`) | (1) fixture stdout stream-json **con** `usage` camelCase → `data.usage` snake_case literales; (2) stdout texto / JSON sin usage → sin clave `usage` / no ceros; (3) línea basura + result final válido → usage del result |
| `sddia-io` | Builder: cached/model/provider; unavailable vacío; null≠0; alias cache |
| `execute-process` peaje | Multi-fase: dos `runtime_response` con usage → suma tokens; una fase sin usage no aporta 0; sin usage → unavailable |
| `sddia-telemetry-rollup` | Mixto reported+unavailable; `tokens_cached_total` solo literales; regresión `does_not_estimate_unavailable` |

## 6. Oráculos mecánicos

| ID | Criterio | Oráculo |
|----|----------|---------|
| AC-1 | CLI con métricas → ledger `provider_reported` exacto | Unit peaje + (lab opcional) fixture wrapper→peaje |
| AC-2 | Sin métricas → `unavailable` / nulls | Unit builder + peaje + wrapper |
| AC-3 | Rollup totales + conteos available vs unavailable | `cargo test -p sddia-telemetry-rollup`; CLI `--json` sobre ledger fixture |
| AC-4 | Suite con/sin tokens + agregación mixta | tests §5 verdes |
| AC-SCHEMA | v1.1.0 + parity | `sddia-qa verify-contracts-parity --json` → `ok: true` |
| AC-ALIGN | Filtro A; MAN-30; fail-soft | Diff sin agregación cards en execute-process; cero heurística caracteres |

Captura en rojo previa a materialización productiva: `docs/features/aut-169-telemetry-llm-usage-capture/oracle-red.log` (`KZ-PRM-01`) — wrapper sin `usage`, schema sin campos v1.1.0, peaje last-wins, rollup sin `tokens_cached_total`.

## 7. Documentación de fase

Ya materializados: `clarify.md`, `objectives.md`. Esta `spec.md` + `plan.md` completan Diseño de Blueprint. Sin `*.json` paralelos de fase bajo `persist_ref`. **No** reescribir `_agent_handoff.md`.

## 8. Fuera de alcance (reafirmado)

- Estimación heurística de tokens/coste (Filtro A).
- Paneles web o alertas Telegram / Kalma2.
- Rediseño bus reactivo AUT-165 / umbrales AUT-158–159.
- Inventar `cost_usd` con tarifas locales.
- Mapear `cacheWriteTokens` a campos canónicos de agregación.
- Semillas `docs/todos/` (solo `agent:cumulo` / `Kaizen_Alert_Required`).
- Reabrir laudos Mayeuta `L-CAPTURE`..`L-SCOPE`.
