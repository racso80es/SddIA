---
feature_name: aut-364
created: "2026-12-31"
process: bug-fix
phase: design
branch_name: fix/aut-364
persist_ref: docs/fixes/aut-364
pbi_ref: AUT-364
tracker_ref: AUT-364
execution_id: "89589e2a-25d2-413e-b53c-5f64a42aa89e"
priority: high
effort_est: S
value_class: BLINDAJE
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - AUT-169
  - AUT-346
  - AUT-361
  - AUT-362
impacts_doc: false
dedalo_verdict: ok
---

# Spec — AUT-364: `usage` de fase sin `model` sellado → `by_provider_model` vacío en rollup

Entrada: `objectives.md` + semilla inyectada AUT-364 + `async_inputs.json` del workspace. `PersistKind::Fix` → `docs/fixes/aut-364`.
Este `spec.md` junto a `plan.md` es el contrato de Tekton.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `docs/fixes/aut-364/objectives.md` | OK — rama `fix/aut-364`, `persist_ref`, `execution_id`, misión. |
| `.SddIA/workspaces/bug-fix/89589e2a-…/async_inputs.json` | OK — `bug_summary` completo (incluye restricciones: sin mutar `sddia-io`/`sddia-core`, sin debilitar `aut346_s3_does_not_copy_local_resolved_model`). |
| Fichero PBI `AUT-364` | **No materializado** en el piloto (ni raíz, ni `docs/todos/`, ni `.SddIA/state/tracker-outbound/AUT-364.jsonl`). Diseño anclado en semilla + código + evidencia viva. |
| MCP `git_status` (baseline) | `?? docs/fixes/aut-364/` |
| `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py` | Ver «Causa raíz». |
| `SddIA/engine/sddia-aduana/src/engine/execution_telemetry_peaje.rs` | `provider_usage_from_state` L90-136 solo mergea `/data/usage` y `/result/data/usage`; `model`/`provider` solo desde ese objeto (L66-84). Correcto según L-SEAL; **no se toca**. |
| `SddIA/engine/sddia-telemetry-rollup/src/engine/llm_coverage.rs` | `aggregate_llm` L58-78: bucket `by_provider_model` exige `provider` **y** `model` no vacíos. Correcto; **no se toca**. |
| Evidencia viva `.SddIA/workspaces/bug-fix/54330caa-…/agent_stream.ndjson` | L1 `{"type":"system","subtype":"init",…,"model":"Claude Opus 5.5 300K Medium"}`; L478 `{"type":"result",…,"usage":{"inputTokens":42,"outputTokens":12074,"cacheReadTokens":785561,"cacheWriteTokens":55111}}` — **sin** `model` ni `provider` en el terminal. |
| Evidencia viva `.SddIA/workspaces/bug-fix/54330caa-…/phase_reports.json` | L88-93, L139-144, L195-200: `runtime_response.data.usage = {cached_tokens, input_tokens, output_tokens, provider: "cursor"}` — **sin** `model`. |
| Precedentes | `docs/fixes/aut-361/spec.md` (despacho `--model`), `docs/fixes/aut-362/spec.md` (alineación `llm_provider`); ambos dejan L-SEAL intacto y no cubren el sello de `model`. |

Requisitos mecanizables sin ambigüedad: no escala a Mayeuta.

## Problema

En el ledger de telemetría (`ProcessExecutionTelemetryDto.llm_usage`) las ejecuciones CLI de `cursor-agent` quedan `source: provider_reported` con tokens, `provider: "cursor"` y `model: null`. El rollup (`aggregate_llm`) sólo crea bucket `by_provider_model` con ambos no vacíos, de modo que `by_provider_model` sale vacío aunque haya cobertura `provider_reported`.

L-SEAL (AUT-346) prohíbe al peaje rellenar `model`/`provider` desde `resolved_model`/`llm_provider` de fase (vacuna `aut346_s3_does_not_copy_local_resolved_model`). Por tanto el par debe llegar **ya sellado** en `/data/usage` desde el wrapper.

## Reproducción (locked)

