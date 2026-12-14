---

feature_name: aut-234-kaizen-cursor-runtime-popen-stream
created: "2026-12-14"
updated: "2026-12-14"
process: feature
purpose: Blueprint de ejecución — Popen anti-deadlock + pared/margen timeout + agent_stream.ndjson (AUT-234)
phases:
  - id: ola0-red-oracles
    status: forged
  - id: prosthesis-drain-wall-ndjson
    status: forged
  - id: rust-margin-assert-nonreg
    status: forged
  - id: tests-cerbero-close
    status: forged
status: execution-complete
branch_name: feat/aut-234-kaizen-cursor-runtime-popen-stream
persist_ref: docs/features/aut-234-kaizen-cursor-runtime-popen-stream
tracker_ref: AUT-234
document_id: PBI-KAIZEN-CURSOR-RUNTIME-POPEN-STREAM
depends_on:
  - AUT-169
related:
  - AUT-169
  - KALMA2-AUD-4b9de6
agent: dedalo
phase: diseno-blueprint
norm_ref: features-documentation-pattern
execution_id: "aut234-lib-integration"
---
# Plan — aut-234-kaizen-cursor-runtime-popen-stream (`AUT-234`)

Blueprint alineado a `spec.md` y laudos `L-DEADLOCK`..`L-SCOPE-OUT`. Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md`.

## Fases declarativas

```yaml
phases:
  - id: ola0_red_oracles
    name: "Ola 0 — oráculos en rojo + baseline Cerbero"
    status: pending
    intent: "Registrar patrón post-wait stderr, ausencia agent_stream.ndjson y tests PY-D1/W1/N1 aún rojos/ausentes en oracle-red.log antes de mutar productivo; baseline lib agent_runtime solo si Cerbero/run_check lo permite (L-TRUTH)."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: prosthesis_drain_wall_ndjson
    name: "Prótesis — drain concurrente + pared + NDJSON"
    status: pending
    intent: "Implementar drain_popen_with_wall; rewire stream_infer_tokens; resolve/append agent_stream.ndjson (path canónico spec §3); cablear run_agent_phase; tests Python deadlock/timeout/stream/margen."
    delegates_to: ["agent:tekton"]
  - id: rust_margin_assert_nonreg
    name: "Rust — assert margen + no-regresión lib"
    status: pending
    intent: "Añadir test(s) DEFAULT_TIMEOUT_SECS≥660 margen vs 600 y suelo 2400; no bajar defaults; preservar timeout_kills_hanging_command / floor / prop env."
    delegates_to: ["agent:tekton"]
  - id: tests_cerbero_close
    name: "Suites AC + Cerbero + cierre documental"
    status: pending
    intent: "AC-DEADLOCK..AC-NONREG verdes con evidencia real; cargo test -p execute-process --lib agent_runtime bajo Cerbero; implementation/execution/validacion; Git skill:git-manager; sin docs/todos desde Tekton/Argos."
    delegates_to: ["agent:tekton", "agent:argos"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0 (Ola 0)** | Baseline hermético (evidencia `skill:git-manager` si aplica); capturar rojo: anti-patrón `stream_infer_tokens`, sin writer NDJSON, tests nuevos ausentes/fallando; opcional baseline `cargo test -p execute-process --lib agent_runtime` **solo** vía Cerbero/`run_check`. Escribir `oracle-red.log`. | AC-* (rojo documentado) |
| **T1** | `kalma2-agent-runtime-cursor.py`: `drain_popen_with_wall`; rewire `stream_infer_tokens` (pared+kill); `resolve_agent_stream_path` + `append_agent_stream_lines`; materializar en `run_agent_phase` (y callback infer si hay path). | AC-DEADLOCK, AC-WALL, AC-NDJSON |
| **T2** | Extender `test_kalma2_runtime_timeout.py` (u homólogo): PY-D1, PY-W1, PY-N1, PY-M1; no-regresión soft/blocked/timeout terminal. | AC-DEADLOCK, AC-WALL, AC-NDJSON, AC-MARGIN, AC-PY, AC-NONREG |
| **T3** | `agent_runtime.rs` tests: RS-M1 margen; regresión RS-T1; **sin** cambiar `DEFAULT_TIMEOUT_SECS`/`MIN_EXECUTION_TIMEOUT_SECS` salvo bug de alineación demostrado (entonces preservar margen ≥60 s). | AC-MARGIN, AC-RS-LIB |
| **T4** | Corrida Cerbero: Python suite + `cargo test -p execute-process --lib agent_runtime`; `implementation.md` / `execution.md`; Argos `validacion.md`; Git `skill:git-manager`; cero semillas `docs/todos/`. | AC-RS-LIB, AC-PY, AC-NONREG, all |

## Oráculos por ola

| Momento | Comando / prueba | Expectativa |
|---------|------------------|-----------|
| Ola 0 (rojo) | Inspección `stream_infer_tokens`; ausencia `agent_stream.ndjson` writer; tests nuevos | fallo/ausencia → `oracle-red.log` |
| Post T1 | Lab manual o unit con mock Popen | drain concurrente; timeout de pared; path NDJSON resuelve |
| Post T2 | `python3 SddIA/scripts/tools/test_kalma2_runtime_timeout.py` | PY-D1/W1/N1/M1 + legacy verdes |
| Post T3 | `cargo test -p execute-process --lib agent_runtime` | RS-M1 + legacy timeout/floor verdes |
| Post T4 | Misma corrida **bajo Cerbero** + `validacion.md` | APTO solo con evidencia real (`L-TRUTH`) |

## Orden y dependencias

```text
T0 → T1 → T2 → T3 → T4
```

- `T1` y `T3` pueden paralelizarse tras T0 si no comparten ficheros; integrar antes de T4.
- `T2` debe cubrir el contrato de `drain_popen_with_wall` y el path NDJSON de `spec.md` §3.
- `T4` solo tras T2+T3 verdes en local autorizado; Cerbero es la puerta de APTO Rust lib.
- Prerrequisito árbol: **AUT-169** (stream-json / `data.usage`) estable — no reabrir.
- KALMA2-AUD-4b9de6: timeout terminal vs soft — preservar.

## Path canónico NDJSON (recordatorio Tekton)

1. `{workspace_path}/agent_stream.ndjson` si `workspace_path` presente.
2. Else `{persist_dir}/agent_stream.ndjson` si `persist_ref` presente.
3. Else skip fail-soft.

Nunca `_agent_handoff.md`. Fail-soft en I/O.

## Invariantes de ejecución

- Materialización de artefactos del piloto **solo** vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager` (sin bypass raw destructivo).
- KM / `docs/todos/`: solo `agent:cumulo` o evento `Kaizen_Alert_Required`.
- No reabrir `L-DEADLOCK`..`L-SCOPE-OUT`; no reabrir peaje AUT-169.
- Oráculo mecánico en rojo en Ola 0 antes de cambios productivos (`KZ-PRM-01`).
- Verdad objetiva: sin stdout/artefacto de test Cerbero → check NO_APTO; no inventar éxito.
- Margen: Rust default 660 estrictamente por encima de Python 600 (≥60 s); suelo Ejecución 2400 alineado.
