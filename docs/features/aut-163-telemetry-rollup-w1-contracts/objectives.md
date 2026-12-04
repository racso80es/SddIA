---
feature_name: aut-163-telemetry-rollup-w1-contracts
created: "2026-12-04"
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
refinement: refined
refinement_execution_id: "dae45574-0cca-43e4-93b5-f7db1e47fd60"
project_slug: core
wave: ola-1
---

# Objetivos — aut-163-telemetry-rollup-w1-contracts

## Objetivo

Convertir la telemetría de fin de ejecución que `execute-process` ya emite (`Raw_Execution_Finished` en `eda://telemetry/`) en el contrato tipado `ProcessExecutionTelemetry` — agnóstico de dominio y fiel a Filtro A (cero valores inventados) — como fuente única para el agregador determinista (Ola 2), la explotación reactiva (Ola 3) y el bloque D de MAN-47.

## Alcance

1. **Contrato** `ProcessExecutionTelemetry` en `SddIA/contracts/sddia.process.execution-telemetry.schema.json` (Draft 2020-12, `x-sddia`; paridad `verify-contracts-parity`): `event_id`, `execution_id`, `correlation_id` / `tracker_ref` nullables, `process_name`, timestamps, `duration_ms`, `exit_code`, `status`, `phases[]` (`PhaseTelemetry`), `friction_codes[]`, `llm_usage`.
2. **`LlmUsage` nullable (Filtro A)** — `{ input_tokens, output_tokens, total_tokens, cost_usd }` como `Option` + `source: "provider_reported" | "unavailable"`. Sin usage → `unavailable` + `null` (nunca `0`); prohibido estimar.
3. **Enum cerrado `FrictionCode`** con mapeo determinista desde códigos libres actuales (incl. fracturas AUT-158/AUT-159) y `UNCLASSIFIED` conservando `raw_code`.
4. **Transporte sin duplicar emisión** — `Raw_Execution_Finished` → v1.2.0 con bloque opcional `execution_telemetry`; suscriptores `radamanto-batch` y `telemetry-compliance-audit` siguen compatibles.
5. **Ledger efímero (DA-2)** — clave `paths.telemetryRoot` en `cumulo.paths.json`; persistencia atómica fail-soft bajo `.SddIA/telemetry/executions/<YYYY-MM-DD>/<execution_id>.json` sin alterar `exitCode`.
6. **Captura de tokens reales** — mapear `usage` de `antigravity-cli-executor` y `thermodynamic_cost` de cápsulas a `LlmUsage` solo cuando el proveedor informe.

## Fuera de alcance

- Agregación / percentiles / CLI (Ola 2).
- Eventos de dominio `Session_Closed` / `Kaizen_Friction_Cluster_Detected` (Ola 3).
- Reescritura de `radamanto-batch` / `telemetry-compliance-audit` más allá de tolerar el campo opcional.
- Proceso `evolution-audit` de MAN-47.

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| AC-SCHEMA | Schema `sddia.process.execution-telemetry.schema.json` con `x-sddia` y paridad `verify-contracts-parity` en verde. |
| AC-EMIT | Ejecuciones no exentas emiten `Raw_Execution_Finished` v1.2.0 con `execution_telemetry` válido (incl. `tracker_ref` / `correlation_id` si existen). |
| AC-LLM-NULL | Sin usage → `source: unavailable` + tokens `null`; con usage → `provider_reported` literal. |
| AC-FRICTION | Mapeo determinista de códigos libres → `FrictionCode`; desconocido → `UNCLASSIFIED` + `raw_code`. |
| AC-PHASES | `phases[]` refleja `stopped_after` y `blocked` según `phase_reports`. |
| AC-LEDGER | Ledger atómico fail-soft; fallo I/O no altera `exitCode`. |
| AC-COMPAT | `radamanto-batch` y `telemetry-compliance-audit` verdes con payload v1.2.0. |
| AC-GATES | `gate-entity-no-anemia` `violation_count: 0`; `audit-eda-coverage --scan` `orphan_count: 0`. |

## Ley aplicada

- `features-documentation-pattern` — un `.md` por fase con frontmatter YAML mínimo.
- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
- Filtro A / DA-2: cero valores inventados; ledger fail-soft; rutas vía `cumulo.paths.json`.
- MAN-30: punto mínimo de emisión en `thermodynamic.rs`; DTOs sin reloj/FS/bus.
- Emisión exclusiva `eda://telemetry/` (prohibido `eda://domain/` para este peaje).

## Dependencias

- [AUT-158](https://linear.app/oscar-perez/issue/AUT-158) — `sddia-process-guard` + códigos de fractura + contratos heartbeat/fractured.
- [AUT-159](https://linear.app/oscar-perez/issue/AUT-159) — `loop_detected` / `LoopFingerprint` → `PROCESS_FRACTURED_LOOP`.
- [MAN-47](https://linear.app/oscar-perez/issue/MAN-47) — consumidor previsto (bloque D).
- [MAN-30](https://linear.app/oscar-perez/issue/MAN-30) — adelgazamiento de `execute-process`.
- [MAN-27](https://linear.app/oscar-perez/issue/MAN-27) — antecedente de spike de fricción.
- Rutas: `SddIA/contracts`, `SddIA/engine/execute-process/src`, `SddIA/events/telemetry/raw-execution-finished.md`, `SddIA/core/cumulo.paths.json`, `.SddIA/telemetry`.