1. Leer `agent_stream.ndjson` de cualquier ejecución CLI reciente (p. ej. `bug-fix/54330caa-…`): `model` aparece únicamente en el registro `system/init`; el registro `result` lleva `usage` sin `model`.
2. Leer `parse_cli_structured_stdout` (`kalma2-agent-runtime-cursor.py` L229-298): el bucle L258-275 solo reconoce `type == assistant` (texto) y `type == result` (terminal); L292-295 copia `model`/`provider` **solo del terminal**. El registro `system/init` se descarta.
3. `run_agent_phase` L2401-2416: `usage_raw` hereda `parsed.model` (ausente) → `normalize_provider_usage` → `seal_verified_llm_attrs` L196-226: `model` sin fuente → `out.pop("model")`; `provider` cae a `invoked_adapter_provider("cli","cursor-agent") = "cursor"`.
4. Resultado: `data.usage = {…tokens, provider: "cursor"}` (confirmado en `phase_reports.json` L88-93) → peaje sella `provider` sin `model` → rollup sin bucket.

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| Fuente del literal | `cursor-agent --output-format stream-json` emite el modelo efectivo en `{"type":"system","subtype":"init","model":…}`, no en `result`. |
| Parser | `parse_cli_structured_stdout` ignora `system/init`; solo lee `model` del terminal. |
| Sello | `seal_verified_llm_attrs` es correcto: sella `model` si `parsed.model` existe; aquí no existe. |
| Peaje / rollup | Correctos bajo L-SEAL; consumen lo que llega. El defecto está aguas arriba (wrapper). |

El literal `system/init.model` lo emite el propio CLI invocado (adaptador efectivo), no el despacho local; es evidencia verificada compatible con L-SEAL, al mismo nivel que `result.model` (ya aceptado por AUT-169/AUT-346).

## Directrices (D1–D8)

| ID | Decisión |
|----|----------|
| **D1** | En `parse_cli_structured_stdout`, durante el bucle de registros, capturar `init_model` = `rec["model"]` (string `strip()` no vacío) de registros con `type == "system"` **y** `subtype == "init"`. Si hay varios, gana el último anterior al cierre. Ningún otro campo del init se usa (no `provider`, no `apiKeySource`). |
| **D2** | Precedencia tras procesar el terminal: (1) `terminal.model` literal (comportamiento actual, L292-295); (2) si `result` no tiene `model`, `result["model"] = init_model`. `provider` no cambia (terminal literal → `invoked_adapter_provider` en el sello). |
| **D3** | El literal se conserva **tal cual** (p. ej. `"Claude Opus 5.5 300K Medium"`, `"Composer 2.5"`): sin normalizar a slug, sin mapear contra `llm-registry.json`. Normalizar sería inventar. |
| **D4** | `seal_verified_llm_attrs`, `normalize_provider_usage`, `invoked_adapter_provider` y el bloque `run_agent_phase` L2401-2416 **sin cambios de contrato**: ya trasladan `parsed.model` → `usage.model`. Tekton solo los toca si la vacuna D6 lo exige, y nunca para leer `resolved_model`, `resolve_dispatch_model`, `resolve_phase_model`, `doc["llm_provider"]` ni `SDDIA_AGENT_RUNTIME_MODEL`. |
| **D5** | Sin `system/init` con `model` (o con `model` blanco) y sin `result.model` → `usage` sin `model` (L-SEAL: nunca el id de despacho). Camino SDK y MOCK sin cambios (no hay init; MOCK no inventa usage). Custom CLI: si su stdout trae un `system/init` con `model`, se sella (literal del proceso invocado); `provider` sigue omitido salvo literal. |
| **D6** | Vacunas Python `aut364_*` en fichero nuevo `SddIA/scripts/tools/test_kalma2_runtime_aut364.py` (unittest, 0 red, 0 Cursor live, nombres ≤ 128 B). Ver tabla en «Solución / L2». |
| **D7** | Radio cerrado: **0 B** en Rust (`sddia-aduana`, `sddia-io`, `sddia-core`, `sddia-telemetry-rollup`, `execute-process`), genoma `SddIA/*` (process/agents/skills/norms), `docs/todos/`. `aut346_s3_does_not_copy_local_resolved_model` y resto de `aut346_*` intactos y verdes. Sin rebuild KA-TOR-01 (script, no ELF); `verify-compiled-capsules --json` debe seguir `success: true`, `stale_count: 0`, `missing_count: 0`. |
| **D8** | Git exclusivamente vía `skill:git-manager`. `impacts_doc: false`. |

Mapa locked post-fix (stdout de `cursor-agent` → `data.usage`):

