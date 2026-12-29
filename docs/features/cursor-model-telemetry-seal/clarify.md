---
feature_name: cursor-model-telemetry-seal
created: "2026-12-29"
updated: "2026-12-29"
process: feature
purpose: Estabilización Mayeuta — sellar provider/model verificados en llm_usage y desglose aditivo en telemetry-rollup (AUT-346)
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/cursor-model-telemetry-seal
persist_ref: docs/features/cursor-model-telemetry-seal
pbi_ref: AUT-346
execution_id: "7df7c609-4c64-475b-a2ee-b42f9aa6ff9a"
refinement_execution_id: "a3532db5-0c94-427e-80f7-b83c3b7ca468"
document_id: PBI-CORE-UBUF-4-CURSOR-MODEL-TELEMETRY-SEAL
norm_ref: features-documentation-pattern
mayeuta_verdict: ok
laudo: aut-346-cursor-model-telemetry-seal
open_decisions: 0
baseline_sha: 857d7cf2
depends_on: []
related:
  - AUT-169
  - AUT-353
---

# Clarificación — cursor-model-telemetry-seal

Transcript Mayeuta (2026-12-29). Fase **Estabilización de Requisitos** del proceso `feature`.
Semilla refinada: PBI **AUT-346** (`refine-item` `a3532db5-0c94-427e-80f7-b83c3b7ca468`, verdict `refined`, `open_questions: []`).
Provider Linear: sin copia nueva bajo `docs/todos/`. Canal leído: `.SddIA/state/tracker-outbound/AUT-346.jsonl`.
Semilla canónica: `.SddIA/workspaces/refine-item/a3532db5-0c94-427e-80f7-b83c3b7ca468/item.refined.md`.
Baseline DoR locked: `857d7cf2` (contraste refine `a682f9e8`). Esta parada: `clarify.md` + `objectives.md`; diseño Dedalo después.

---

## D0 — Apertura formal

| Pregunta | Decisión |
|----------|----------|
| Proceso | `feature` |
| `feature_name` | `cursor-model-telemetry-seal` |
| Rama | `feat/cursor-model-telemetry-seal` |
| `persist_ref` | `docs/features/cursor-model-telemetry-seal` |
| Tracker | **AUT-346** (Linear; tipo PBI) |
| `execution_id` | `7df7c609-4c64-475b-a2ee-b42f9aa6ff9a` |
| Refine previo | `a3532db5-0c94-427e-80f7-b83c3b7ca468` — DoR pbi cerrado |
| `depends_on` | `[]` |
| Trazas | AUT-169 (captura `llm_usage` v1.1.0) ya materializó `LlmUsageDto.model` / `provider`; AUT-353 es evidencia locked del ledger sin sello |
| Stop planning | esta parada: estabilización; Dedalo produce `spec.md` / `plan.md` |

**Toll:** un `persist_ref`, un PR.

Laudos soberanos de semilla (vinculantes, no reabiertos):

- **1A** — `sddia-qa telemetry-rollup --json` gana desglose **aditivo** por `(provider, model)`; campos actuales intactos; `0 B` en `SddIA/sddia-io`.
- **2A** — sello Filtro A de `provider`/`model` en el ledger de ejecuciones, precedencia estricta.
- **3A** — tensión del título `--model`: respetar `L-RESOLVE-SURFACE`; no inyectar `--model` a ciegas en CLI. AUT-346 sella y expone `provider` + `model` efectivos.

---

## D1 — Estado actual (Filtro A, no narrativa)

