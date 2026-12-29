---
feature_name: cursor-model-telemetry-seal
created: "2026-12-29"
updated: "2026-12-29"
process: feature
purpose: Blueprint mecanizable — sello Filtro A de provider/model verificados en llm_usage y desglose aditivo (provider, model) en telemetry-rollup (AUT-346)
base: main
scope: wrapper kalma2-agent-runtime-cursor sello L-SEAL; peaje sddia-aduana; ledger executions; LlmUsageRollupDto.by_provider_model; proyeccion sddia-qa telemetry-rollup; 0 B sddia-io
branch_name: feat/cursor-model-telemetry-seal
persist_ref: docs/features/cursor-model-telemetry-seal
pbi_ref: AUT-346
tracker_ref: AUT-346
document_id: PBI-CORE-UBUF-4-CURSOR-MODEL-TELEMETRY-SEAL
execution_id: "7df7c609-4c64-475b-a2ee-b42f9aa6ff9a"
refinement_execution_id: "a3532db5-0c94-427e-80f7-b83c3b7ca468"
agent: dedalo
agents: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
baseline_sha: 857d7cf2
depends_on: []
related:
  - AUT-169
  - AUT-353
---

# Especificación técnica — cursor-model-telemetry-seal (`AUT-346`)

Laudos bloqueados: `L-MISSION`..`L-STOP` (`clarify.md`) y laudos 1A/2A/3A. Esta spec fija nombres, firmas, layouts, literales y oráculos. **No** reabre el laudo Mayeuta.

Puntos que D5 dejó a Dedalo, cerrados aquí:

| Hueco D5 | Cierre Dedalo |
|----------|----------------|
| Forma del campo aditivo del rollup | `LlmUsageRollupDto.by_provider_model: Vec<LlmProviderModelBucketDto>` |
| Literal de `provider` del backend invocado | tabla `invoked_adapter_provider` §2.3; nunca `cli`/`sdk`/`mock` ni `llm_provider` de fase |
| Punto de inyección en el sobre de fase | solo dentro de `data.usage` del wrapper; el peaje **no** lee `data.resolved_model` ni `data.backend` |

## 0. Inventario de evidencia viva (pre-blueprint)

| Hecho | Evidencia |
|-------|-----------|
| Ledger locked AUT-353: tokens `provider_reported`; **ausencia** de `model` y `provider` | `.SddIA/telemetry/executions/2026-12-29/7911efad-d01c-4fa3-8fe4-83fb259164f6.json` |
| Card AUT-353: `provider_reported_count: 2`, totales de tokens, **sin** desglose de pares | `.SddIA/telemetry/cards/AUT-353.json` |
| Esta ejecución (fase Mayeuta): `runtime_response.data.usage` = `{input_tokens, output_tokens, cached_tokens}` **sin** `model`/`provider`; `data.resolved_model: composer-2.5` (id local); `data.backend: cli`; `phase.llm_provider: antigravity` | `.SddIA/workspaces/feature/7df7c609-4c64-475b-a2ee-b42f9aa6ff9a/phase_reports.json` |
| `LlmUsageDto` ya declara `model`/`provider` con `skip_serializing_if`; `SCHEMA_VERSION = 1.1.0`; `build_llm_usage_from_provider` copia literales **solo** desde `usage` | `SddIA/sddia-io/src/execution_telemetry_contracts.rs` — **0 B** en este ciclo |
| Parser CLI extrae `model`/`provider` del terminal si son strings no vacíos; el éxito copia esos atributos a `usage_raw` **solo si** `usage` ya es dict | `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py` `parse_cli_structured_stdout` / `run_agent_phase` |
| Guarda CLI: `# CLI: no se inventa --model (L-RESOLVE-SURFACE)`; `run_cli` no recibe `resolved_model` | mismo script, despacho AGENT_PHASE |
| SDK: `Agent.prompt(..., model=resolved)` y retorno de texto plano; no parsea usage/model del resultado | `run_sdk` |
| Peaje vivo: `provider_usage_from_state` lee solo `/data/usage` \| `/result/data/usage`; merge numérico suma; `model`/`provider` distintos → último con usage | `SddIA/engine/sddia-aduana/src/engine/execution_telemetry_peaje.rs` |
| Reexport execute-process: `pub use sddia_aduana::engine::execution_telemetry_peaje::*` | `SddIA/engine/execute-process/src/engine/execution_telemetry_peaje.rs` |
| Ledger persiste el DTO; **no** aloja el builder (refs locked `:86,114,155` fósiles) | `telemetry_execution_ledger.rs` |
| `LlmUsageRollupDto` sin desglose de pares | `SddIA/engine/sddia-telemetry-rollup/src/types/report.rs` + `engine/llm_coverage.rs` |
| CLI rollup serializa `RollupReportDto` tal cual; `--date` relee envelope histórico | `SddIA/tools/sddia-qa/src/telemetry_rollup.rs` |
| Tests wrapper AUT-169 cubren fixture **con** model/provider en el result; no cubren tokens sin sello ni prohibición del id local | `SddIA/scripts/tools/test_kalma2_runtime_llm_usage.py` |
| Git MCP `git_status`: `?? docs/audits/AUT-346.md`, `?? docs/features/cursor-model-telemetry-seal/` | evidencia git-manager vía MCP; SHA HEAD vivo no materializado (`rev-parse` fuera de whitelist). Baseline DoR `857d7cf2` |