| stdout | `data.usage.model` | `data.usage.provider` |
|--------|--------------------|-----------------------|
| `system/init.model = "Composer 2.5"` + `result.usage` sin `model` | `"Composer 2.5"` | `"cursor"` |
| `system/init.model = "Y"` + `result.model = "X"` | `"X"` | `"cursor"` (o `result.provider` literal) |
| sin `system/init` + `result.usage` sin `model`; payload `resolved_model = "composer-2.5"` | ausente | `"cursor"` |
| `system/init.model = "   "` | ausente | `"cursor"` |
| `system/init.model = "Composer 2.5"`; payload `resolved_model = "claude-opus-5-5"` | `"Composer 2.5"` (literal del CLI, **no** el despacho) | `"cursor"` |
| stdout sin `usage` | sin `usage` (no se inventa) | — |

## Solución

### Ola 0 — oráculo en rojo (antes de mutar producto)

Tekton materializa `docs/fixes/aut-364/oracle-red.log` con evidencia **real**:
1. Baseline: `git_status`; `python3 SddIA/scripts/tools/test_kalma2_runtime_llm_usage.py`, `test_kalma2_runtime_aut361.py`, `test_kalma2_runtime_timeout.py` verdes; `sddia-qa run-cargo-test --json -- -p sddia-aduana --lib aut346` y `-p execute-process --lib aut346` verdes; `-p sddia-telemetry-rollup --lib llm_coverage` verde.
2. Añadir **primero** `test_kalma2_runtime_aut364.py` y ejecutarlo: `aut364_init_model_sealed_when_result_lacks_model` y `aut364_run_agent_phase_emits_sealed_pair_from_init` deben fallar (hoy `usage` sin `model`).

Prohibido mutar `parse_cli_structured_stdout` antes de capturar ese rojo.

### L1 — Captura del literal `system/init.model` (AC-1, AC-2)

Implementar D1–D3 en `parse_cli_structured_stdout` (L229-298). Cambio mínimo: una variable `init_model` en el bucle L258-275 y un fallback tras L292-295. Actualizar el docstring (`{text, usage?, model?, provider?}`; `model` de `result` o `system/init`).

### L2 — Vacunas (AC-1…AC-4)

| Vacuna (`test_kalma2_runtime_aut364.py`) | Oráculo |
|-------------------------------------------|---------|
| `aut364_init_model_sealed_when_result_lacks_model` | NDJSON con forma real (init `model: "Composer 2.5"` + assistant + result con `usage` camelCase sin `model`) → `parse_cli_structured_stdout(...)["model"] == "Composer 2.5"`; tras `normalize_provider_usage` + `seal_verified_llm_attrs(backend="cli", cli_bin="cursor-agent")` → `model == "Composer 2.5"`, `provider == "cursor"`, tokens literales (`input_tokens`, `output_tokens`, `cached_tokens`) y sin `cacheWriteTokens`. |
| `aut364_result_model_wins_over_init` | init `model: "Y"` + result `model: "X"` → `"X"`. |
| `aut364_blank_init_model_is_ignored` | init `model: "   "` (y caso sin clave `model`) → `parsed` sin `model`; sello sin `model`. |
| `aut364_no_init_keeps_lseal_without_model` | solo result sin `model` → sello sin `model`, `provider == "cursor"` (paridad con `test_tokens_without_pair_do_not_copy_local_resolved_model`). |
| `aut364_run_agent_phase_emits_sealed_pair_from_init` | `run_agent_phase` con doc `backend` CLI, `resolved_model: "claude-opus-5-5"`; `run_cli` mockeado devuelve `(True, ndjson_con_init("Composer 2.5"), "")`; efectos laterales (handoff, transcript, stream, `resolve_cli`, `emit`) mockeados; `emit` capturado → `data.usage.model == "Composer 2.5"`, `data.usage.provider == "cursor"`, `data.resolved_model == "claude-opus-5-5"`. Variante sin init → `data.usage` sin `model` y `data.resolved_model == "claude-opus-5-5"` (despacho nunca sellado). |
| `aut364_seal_never_reads_dispatch_model` | `inspect.getsource(seal_verified_llm_attrs)` y de `parse_cli_structured_stdout` no contienen `resolved_model`, `resolve_dispatch_model`, `resolve_phase_model`, `SDDIA_AGENT_RUNTIME_MODEL` ni `llm_provider`. |

Cadena wrapper → peaje → rollup: el tramo Rust ya está cubierto sin cambios por `aut346_s1_seals_literal_model_and_provider` (usage con par → `dto.llm_usage.model/provider`) y `aut346_mixed_provider_model_buckets` (par → bucket `by_provider_model`). Se ejecutan como regresión.

Comandos (Cerbero deniega `python3` en MCP `run_check`: usar `skill:shell-executor`):