| Hecho | Evidencia |
|-------|-----------|
| Ledger locked `7911efad-d01c-4fa3-8fe4-83fb259164f6.json`: `process_name: pull-request-review`, `tracker_ref: AUT-353`, `status: completed`, `llm_usage.source: provider_reported`, `input_tokens: 457827`, `output_tokens: 45737`, `total_tokens: 503564`, `cached_tokens: 4513920`; **ausencia real** de `model` y `provider` | `.SddIA/telemetry/executions/2026-12-29/7911efad-d01c-4fa3-8fe4-83fb259164f6.json` |
| Card AUT-353 agrega tokens (`provider_reported_count: 2`, `tokens_prompt_total: 907689`, `tokens_cached_total: 8372352`) **sin** desglose `(provider, model)` | `.SddIA/telemetry/cards/AUT-353.json` |
| `LlmUsageDto` ya declara `model: Option<String>` y `provider: Option<String>` con `skip_serializing_if = Option::is_none`; `ProcessExecutionTelemetryDto::SCHEMA_VERSION = "1.1.0"` | `SddIA/sddia-io/src/execution_telemetry_contracts.rs` (`LlmUsageDto`, líneas de `model`/`provider`) |
| `build_llm_usage_from_provider` copia literales `model`/`provider` **solo** desde el objeto `usage`; comentario: thermodynamic_cost no inventa esos campos | mismo fichero |
| Guarda CLI viva: `resolved_model = resolve_phase_model(doc)` y comentario `# CLI: no se inventa --model (L-RESOLVE-SURFACE)`; `run_cli` (L1528) no recibe `resolved_model` | `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py` L2247–2262 |
| `resolve_phase_model` devuelve id **local** (perfil/tier/env/`composer-2.5`); el sobre `data.resolved_model` emite ese id local, no un literal del CLI | mismo script L550–577 y L2306 |
| Parser CLI: `parse_cli_structured_stdout` extrae `model`/`provider` del registro terminal si son strings no vacíos; el éxito CLI copia esos atributos a `usage_raw` **solo si** `usage` ya es dict | mismo script L240–243 y L2294–2309 |
| `normalize_provider_usage` copia `model`/`provider` literales; nunca `0` sintético | mismo script L169–174 |
| Tests AUT-169 cubren fixture stream-json **con** `model`/`provider` en el result; no cubren el caso tokens sin sello ni la prohibición de usar el id local | `SddIA/scripts/tools/test_kalma2_runtime_llm_usage.py` |
| Peaje vivo: `provider_usage_from_state` solo lee `/data/usage` o `/result/data/usage`; ignora `data.resolved_model` y `data.backend`. Merge intra-ejecución: model/provider distintos → último con usage | `SddIA/engine/sddia-aduana/src/engine/execution_telemetry_peaje.rs` |
| `execute-process/.../execution_telemetry_peaje.rs` es reexport (`pub use sddia_aduana::...`); `telemetry_execution_ledger.rs` **persiste** el DTO y **no** contiene `build_llm_usage_from_provider` (refs locked `:86,114,155` desfasadas respecto al árbol vivo) | `SddIA/engine/execute-process/src/engine/{execution_telemetry_peaje,telemetry_execution_ledger}.rs` |
| `telemetry_reactive.rs:538` construye `LlmUsageDto` `Unavailable` con `model/provider: None` en el sobre de **sesión** (no es el ledger de ejecución) | `SddIA/engine/execute-process/src/engine/telemetry_reactive.rs` |
| `LlmUsageRollupDto` expone `provider_reported_count`, `unavailable_count`, `coverage`, totales de tokens y `cost_usd_total`; **no** hay desglose por `(provider, model)` | `SddIA/engine/sddia-telemetry-rollup/src/types/report.rs` + `engine/llm_coverage.rs` |
| Proyección CLI: `telemetry_rollup.rs` serializa `RollupReportDto` tal cual; no parsea `docs/audits/*.md` | `SddIA/tools/sddia-qa/src/telemetry_rollup.rs` |
| `run_sdk` invoca `Agent.prompt(..., model=resolved)` y devuelve texto plano; no hay parse estructurado de usage/model en ese camino | runtime Python L1566–1587 |
| Canal tracker | `.SddIA/state/tracker-outbound/AUT-346.jsonl` (refine-item + lifecycle feature) |

