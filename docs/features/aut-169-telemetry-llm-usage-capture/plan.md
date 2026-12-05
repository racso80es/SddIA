---
feature_name: aut-169-telemetry-llm-usage-capture
created: "2026-12-05"
process: feature
purpose: Blueprint de ejecución — captura llm_usage real (wrapper stream-json) + peaje suma + LlmUsage v1.1.0 + rollup cached
phases:
  - id: ola0-red-oracles-and-hermetic-baseline
    status: done
  - id: contract-llm-usage-v110-parity
    status: done
  - id: wrapper-stream-json-usage-parse
    status: done
  - id: peaje-multi-phase-sum-and-rollup-cached
    status: done
  - id: tests-gates-close
    status: done
status: done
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

# Plan — aut-169-telemetry-llm-usage-capture (`AUT-169`)

Blueprint alineado a `spec.md` y laudos `L-CAPTURE`..`L-SCOPE`. Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md`.

## Fases declarativas

```yaml
phases:
  - id: ola0_red_oracles
    name: "Ola 0 — baseline hermético y oráculos en rojo"
    status: done
    intent: "Registrar baseline limpio; capturar fallo esperado AC-1..AC-SCHEMA (wrapper sin usage, schema 1.0.0, peaje last-wins, sin tokens_cached_total) en oracle-red.log antes de genoma productivo."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: contract_v110
    name: "Contrato LlmUsage v1.1.0 + parity"
    status: done
    intent: "Extender schema/DTO con cached_tokens/model/provider; bump SCHEMA_VERSION 1.1.0; build_llm_usage_from_provider + alias cache; verify-contracts-parity verde."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: wrapper_capture
    name: "Wrapper — stream-json + parse usage"
    status: done
    intent: "Flags --output-format stream-json; parse_cli_structured_stdout + normalize_provider_usage; emitir data.usage solo con literales; tests fixture con/sin tokens."
    delegates_to: ["agent:tekton"]
  - id: peaje_rollup
    name: "Peaje suma multi-fase + rollup cached"
    status: done
    intent: "provider_usage_from_state suma literales; LlmUsageRollupDto.tokens_cached_total; tests peaje multi-fase + aggregate_llm mixto; cero agregación cards en execute-process."
    delegates_to: ["agent:tekton"]
  - id: tests_gates_close
    name: "Suite AC-4 + gates + cierre documental"
    status: done
    intent: "AC-1..AC-4 + AC-SCHEMA verdes; implementation/execution/validacion; Git skill:git-manager; sin docs/todos desde Tekton/Argos."
    delegates_to: ["agent:tekton", "agent:argos"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0 (Ola 0)** | Baseline hermético (evidencia `skill:git-manager`); stubear/oráculos: ausencia `usage` en wrapper, schema sin v1.1.0 fields, peaje last-wins; capturar rojo en `oracle-red.log` **antes** de cambios productivos. | AC-1..AC-SCHEMA |
| **T1** | Schema + DTO `LlmUsage` v1.1.0 (`cached_tokens`, `model`, `provider`); extender `build_llm_usage_from_provider` (alias + criterio reported); `verify-contracts-parity --json` → `ok: true`; units builder. | AC-SCHEMA, AC-2 (parcial) |
| **T2** | `kalma2-agent-runtime-cursor.py`: `_ensure_structured_output_flags`; `parse_cli_structured_stdout`; `normalize_provider_usage`; cablear `data_ok["usage"]`; tests deterministas stdout con/sin tokens. | AC-1, AC-2, AC-4 (wrapper) |
| **T3** | `provider_usage_from_state` suma multi-fase + atribución model/provider; tests peaje; `tokens_cached_total` en rollup + `aggregate_llm`; regresión `does_not_estimate_unavailable`. | AC-1, AC-3, AC-4 (peaje/rollup) |
| **T4** | Suite completa AC-4; smoke `sddia-qa telemetry-rollup --tracker-ref … --json` sobre fixture; `implementation.md` / `execution.md`; Argos `validacion.md`; Git `skill:git-manager`; sin semillas `docs/todos/`. | AC-1..AC-4, AC-SCHEMA, AC-ALIGN |

## Oráculos por ola

| Momento | Comando / prueba | Expectativa |
|---------|------------------|-----------|
| Ola 0 (rojo) | Ausencia usage wrapper; schema 1.0.0; peaje last-wins; sin `tokens_cached_total` | fallo documentado → `oracle-red.log` |
| Post T1 | `sddia-qa verify-contracts-parity --json`; `cargo test -p sddia-io` (llm_usage*) | `ok: true`; null≠0; cached/model/provider |
| Post T2 | Tests parser wrapper (fixtures stream-json) | con tokens → `usage`; sin → omitido |
| Post T3 | `cargo test -p execute-process` (peaje); `-p sddia-telemetry-rollup` (coverage+cached) | suma multi-fase; mixto sin 0 falso |
| Post T4 | CLI rollup fixture + `validacion.md` | AC-3 JSON con conteos; Argos ok |

## Orden y dependencias

```text
T0 → T1 → T2 → T3 → T4
```

- `T1` (contrato) debe verde antes de sellar peaje/rollup con campos nuevos.
- `T2` (wrapper) puede avanzar en paralelo tras T0 si el shape `data.usage` está fijado en `spec.md`; integrar con T1 antes de demos E2E.
- `T3` depende de DTO v1.1.0 estable.
- `T4` solo tras T2+T3 verdes.
- Prerrequisito: **AUT-165** (cards/rollups reactivos + peaje/ledger) en el árbol.
- AUT-163/164: peaje `/data/usage` + `aggregate_llm` Filtro A — extender, no reescribir.
- AUT-166: related; no bloquea captura.

## Invariantes de ejecución

- Materialización de artefactos del piloto **solo** vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager` (sin bypass raw destructivo).
- KM / `docs/todos/`: solo `agent:cumulo` o evento `Kaizen_Alert_Required`.
- No reabrir `L-CAPTURE`..`L-SCOPE`; Filtro A absoluto (nunca `0` inventado ni heurística por caracteres).
- Oráculo mecánico en rojo en Ola 0 antes de cambios productivos (`KZ-PRM-01`).
- Cero lógica de agregación cards/rollups nueva en `SddIA/engine/execute-process/src/` (MAN-30): solo propagación/suma de literales al DTO peaje.
- Crate canónico rollup: `SddIA/engine/sddia-telemetry-rollup/`; CLI vía `sddia-qa telemetry-rollup`.
- Ledger fail-soft (semántica AUT-163) sin alterar `exit_code` del proceso.