**Hueco vivo confirmado en esta misma ejecución:** hay tokens literales y schema 1.1.0 admite el par, pero el sobre de fase omite `usage.model`/`usage.provider` y expone el id local en `data.resolved_model`. El peaje, al ignorar ese id, deja el ledger sin sello.

## 1. Superficie CLI y emisión verificada (`AC-1` / `L-SURFACE` / `L-NO-LOCAL`)

### 1.1 Guarda `L-RESOLVE-SURFACE` (invariante)

- `run_cli` **no** recibe `resolved_model` y **no** añade `--model` al argv.
- `resolve_cli` / `_ensure_structured_output_flags` conservan `--output-format stream-json`. Prohibido introducir `--model` ahí.
- SDK **sí** propaga modelo: `run_sdk(..., model_id=resolved_model)` porque esa superficie lo soporta de forma explícita (`Agent.prompt(..., model=resolved)`).
- `data.resolved_model` puede seguir emitiéndose como handoff/auditoría del id local. **No** es sello.

### 1.2 Helper puro de sello (testeable sin subprocess)

Nueva función en el wrapper (nombre canónico):

```python
def seal_verified_llm_attrs(
    usage: dict[str, Any] | None,
    parsed: dict[str, Any],
    *,
    backend: str,
    cli_bin: str | None,
) -> dict[str, Any] | None:
    """Aplica L-SEAL sobre un usage ya normalizado. Nunca lee resolve_phase_model."""
```

Precedencia **por campo** (model y provider se sellan de forma independiente; L-SEAL no exige conjunción para persistir un solo literal verificado):

1. Literal no vacío ya presente en `usage` (tras `normalize_provider_usage`).
2. Si falta `model`: string no vacío `parsed["model"]` **solo** si salió del terminal CLI (`parse_cli_structured_stdout`). Eso es modelo **verificado por CLI**.
3. Si falta `provider`: string no vacío `parsed["provider"]` del terminal; si sigue ausente, `invoked_adapter_provider(backend, cli_bin)` (§2.3).
4. Prohibido copiar `resolved_model`, `resolve_phase_model`, `requested_model`, `phase.llm_provider`, ni el nombre del runtime.
5. Si un campo sigue sin evidencia → omitir la clave (nunca `""`, `unknown` ni placeholder).

Reglas de existencia del objeto `usage`:

- El sello **solo** opera si `normalize_provider_usage` devolvió dict (hay al menos un literal de tokens/coste/atributo).
- **Prohibido** crear `data.usage` solo para alojar `resolved_model`.
- Si el CLI devolvió `usage` de tokens sin `model`/`provider`, el dict se conserva y se intenta completar con pasos 2–3.
- MOCK (`SDDIA_AGENT_RUNTIME_MOCK`): no inventar `usage` ni sello.

Cableado en `run_agent_phase` (camino éxito), después del parse actual:

1. `parsed = parse_cli_structured_stdout(out)` (CLI **y** SDK: si el SDK devuelve texto plano, no hay terminal → sin literales).
2. Copiar `parsed.model`/`parsed.provider` a `usage_raw` **solo si** `usage` ya es dict (comportamiento vivo; el helper de sello cubre el resto).
3. `usage = normalize_provider_usage(usage_raw)`.
4. `usage = seal_verified_llm_attrs(usage, parsed, backend=backend, cli_bin=cli_bin)`.
5. Si `usage is not None`: `data_ok["usage"] = usage`.
6. `data_ok["resolved_model"]` y `data_ok["backend"]` se mantienen como metadatos de fase; el peaje no los usa para el sello.

`cli_bin`: basename del argv0 de `resolve_cli()` cuando `backend == "cli"`; `None` en SDK/mock.