```text
python3 SddIA/scripts/tools/test_kalma2_runtime_aut364.py
python3 SddIA/scripts/tools/test_kalma2_runtime_llm_usage.py
python3 SddIA/scripts/tools/test_kalma2_runtime_aut361.py
python3 SddIA/scripts/tools/test_kalma2_runtime_timeout.py
SddIA/target/release/sddia-qa run-cargo-test --json -- -p sddia-aduana --lib aut346
SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut346
SddIA/target/release/sddia-qa run-cargo-test --json -- -p sddia-telemetry-rollup --lib llm_coverage
SddIA/target/release/sddia-qa verify-compiled-capsules --json
```

## Criterios de aceptación

| ID | Criterio | Oráculo mecánico |
|----|----------|------------------|
| **AC-1** | Con stdout `cursor-agent` real (init con `model`, result sin `model`), `data.usage` lleva `model` literal del init **y** `provider: "cursor"`. | `aut364_init_model_sealed_when_result_lacks_model` + `aut364_run_agent_phase_emits_sealed_pair_from_init`. Ola 0 en rojo. |
| **AC-2** | Precedencia: `result.model` > `system/init.model`; blancos ignorados; sin fuente literal → sin `model`. | `aut364_result_model_wins_over_init`, `aut364_blank_init_model_is_ignored`, `aut364_no_init_keeps_lseal_without_model`. |
| **AC-3** | L-SEAL intacto: el id de despacho (`resolved_model`) nunca se sella en `usage.model`; `aut346_s3_does_not_copy_local_resolved_model` sin modificar y verde (aduana + execute-process). | `aut364_seal_never_reads_dispatch_model`, variante sin init de `aut364_run_agent_phase_emits_sealed_pair_from_init`, `sddia-qa … aut346`. |
| **AC-4** | Sin regresión: tests Python llm_usage/aut361/timeout verdes; `llm_coverage` verde; `verify-compiled-capsules` `success: true`, `stale_count: 0`, `missing_count: 0`. | comandos L2. |
| **AC-5** | Radio cerrado: solo `kalma2-agent-runtime-cursor.py`, `test_kalma2_runtime_aut364.py` y `docs/fixes/aut-364/`; 0 B Rust/genoma/`docs/todos/`. | `git_status` vía `git-manager`. |
| **AC-6** (evidencia viva, Argos) | Fases CLI posteriores a la mutación en esta ejecución muestran `runtime_response.data.usage.model` no vacío en `phase_reports.json`. Si el runtime de verificación no es CLI `cursor-agent`, se reporta «no aplicable», no éxito. | `fs_read` `.SddIA/workspaces/bug-fix/89589e2a-…/phase_reports.json`. |

## Fuera de alcance

- Mutar `execution_telemetry_peaje.rs`, `sddia-io`, `sddia-core`, `llm_coverage.rs` o relajar L-SEAL / `aut346_*`.
- Copiar `resolved_model` / `llm_provider` de fase al peaje o al `usage`.
- Normalizar display names de modelo a slugs de registro.
- Backfill retroactivo del ledger histórico (los runs previos siguen sin par).
- Camino SDK (`run_sdk`): sin evidencia de modelo literal; queda igual.
- Semillas Kaizen en `docs/todos/`; editar `{persist}/_agent_handoff.md`.
- Bypass `SDDIA_SKIP_HOOKS` / `SDDIA_LAB_ALLOW_DIRTY` / git crudo.

## Touchpoints (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py` | D1–D3 en `parse_cli_structured_stdout` (+ docstring) |
| `SddIA/scripts/tools/test_kalma2_runtime_aut364.py` | Vacunas `aut364_*` (nuevo) |
| `docs/fixes/aut-364/` | `oracle-red.log` (Ola 0), `oracle-green.log`, `implementation.md`, `execution.md` |

**Conservar:** `--output-format stream-json`, `-f`/`--model` de despacho (AUT-361), alineación `llm_provider` (AUT-362), MOCK sin usage, `invoked_adapter_provider`, tests AUT-169/AUT-346.

## Remisiones

| Ítem | Destino |
|------|---------|
| Semilla | **AUT-364** |
| Sello L-SEAL / peaje | **AUT-346** |
| Captura usage stream-json | **AUT-169** |
| Despacho `--model` | **AUT-361** |
| `llm_provider` ↔ `usage.provider` | **AUT-362** |

## Veredicto Dedalo

`dedalo_verdict: ok` — causa verificada con evidencia viva; blueprint mecanizable (talla S); handoff a Tekton vía `plan.md`.
