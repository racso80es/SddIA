---
feature_name: aut-163-telemetry-rollup-w1-contracts
created: "2026-12-04"
purpose: Estabilización de requisitos — contrato ProcessExecutionTelemetry y peaje tipado (AUT-163 / Ola 1)
process: feature
branch_name: feat/aut-163-telemetry-rollup-w1-contracts
persist_ref: docs/features/aut-163-telemetry-rollup-w1-contracts
document_id: PBI-CORE-TELEMETRY-ROLLUP-W1-CONTRACTS
tracker_ref: AUT-163
depends_on:
  - AUT-158
  - AUT-159
related:
  - MAN-30
  - MAN-47
  - MAN-27
execution_id: "0af9e8c9-a5d6-4da3-a88b-abd495536d26"
refinement_execution_id: "dae45574-0cca-43e4-93b5-f7db1e47fd60"
phase: mayeuta-stabilization
agents: mayeuta
---

# Clarificación — aut-163-telemetry-rollup-w1-contracts

Semilla `PBI-CORE-TELEMETRY-ROLLUP-W1-CONTRACTS` (AUT-163), refinada 2026-12-04. Este artefacto fija laudos de requisitos; no es blueprint de implementación.

## D0 — Problema

`execute-process` ya emite `Raw_Execution_Finished` en `eda://telemetry/` (verificado en `origin/main` @ `df9ecdab`, `thermodynamic.rs`) y, en paralelo, `Process_Execution_Completed`. El recibo cognitivo actual (`telemetry_receipt.rs`: `map_thermodynamic_cost` / `merge_for_peaje`) aplica `unwrap_or(0)` sobre tokens y marca `cognitive-degraded` cuando la suma es 0 — un 0 sintético es indistinguible de un 0 real (violación Filtro A). No existe aún `SddIA/contracts/sddia.process.execution-telemetry.schema.json` (sí heartbeat/fractured de AUT-158 y loop-fingerprint de AUT-159). El agregador determinista (Ola 2), la explotación reactiva (Ola 3) y el bloque D de MAN-47 necesitan una fuente única tipada, agnóstica de dominio.

## D1 — Laudos

| Ref | Pregunta | Laudo |
|-----|----------|-------|
| **L-CONTRACT** | ¿Qué contrato tipado es SSOT de fin de ejecución? | `ProcessExecutionTelemetry` en `SddIA/contracts/sddia.process.execution-telemetry.schema.json` (JSON Schema Draft 2020-12, cabecera `x-sddia`; paridad `sddia-qa verify-contracts-parity`). Campos: `event_id`, `execution_id`, `correlation_id` (nullable), `tracker_ref` (nullable, misma regla que `resolve_tracker_ref` en `llm_interaction_audit.rs`), `process_name`, `started_at_utc`, `finished_at_utc`, `duration_ms`, `exit_code`; `status` ∈ `completed` \| `stopped_after` \| `blocked` \| `failed`; `phases[]` (`PhaseTelemetry`); `friction_codes[]`; `llm_usage` (`LlmUsage`). |
| **L-STATUS** | ¿Cómo se deriva `status` / `phases[]`? | Derivación **única** desde `phase_reports` vía agregador de `phase_terminal` (sin lógica paralela). `stop_after` → fase/global `stopped_after`; fase bloqueada → `blocked`; fallo causal → `failed`; cierre limpio → `completed`. `PhaseTelemetry`: `phase_name`, `status`, timestamps, `duration_ms`, `reason`, `friction_code`. |
| **L-LLM** | ¿Cómo se representan tokens/coste (Filtro A)? | `LlmUsage` estrictamente nullable: `{ input_tokens, output_tokens, total_tokens, cost_usd }` como `Option` + `source: "provider_reported" \| "unavailable"`. Prohibido estimar. Sin usage del proveedor → `source: "unavailable"` y campos `null` (nunca `0`). Con usage literal → `provider_reported`. El legado `unwrap_or(0)` / `cognitive-degraded` de `telemetry_receipt` **no** alimenta este contrato. |
| **L-FRICTION** | ¿Cómo se normalizan códigos libres? | Enum cerrado `FrictionCode` con mapeo determinista: `qa_attestation_required` → `QA_ATTESTATION_REQUIRED`; `INPUT_VALIDATION` → `INPUT_VALIDATION_MISSING`; `validacion_unreadable` → `YAML_FRONTMATTER_INVALID`; `apto_coherence_execution_blocked` → `APTO_COHERENCE_OPEN_PHASES`; `gate_entity_no_anemia` → `ENTITY_ANEMIA_VIOLATION`; `process_stalled` → `PROCESS_FRACTURED_STALLED`; `hard_cap_exceeded` → `PROCESS_FRACTURED_HARD_CAP`; `loop_detected` → `PROCESS_FRACTURED_LOOP`; más `HEADLESS_SHELL_DENIED`, `COSMETIC_MD_DIRTY`, `EVOL_MATERIAL_UNREGISTERED`, `KA_TOR_01_DRIFT`. Desconocido → `UNCLASSIFIED` conservando `raw_code` literal. Códigos de fractura viven en `sddia-process-guard` (`stall.rs` / `hard_cap.rs`, AUT-158); `loop_detected` llega con AUT-159. |
| **L-TRANSPORT** | ¿Se duplica la emisión? | No. `Raw_Execution_Finished` pasa a **v1.2.0** con bloque opcional `execution_telemetry` (`SddIA/events/telemetry/raw-execution-finished.md`). Suscriptores `radamanto-batch` y `telemetry-compliance-audit` (`event-telemetry-subscriptions.json`) permanecen compatibles (toleran el campo opcional; sin reescritura funcional). Emisión exclusiva en `eda://telemetry/`; prohibido `eda://domain/`. |
| **L-LEDGER** | ¿Dónde persiste el DTO efímero (DA-2)? | Clave en `SddIA/core/cumulo.paths.json` (p. ej. `paths.telemetryRoot: .SddIA/telemetry/`). Persistencia atómica fail-soft `.SddIA/telemetry/executions/<YYYY-MM-DD>/<execution_id>.json` (`THERMODYNAMIC-TOLL-EMERGENCY`); fallo de I/O **no** altera `exitCode`. Rutas solo vía cumulo; sin paths hardcodeados. |
| **L-CAPTURE** | ¿De dónde salen tokens reales? | Mapear `usage` de `antigravity-cli-executor` y `thermodynamic_cost` de cápsulas a `LlmUsage` con `source: "provider_reported"` **solo** cuando el proveedor informe valores. Ausencia → `unavailable` + `null`. |
| **L-EMIT** | ¿Dónde se ensambla/emite (MAN-30)? | Punto mínimo en `thermodynamic.rs` (`run`, no exento: `is_exempt = false`): ensambla DTO + builder puro. DTOs en crate de contratos **sin** reloj/FS/bus. `Process_Execution_Completed` sigue en paralelo; no es sustituto del contrato tipado. |
| **L-SCOPE** | ¿Qué queda fuera de Ola 1? | Agregación/percentiles/CLI (Ola 2); eventos de dominio `Session_Closed` / `Kaizen_Friction_Cluster_Detected` (Ola 3); reescritura de `radamanto-batch` / `telemetry-compliance-audit` más allá de tolerar el campo opcional; proceso `evolution-audit` de MAN-47. |