### 1.3 Camino SDK

- Si `run_sdk` sigue devolviendo solo texto, el parse no produce terminal → no hay `model` verificado; `provider` puede sellarse vía adaptador **solo si** ya existe `usage` (hoy el SDK no emite usage → ambos omitidos). Correcto Filtro A.
- Si en el futuro el resultado SDK fuera JSON con `usage`/`model`/`provider` literales, el mismo parser+sello aplica.
- El `model=` pasado a `Agent.prompt` es requested/local: **prohibido** promoverlo a `usage.model`.

### 1.4 Tests wrapper (`AC-1`)

Extender `SddIA/scripts/tools/test_kalma2_runtime_llm_usage.py` (nombre `<= 128` bytes):

| Caso | Expectativa |
|------|-------------|
| Fixture stream-json con tokens + `model`/`provider` en result | `usage` canónico con ambos literales |
| Tokens sin `model`/`provider` en result; `resolved_model` local presente en el sobre simulado | `usage` **sin** `model`; `provider` = `cursor` si `cli_bin` ∈ {`cursor-agent`,`agent`}; **nunca** `composer-2.5` copiado del id local |
| `run_cli` / `resolve_cli` argv | no contiene `--model` |
| SDK / model_id requested | `seal_verified_llm_attrs` no escribe el requested como `model` |
| MOCK | sin `usage` inventado |

## 2. Sello peaje / ledger (`AC-2` / `L-SEAL` / `L-PEAJE` / `L-DRIFT`)

### 2.1 Cableado vivo (no fósil)

```text
wrapper data.usage (sellado)
  → phase_reports[].runtime_response
    → sddia-aduana provider_usage_from_state
      → sddia-io build_llm_usage_from_provider   # 0 B; ya copia usage.model/provider
        → telemetry_execution_ledger persist
          → .SddIA/telemetry/executions/<fecha>/*.json
```

Tocar `sddia-aduana` para el peaje **no** es handler nuevo ni diff de `sddia-io`.

### 2.2 Cambios de peaje (mínimos)

`provider_usage_from_state` **sigue** leyendo solo `/data/usage` y `/result/data/usage`.

Obligatorio:

- **No** leer `runtime_response.data.resolved_model`, `data.backend`, ni `phase_reports[].resolved_model` / `llm_provider`.
- Conservar merge vigente: numéricos suma; `model`/`provider` distintos → último literal verificado con usage. Compatible con L-SEAL porque el wrapper ya impide que un id local entre en `usage`.
- `build_llm_usage_from_provider` no se muta (vive en `sddia-io`).
- Ledger: no cambia la persistencia; el sello observable es el JSON emitido.

Si `pub(crate)` impide que `execute-process --lib` ejercite el peaje, se permite elevar a `pub` `provider_usage_from_state` y `build_peaje_execution_telemetry` dentro de `sddia-aduana`. Eso no es handler nuevo.

### 2.3 Literal `invoked_adapter_provider` (cierre D5)

El `provider` de respaldo (paso 2) es la identidad del **adaptador efectivamente invocado**, no el transporte ni un default cosmético del nombre del runtime.

| Invocación verificada | Literal `provider` |
|------------------------|--------------------|
| `backend == "cli"` y basename(`cli_bin`) ∈ {`cursor-agent`, `agent`} | `cursor` |
| `backend == "sdk"` (Cursor SDK `Agent.prompt`) | `cursor` |
| `backend == "cli"` y argv0 es otro comando (`SDDIA_AGENT_RUNTIME_CLI` custom) | omitir; no inventar `cursor` |
| `backend == "mock"` u otro | omitir |

Prohibido sellar `provider` con: `cli`, `sdk`, `mock`, `antigravity`, `kalma2-agent-runtime-cursor`, o `phase.llm_provider`.

Justificación Filtro A: el proceso conoce qué binario/SDK lanzó. Eso es evidencia de adaptador, no inferencia del modelo. En la fase Mayeuta de esta ejecución, `backend=cli` y el usage no trae provider: tras la forja, si el argv0 es `cursor-agent`\|`agent`, el ledger podrá sellar `provider: cursor` y **seguirá omitiendo** `model` mientras el CLI no lo devuelva.

### 2.4 Cuatro casos `--lib` (`AC-2`)