**Hueco vivo:** hay tokens literales y schema v1.1.0 ya admite `model`/`provider`, pero el ledger de producción omite el par y el rollup no agrupa por él. El id local `resolve_phase_model` **no** es evidencia verificada de modelo efectivo.

---

## D2 — Fisuras / tentaciones (triadas)

| ID | Tentación | Clasificación | Resolución |
|----|-----------|---------------|------------|
| L-01 | Inyectar `--model` en `run_cli` porque el título lo nombra | *Romper L-RESOLVE-SURFACE / laudo 3A* | **L-SURFACE** — CLI no recibe `--model` a ciegas; solo se propaga donde la superficie lo soporte explícitamente (SDK ya pasa `model=`). |
| L-02 | Sellar `llm_usage.model` con `data.resolved_model` / `resolve_phase_model` | *Inferencia no verificada* | **L-NO-LOCAL** — el id local de fase es `requested`/handoff, no sello. Prohibido promoverlo a `llm_usage.model` si el CLI no lo devolvió. |
| L-03 | Inventar `provider: cursor` porque el runtime se llama cursor | *Atribución no verificada* | **L-PROVIDER** — `provider` entra por (1) literal de `usage`/terminal CLI o (2) literal determinista del adaptador/backend **efectivamente invocado**. Sin evidencia → omitir. |
| L-04 | Subir schema/DTO en `sddia-io` porque faltan campos | *P7 / ABI 1.1.0* | **L-ABI** — `0 B` en `SddIA/sddia-io`; los campos ya existen. |
| L-05 | Colapsar modelos mixtos a un único escalar en el rollup | *Pérdida de auditoría de cuota* | **L-ADDITIVE** — desglose aditivo por par; los campos actuales no se sustituyen ni se inventa un modelo único de ventana. |
| L-06 | Atribuir a un par las ejecuciones con tokens y par omitido | *Contaminar cuota* | **L-UNSEALED** — cubos `(provider, model)` solo con ambos literales sellados no vacíos. Runs sin par siguen en totales globales y no se etiquetan `unknown`. |
| L-07 | Seguir las líneas locked del ledger como si el builder viviera ahí | *Evidencia fósil* | **L-DRIFT** — Dedalo mapea el cableado vivo: wrapper → peaje aduana (`provider_usage_from_state`) → ledger. Las refs locked se conservan como ancla histórica, no como SSOT de línea. |
| L-08 | Ampliar a F4/F5/reindex/AUT-323 | *Acreción* | **L-SCOPE** — fuera de alcance explícito del PBI. |
| L-09 | Materializar PBI en `docs/todos/` | *Provider Linear / KM* | **L-TRACKER** — `pbi_ref: AUT-346`; KM solo `agent:cumulo` / `Kaizen_Alert_Required`. |
| L-10 | Declarar SHA HEAD actual sin evidencia git-manager | *Inventar éxito* | **L-TRUTH** — `git_status` MCP confirma `?? docs/features/cursor-model-telemetry-seal/`; `rev-parse` no está en whitelist (`CERBERO_DENY`). Baseline DoR permanece `857d7cf2`; no se inventa SHA vivo. |

---

## D3 — Decisiones estabilizadas