## D2 — Criterios observables

| ID | Criterio |
|----|----------|
| AC-SCHEMA | Existe `SddIA/contracts/sddia.process.execution-telemetry.schema.json` con `x-sddia` válido y `sddia-qa verify-contracts-parity` en verde. |
| AC-EMIT | Toda ejecución no exenta emite `Raw_Execution_Finished` v1.2.0 con `execution_telemetry` válido contra el schema, incluyendo `tracker_ref` y `correlation_id` cuando existan en inputs. |
| AC-LLM-NULL | Sin `usage` del proveedor → `llm_usage.source == "unavailable"` y tokens `null` (nunca `0`); con `usage` → `provider_reported` con valores literales. |
| AC-FRICTION | Cada código libre listado en L-FRICTION mapea al `FrictionCode` esperado; desconocido → `UNCLASSIFIED` con `raw_code` intacto. |
| AC-PHASES | `phases[]` refleja `stop_after` como `status: stopped_after` y fase bloqueada como `blocked`. |
| AC-LEDGER | `.SddIA/telemetry/executions/<fecha>/<execution_id>.json` se escribe atómicamente; fallo de I/O no altera el `exitCode`. |
| AC-COMPAT | `radamanto-batch` y `telemetry-compliance-audit` siguen en verde con payload v1.2.0. |
| AC-GATES | `gate-entity-no-anemia` con `violation_count: 0` y `audit-eda-coverage --scan` con `orphan_count: 0`. |

## D3 — Fuera de alcance

- Agregación, percentiles y CLI de explotación (Ola 2).
- Eventos de dominio `Session_Closed` / `Kaizen_Friction_Cluster_Detected` (Ola 3).
- Reescritura funcional de `radamanto-batch` / `telemetry-compliance-audit` (solo tolerancia al campo opcional).
- Proceso `evolution-audit` / bloque D de MAN-47 como consumidor implementado en esta ola.
- Emisión a `eda://domain/` del peaje tipado.

## D4 — Dependencias

- **AUT-158** — `sddia-process-guard` y códigos `process_stalled` / `hard_cap_exceeded` (fusionado; contratos heartbeat/fractured en `SddIA/contracts/`).
- **AUT-159** — código `loop_detected` y contrato `LoopFingerprint` (en vuelo; mapeo a `PROCESS_FRACTURED_LOOP`).
- **MAN-47** — consumidor previsto (bloque D) que leerá este contrato en lugar de re-parsear `telemetry_receipt`.
- **MAN-30** — adelgazamiento: punto mínimo de emisión + DTOs fuera del motor.
- **MAN-27** — antecedente (spike de fricción vía `maybe_record_friction_on_failure`).

## D5 — Evidencia verificada (Estabilización)

| Hecho | Evidencia |
|-------|-----------|
| Sin schema execution-telemetry | `SddIA/contracts/` lista heartbeat, fractured, loop-fingerprint; **no** `sddia.process.execution-telemetry.schema.json`. |
| `unwrap_or(0)` + degraded | `telemetry_receipt.rs` (`map_thermodynamic_cost` / `merge_for_peaje`). |
| Evento peaje v1.1.0 | `SddIA/events/telemetry/raw-execution-finished.md` (`version: "1.1.0"`; sin `execution_telemetry`). |
| Sin `telemetryRoot` | `cumulo.paths.json` `paths` no declara aún `telemetryRoot`. |
| Agregador de fases | `phase_terminal.rs` (`aggregate_execution_terminal`; status `failed`/`blocked`). |