| ID | Fixture de `phase_reports` | `llm_usage` esperado |
|----|----------------------------|----------------------|
| **S1** | `data.usage` con tokens + `model` + `provider` literales | ambos sellados tal cual |
| **S2** | tokens sin par; wrapper ya inyectó `model` verificado CLI y `provider` de adaptador en `usage` | ambos sellados |
| **S3** | tokens sin par; `data.resolved_model` = id local; `usage` sin `model` | `model` omitido; **no** copiar el id local |
| **S4** | tokens sin par y sin provider de adaptador (custom CLI / mock) | `model` y `provider` omitidos |

Oráculo: tests `aut346_*` en el peaje SSOT (`sddia-aduana`) **y** los mismos 4 casos alcanzables desde `cargo test -p execute-process --lib` (reexport). Nombres de test `<= 128` bytes.

## 3. Desglose aditivo rollup (`AC-3` / `L-ROLLUP` / `L-ADDITIVE` / `L-UNSEALED`)

Agregación: `SddIA/engine/sddia-telemetry-rollup`. Proyección: `SddIA/tools/sddia-qa/src/telemetry_rollup.rs` (serializa el DTO; sin parseo de `docs/audits/*.md`).

### 3.1 Forma cerrada (cierre D5)

```rust
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LlmProviderModelBucketDto {
    pub provider: String,
    pub model: String,
    pub provider_reported_count: u64,
    pub tokens_prompt_total: Option<u64>,
    pub tokens_completion_total: Option<u64>,
    pub tokens_cached_total: Option<u64>,
    pub cost_usd_total: Option<f64>,
}

pub struct LlmUsageRollupDto {
    // campos actuales intactos:
    pub provider_reported_count: u64,
    pub unavailable_count: u64,
    pub coverage: f64,
    pub tokens_prompt_total: Option<u64>,
    pub tokens_completion_total: Option<u64>,
    pub tokens_cached_total: Option<u64>,
    pub cost_usd_total: Option<f64>,
    /// Aditivo AUT-346. Default [] para rollups históricos.
    #[serde(default)]
    pub by_provider_model: Vec<LlmProviderModelBucketDto>,
}
```

Reexportar `LlmProviderModelBucketDto` desde `sddia-telemetry-rollup/src/lib.rs` junto a `LlmUsageRollupDto`.

`ItemRollupReportDto` y `WindowRollupReportDto` heredan el campo vía `llm_usage`. Aplica a `--tracker-ref` y `--since/--until`. El modo `--date` relee envelope persistido: históricos sin la clave siguen deserializando gracias a `#[serde(default)]`; no se reescribe el fichero diario en este ciclo.

### 3.2 Algoritmo `aggregate_llm`

Conservar el cálculo actual de conteos globales, coverage y totales.

Añadir:

1. Solo runs `source == ProviderReported`.
2. Entran al cubo **solo** si `provider` y `model` son `Some` y, tras trim, no vacíos.
3. Clave `(provider, model)` exacta (sin case-fold inventado).
4. Por cubo: `provider_reported_count += 1`; sumar tokens/coste **solo** literales `Some` (misma regla Filtro A que el global; campo nunca visto → `None`, nunca `0` sintético).
5. Runs `provider_reported` sin par completo: siguen en totales globales; **no** se asignan a `unknown` ni a un cubo parcial.
6. Orden determinista: `BTreeMap<(provider, model)>` → `Vec` ordenado por `(provider, model)`.
7. Ventana/tracker con varios pares → varios cubos. **Prohibido** emitir un único `model`/`provider` escalar de la consulta.
8. `LlmUsageRollupDto::empty()` inicializa `by_provider_model: vec![]`.

La suma de `provider_reported_count` de los cubos **puede ser menor** que el `provider_reported_count` global (runs sin sello). Eso es L-UNSEALED, no un bug.

### 3.3 Tests rollup

| Suite | Caso |
|-------|------|
| `sddia-telemetry-rollup --lib` `aut346_mixed_provider_model_buckets` | dos pares distintos → dos cubos; tokens por cubo; globales intactos; run unsealed no crea cubo |
| misma crate | regresión `does_not_estimate_unavailable` |
| `sddia-qa --lib` | serializar `RollupReportDto::Item` incluye `by_provider_model`; JSON histórico sin la clave deserializa a `[]` |

## 4. P7 / ABI / radio (`AC-4` / `L-ABI`)

| Pieza | Límite |
|-------|--------|
| `SddIA/sddia-io` | `0 B` |
| `execute-process/src/engine/handlers/` | `0` handlers nuevos |
| `execute-process/Cargo.toml` | `0` deps nuevas |
| `sddia-qa/Cargo.toml` | `0` deps pesadas nuevas |
| `sddia-core`, `sddia-core-memory`, `lancedb-memory-adapter` | `0` cambios |