| ID | Decisión |
|----|----------|
| **L-MISSION** | Sellar `provider` y `model` **verificados** dentro de `llm_usage` del ledger de ejecuciones y exponer desglose aditivo por `(provider, model)` en `sddia-qa telemetry-rollup --json`, para auditar cuota sin raspar `docs/audits/*.md`. |
| **L-SURFACE** | Respetar `L-RESOLVE-SURFACE`: no inyectar `--model` a ciegas en CLI (`run_cli` L1528 / despacho L2247–2314). Propagar modelo solo donde la superficie lo soporte de forma explícita. |
| **L-SEAL** | Precedencia Filtro A cuando hay usage con tokens (`source: provider_reported`) u otros literales que ya marcan `provider_reported`: (1) literales `provider`/`model` dentro de `usage` del proveedor; (2) `model` **verificado** devuelto por el CLI + `provider` determinista del adaptador/backend efectivamente invocado; (3) prohibido `requested_model`, `resolve_phase_model` local u otra inferencia no verificada; (4) omitir (`None`) si falta evidencia verificada. |
| **L-NO-LOCAL** | `data.resolved_model` del wrapper, mientras siga siendo el id local de `resolve_phase_model`, **no** es sello. El peaje no puede copiarlo a `llm_usage.model` por el solo hecho de estar en el sobre. |
| **L-PROVIDER** | El `provider` de respaldo (paso 2) es el del adaptador/backend **invocado** (p. ej. el backend `cli`/`sdk` realmente ejecutado), no un default cosmético ni un proveedor no usado. |
| **L-OMIT** | `skip_serializing_if = Option::is_none` se mantiene: ausencia verificada → clave omitida / `None`; nunca string vacío ni placeholder. |
| **L-PEAJE** | El sello observable es el JSON del ledger `.SddIA/telemetry/executions/<fecha>/*.json`. El merge multi-fase vigente (numéricos suma; model/provider distintos → último con usage) se conserva salvo que Dedalo demuestre incompatibilidad con L-SEAL; no last-wins de un id local. |
| **L-ROLLUP** | Agregación en `SddIA/engine/sddia-telemetry-rollup`; proyección en `SddIA/tools/sddia-qa/src/telemetry_rollup.rs`. `telemetry-rollup --json` (modos `--tracker-ref` y `--since/--until`) añade desglose aditivo por `(provider, model)` con conteos y totales de tokens. Preservar `provider_reported_count`, `unavailable_count`, `coverage`, totales y `cost_usd_total`. Retrocompat de lectura de rollups históricos sin el campo nuevo. |
| **L-ADDITIVE** | Ventana o tracker con varios pares → varios cubos. Prohibido inventar un único `model`/`provider` escalar de la consulta. |
| **L-UNSEALED** | Solo pares con `provider` y `model` sellados no vacíos entran en cubos. Ejecuciones `provider_reported` sin par no se asignan a un cubo inventado. |
| **L-ABI** | `0 B` diff `SddIA/sddia-io`. `0` handlers nuevos en `execute-process/src/engine/handlers/`. `0` dependencias nuevas en `execute-process/Cargo.toml` ni pesadas en `sddia-qa/Cargo.toml`. `0` cambios en `sddia-core`, `sddia-core-memory`, `lancedb-memory-adapter`. |
| **L-DRIFT** | Cableado vivo: wrapper Python; peaje en `sddia-aduana` (crate lib de `execute-process`); persistencia en `telemetry_execution_ledger.rs`. Dedalo no diseña contra las líneas fósiles del ledger. Tocar el crate lib `sddia-aduana` para el peaje **no** cuenta como handler nuevo ni como diff de `sddia-io`. Radio KA-TOR-01 sigue siendo los binarios `-p execute-process -p sddia-qa` (release y debug). |
| **L-TEST** | Tests: wrapper (tokens+model/provider CLI; tokens sin model/provider → sin sello local; guarda CLI sin `--model`); peaje/ledger (4 casos de precedencia L-SEAL); rollup mixto de pares + conservación de campos actuales. Nombres de fichero `<= 128` bytes (`ecryptfs`). |
| **L-CAPSULE** | Post-forja: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. Prohibido hardcodear conteo de cápsulas en CAs. |
| **L-SCOPE** | Fuera: F4 consulta por `execution_id`; F5 `io_contracts`; `reindex` HTTP 429; `atoms.upsert capsule failed`; carrera post-DCC / índice huérfano; flake AUT-323; paneles; tarifas locales; reescritura AUT-169 más allá del sello. |
| **L-TRACKER** | Canal **AUT-346**; sin fichero nuevo en `docs/todos/`. |
| **L-GIT** | Git solo vía `skill:git-manager`. |
| **L-STOP** | Esta invocación cierra estabilización; handoff a Dedalo (`spec` / `plan`). |

