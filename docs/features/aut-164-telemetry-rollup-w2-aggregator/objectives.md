---
feature_name: aut-164-telemetry-rollup-w2-aggregator
created: "2026-12-04"
process: feature
branch_name: feat/aut-164-telemetry-rollup-w2-aggregator
persist_ref: docs/features/aut-164-telemetry-rollup-w2-aggregator
document_id: PBI-CORE-TELEMETRY-ROLLUP-W2-AGGREGATOR
tracker_ref: AUT-164
depends_on:
  - AUT-163
related:
  - MAN-30
  - MAN-47
  - AUT-158
  - AUT-159
  - MAN-59
execution_id: "354b4142-9ebc-4ed3-9778-f5c3134d35f3"
refinement: refined
refinement_execution_id: "bdb31185-1815-48bf-bbdd-b4c665e4a5d8"
project_slug: core
wave: ola-2
---

# Objetivos — aut-164-telemetry-rollup-w2-aggregator

## Objetivo

Agregar de forma determinista (0 coste LLM) la telemetría tipada `ProcessExecutionTelemetry` de la Ola 1 para responder: (1) coste/tiempo/fricción de un ítem vía `--tracker-ref`, y (2) distribución de tiempos y fricciones en ventana `--since/--until`. El rollup calibra con datos reales los umbrales de AUT-158 (silencio / hard cap) y AUT-159 (`loop_detected`), sin sustituir la salud por entidad de `radamanto-batch` / `process_telemetry_file`.

## Alcance

1. **Crate librería** `sddia-telemetry-rollup` (Rust) bajo `SddIA/engine/`; alta en `default-members` de `SddIA/Cargo.toml`. Núcleo sin `std::fs`, `std::process`, `SystemTime` ni `Instant` directos.
2. **Puertos DI** — `TelemetrySourcePort`, `RollupOutputPort`, `ClockPort`/`FakeClock` reutilizados de `sddia-process-guard`, `KaizenSignalSinkPort` (+ `FakeKaizenSignalSink`; consumo real Ola 3). Fuente base: ledger `.SddIA/telemetry/executions/` vía `cumulo.paths.json`; adaptador opcional `EventManagerPort`.
3. **Consulta por ítem** (`--tracker-ref`) — corridas totales; `rework_ratio` (fórmula fija en `clarify.md` L-REWORK); fases bloqueadas; `friction_codes[]` con conteo; `llm_usage` separando `provider_reported` / `unavailable` con `coverage` (Filtro A: sin estimar).
4. **Consulta por ventana** (`--since/--until`) — `p50`/`p90` de `duration_ms` por `process_name` y `phase_name`; Pareto de `friction_codes` por `frecuencia × duration_ms_impactada`.
5. **Exposición CLI (vía única)** — subcomando `telemetry-rollup --json` de `sddia-qa` (precedente `merge-thermo-timings`); composition root en el binario. No cápsula JSON I/O v2 aparte; sin alta en `SddIA/tools/index.md`.

## Fuera de alcance

- Eventos de dominio / suscriptores / `docs/audits/` (Ola 3).
- Síntesis causal, LanceDB y watermark `evolution-audit` (MAN-47).
- Cambiar umbrales de AUT-158 / AUT-159.
- Lógica nueva bajo `SddIA/engine/execute-process/src/` (MAN-30).

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| AC-CRATE | Crate registrado; núcleo sin FS/process/reloj embebido. |
| AC-PORTS | DI por constructor; `ClockPort`/`FakeClock` reutilizados; fakes de test. |
| AC-ITEM | CLI `--tracker-ref --json` → JSON estable + exit 0; `rework_ratio` + LLM coverage. |
| AC-WINDOW | CLI `--since/--until --json` → p50/p90 + Pareto; contrato MAN-47 bloque D sin `est_cost_usd` estimado. |
| AC-EMPTY | Ledger vacío → agregados vacíos, no error. |
| AC-DET | Determinismo byte a byte; claves ordenadas. |
| AC-TEST | Suite 100 % in-memory <1 ms/test (percentiles, rework, Pareto, LLM). |
| AC-INDEX | Sin cápsula nueva en `tools/index.md`; `verify-compiled-capsules` sin regresión. |
| AC-ALIGN | 0 LLM; puertos DI; sin tocar `execute-process` (Filtro A / DA-2 / MAN-30). |

## Ley aplicada

- `features-documentation-pattern` — un `.md` por fase con frontmatter YAML mínimo.
- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
- Filtro A / DA-2: cero valores inventados; ledger vía `cumulo.paths.json`; sin estimar `unavailable`.
- MAN-30: crate independiente; cero lógica nueva en `execute-process/src/`.

## Dependencias

- [AUT-163](https://linear.app/oscar-perez/issue/AUT-163) — `ProcessExecutionTelemetry` + ledger executions.
- [AUT-158](https://linear.app/oscar-perez/issue/AUT-158) / [AUT-159](https://linear.app/oscar-perez/issue/AUT-159) — umbrales a calibrar; `ClockPort`/`FakeClock`.
- [MAN-47](https://linear.app/oscar-perez/issue/MAN-47) — consumidor ventana (bloque D).
- [MAN-30](https://linear.app/oscar-perez/issue/MAN-30) — crate fuera de `execute-process`.
- [MAN-59](https://linear.app/oscar-perez/issue/MAN-59) / `SddIA/sddia-io` — disponible; sin cápsula dedicada en esta ola.
- Rutas: `SddIA/Cargo.toml`, `SddIA/core/cumulo.paths.json`, `SddIA/engine/sddia-process-guard/src/ports/clock.rs`, `SddIA/tools/sddia-qa/src/main.rs`, `SddIA/tools/sddia-qa/src/merge_thermo_timings.rs`, `.SddIA/telemetry/executions`.