Touchpoints autorizados:

- `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py`
- `SddIA/scripts/tools/test_kalma2_runtime_llm_usage.py`
- `SddIA/engine/sddia-aduana/src/engine/execution_telemetry_peaje.rs` (y visibilidad `pub` si hace falta)
- tests `--lib` en `execute-process` que reexporta el peaje
- `SddIA/engine/sddia-telemetry-rollup/src/{types/report.rs,engine/llm_coverage.rs,lib.rs}`
- `SddIA/tools/sddia-qa/src/telemetry_rollup.rs` (proyección/tests; el JSON sale del DTO)

## 5. Oráculos mecánicos (`AC-1`..`AC-5` / KZ-PRM-01)

Cada AC tiene oráculo ejecutable. **Prohibido** grep manual como único medio.

| ID | Criterio | Oráculo |
|----|----------|---------|
| **AC-1** | CLI sin `--model` inventado + emisión verificada | `python3 SddIA/scripts/tools/test_kalma2_runtime_llm_usage.py` (casos §1.4) |
| **AC-2** | Sello Filtro A en ledger; 4 casos | `RUSTFLAGS="-Dwarnings" sddia-qa run-cargo-test --json -- -p execute-process --lib aut346` (+ peaje SSOT `sddia-aduana` si el reexport exige tests allí) |
| **AC-3** | Desglose aditivo; campos actuales; mixto sin escalar único | `RUSTFLAGS="-Dwarnings" sddia-qa run-cargo-test --json -- -p sddia-telemetry-rollup --lib aut346` y `-p sddia-qa --lib aut346`; smoke `sddia-qa telemetry-rollup --tracker-ref <ID> --json` sobre fixture |
| **AC-4** | `0 B` sddia-io / 0 handlers / 0 deps | `skill:git-manager` `diff_name_only` + lectura de Cargo.toml; no oráculo grep-only |
| **AC-5** | `--lib` verde + cápsulas | `RUSTFLAGS="-Dwarnings"` tests `--lib` de `execute-process`, `sddia-qa` y `sddia-telemetry-rollup`; `sddia-qa verify-compiled-capsules --json` → `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. Radio KA-TOR-01: rebuild `-p execute-process -p sddia-qa` release **y** debug. **Prohibido** hardcodear conteo de cápsulas |

Ola 0 (rojo, **antes** de genoma productivo): capturar en `docs/features/cursor-model-telemetry-seal/oracle-red.log`:

- wrapper/fase viva: usage con tokens y sin `model`/`provider`; `resolved_model` local presente;
- ledger `7911efad-…` sin par;
- `LlmUsageRollupDto` sin `by_provider_model`;
- guarda CLI sin `--model` (esta guarda ya es verde: se registra como no-regresión, no como rojo inventado).

## 6. Viabilidad RBAC

`feature.context` / ejecutor: `ecosystem-evolution`, `filesystem-ops`, `source-control`.

| Cápsula indexada | context | ¿Permitido? |
|------------------|---------|-------------|
| `agent:dedalo` | fase design | sí |
| `agent:tekton` | fase execution | sí |
| `agent:argos` | fase verification | sí |
| `skill:git-manager` | source-control | sí |
| `skill:filesystem-manager` | filesystem-ops | sí |
| `action:execute-process` | orquestación feature | sí vía runtime |

`sddia-qa` es binario de oráculo (composition root), no fila del índice `tools`. El plan delega `agent:tekton` / `agent:argos`; los comandos QA quedan como oráculos, no como `delegates_to` inventado.

## 7. Documentación de fase

Ya materializados: `clarify.md`, `objectives.md`. Esta `spec.md` + `plan.md` completan Diseño de Blueprint. Patrón v1: un `.md` por fase, sin `.json` paralelo. El runtime gobierna `_agent_handoff.md`.

## 8. Fuera de alcance (reafirmado)

- Inyectar `--model` en CLI contra `L-RESOLVE-SURFACE`.
- Sellar `resolve_phase_model` / `data.resolved_model` / `llm_provider` de fase.
- Versionar o mutar `SddIA/sddia-io` / ABI 1.1.0.
- F4 por `execution_id`; F5 `io_contracts`; reindex 429; `atoms.upsert`; carrera post-DCC; flake AUT-323.
- Inventar `cost_usd` o tokens; parsear `docs/audits/*.md`.
- Reescribir cards/rollups diarios históricos; paneles; tarifas locales.
- Semillas `docs/todos/` (solo `agent:cumulo` / `Kaizen_Alert_Required`).
- Reabrir laudos Mayeuta.