---

## D4 — Criterios de aceptación (contrato de Done)

| ID | Criterio |
|----|----------|
| **AC-1** | `kalma2-agent-runtime-cursor.py` respeta `L-RESOLVE-SURFACE` (no inyecta `--model` a ciegas en CLI vía `run_cli`) y cubre con tests unitarios la emisión verificada de `usage` / `model` / `provider` del adaptador invocado. |
| **AC-2** | Ledger `.SddIA/telemetry/executions/<fecha>/*.json` sella `llm_usage.provider` y `llm_usage.model` con precedencia L-SEAL; omite el campo si no hay evidencia verificada. Tests `--lib` cubren los 4 casos. |
| **AC-3** | `sddia-qa telemetry-rollup --json` expone desglose aditivo por `(provider, model)` (conteos y totales de tokens), preserva campos actuales y no inventa un escalar único ante mezcla de modelos. |
| **AC-4** | `0 B` en `SddIA/sddia-io` (ABI `1.1.0`); `0` handlers nuevos; `0` dependencias nuevas/pesadas en los Cargo.toml locked; `0` cambios en `sddia-core`, `sddia-core-memory`, `lancedb-memory-adapter`. |
| **AC-5** | Tests `--lib` de `execute-process` y `sddia-qa` (y `sddia-telemetry-rollup` si aplica) pasan bajo `RUSTFLAGS="-Dwarnings"`; `verify-compiled-capsules --json` cumple `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. Radio KA-TOR-01: `-p execute-process -p sddia-qa` en release y debug. |

Oráculos mecánicos (Dedalo/plan, no implementación aquí): unittest del runtime + fixtures stream-json con/sin model; tests peaje/ledger de los 4 casos L-SEAL; test rollup de pares mixtos; `verify-compiled-capsules`; no usar grep manual como único oráculo.

---

## D5 — Preguntas abiertas

Ninguna. DoR pbi cerrado en refine-item (`open_questions: []`). Filtro A confirma: schema v1.1.0 ya tiene `model`/`provider`; ledger AUT-353 omite ambos pese a tokens; CLI no inyecta `--model`; peaje solo lee `/data/usage`; rollup no desglosa pares. Forma exacta del campo aditivo del rollup, literal de `provider` del backend invocado y punto de inyección en el sobre de fase los fija Dedalo respetando **L-SEAL** / **L-NO-LOCAL** / **L-SURFACE** / **L-ADDITIVE** / **L-ABI** / **L-DRIFT**.

---

## D6 — Handoff a Dedalo

Entradas: semilla `item.refined.md` (AUT-346), este `clarify.md`, `objectives.md`, runtime Python (parser/normalize/run_cli/despacho), peaje aduana, ledger, `llm_coverage.rs` / `report.rs`, `sddia-qa/.../telemetry_rollup.rs`, ledger locked `7911efad-…`.

Restricciones no relajables: L-RESOLVE-SURFACE; sello solo con evidencia verificada; prohibido id local `resolve_phase_model`; desglose aditivo; 0 B `sddia-io`; 0 handlers nuevos; KA-TOR-01 sin conteo mágico; sin KM desde Mayeuta/Tekton/Argos; sin materializar `docs/todos/`.

Continúa en `spec.md` / `plan.md`.

## Ley aplicada

- `features-documentation-pattern` (un `.md` por fase + frontmatter)
- Proceso `feature`; Git vía `skill:git-manager`
- Filtro A / DA-2: cero valores inventados
- Tracker Linear: sin materializar PBI en `docs/todos/`
- P7 Cero Engorde (laudos 1A/2A/3A)
