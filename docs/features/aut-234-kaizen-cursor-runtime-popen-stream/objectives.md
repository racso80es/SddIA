---

feature_name: aut-234-kaizen-cursor-runtime-popen-stream
created: "2026-12-14"
updated: "2026-12-14"
process: feature
purpose: Objetivos estabilizados — Popen sin deadlock, margen timeout y agent_stream.ndjson (AUT-234)
branch_name: feat/aut-234-kaizen-cursor-runtime-popen-stream
persist_ref: docs/features/aut-234-kaizen-cursor-runtime-popen-stream
document_id: PBI-KAIZEN-CURSOR-RUNTIME-POPEN-STREAM
tracker_ref: AUT-234
related:
  - AUT-169
  - KALMA2-AUD-4b9de6
status: requisitos-estabilizados
phase: mayeuta-stabilization
agents: mayeuta
execution_id: "aut234-lib-integration"
---
# Objetivos — aut-234-kaizen-cursor-runtime-popen-stream

## Misión

Hacer que `kalma2-agent-runtime-cursor.py` invoque subprocesos CLI con **Popen libre de deadlock**, **timeout de pared** (con **margen** respecto al orquestador Rust) y materialización de **`agent_stream.ndjson`**, manteniendo los tests lib de `agent_runtime.rs` verdes **bajo Cerbero**.

Tracker **AUT-234** (`document_id: PBI-KAIZEN-CURSOR-RUNTIME-POPEN-STREAM`).

## Requisito estable (qué)

1. **Anti-deadlock** — drenaje concurrente de `stdout`/`stderr` en spawns Popen de la prótesis que capturan ambos pipes (mínimo `stream_infer_tokens`); prohibido diferir un pipe al post-`wait`.
2. **Timeout de pared + margen** — un único deadline cubre lectura+wait; al expirar, kill y timeout terminal (no soft). Timeout efectivo Rust (`agent_runtime`, default 660 / suelo Ejecución 2400) permanece **estrictamente por encima** del de la prótesis Python (default 600 / mismo suelo), margen ≥ 60 s en defaults no-ejecución.
3. **`agent_stream.ndjson`** — persistir líneas NDJSON del stream (`stream-json` / infer) en el workspace de fase (path exacto = Dedalo); fail-soft si falla la escritura; sin contaminar peaje AUT-169 ni `_agent_handoff.md`.
4. **Verificación** — tests Python de deadlock/timeout/stream + `cargo test -p execute-process --lib agent_runtime` bajo Cerbero/whitelist, sin inventar éxito.

## Alcance

| Incluye | Excluye |
|---------|---------|
| Prótesis `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py` (Popen/stream/timeout/NDJSON) | Rediseño SDK Cursor / chat SQLite |
| Invariante margen timeout con `SddIA/engine/execute-process/src/engine/agent_runtime.rs` | Reabrir captura `llm_usage` AUT-169 |
| Tests Python + lib `agent_runtime` bajo Cerbero | Semillas KM en `docs/todos/` (Cumulo only) |
| Cascada `features-documentation-pattern` | Bypass Cerbero / git raw destructivo |

## Criterios de aceptación

| ID | Criterio | Verificación |
|----|----------|--------------|
| **AC-DEADLOCK** | Hijo con stderr abundante no cuelga la prótesis. | Test Python determinista. |
| **AC-WALL** | Stream/hijo colgado → timeout de pared + kill; error terminal. | Test Python (+ no-regresión Rust timeout). |
| **AC-MARGIN** | Timeout Rust fase > Python fase (margen ≥ 60 s defaults; suelo 2400 alineado). | Assert unitario Rust y/o Python. |
| **AC-NDJSON** | Con salida stream-json, existe `agent_stream.ndjson` con líneas JSON parseables. | Test + artefacto en workspace de lab. |
| **AC-RS-LIB** | `cargo test -p execute-process --lib agent_runtime` verde bajo Cerbero. | Corrida autorizada; sin inventar APTO. |
| **AC-NONREG** | Usage AUT-169, veredicto blocked, evidencia git-manager sin regresión. | Suites existentes. |

## Ley aplicada

- `features-documentation-pattern` — un `.md` por fase; frontmatter YAML obligatorio.
- Git exclusivamente vía `skill:git-manager` (o evidencia nativa equivalente).
- KM / `docs/todos/`: solo `agent:cumulo` o evento `Kaizen_Alert_Required`.
- Jerarquía: Acción → Agente → Skill → Tools.
- Verdad objetiva: no inventar éxito ni fabricar evidencia de tests/Cerbero.
- Materialización piloto solo vía MCP `sddia-workspace-server`.

## Dependencias

- **AUT-169** — stream-json / `data.usage` (no-regresión; no reabrir).
- **KALMA2-AUD-4b9de6** — timeout terminal vs soft-config.
- Rutas: `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py`, `SddIA/scripts/tools/test_kalma2_runtime_timeout.py`, `SddIA/engine/execute-process/src/engine/agent_runtime.rs`.

## Handoff a Dedalo

Consumir este cuerpo + `clarify.md` como `refined_requirements`. Blueprint (`spec.md`, `plan.md`) con oráculos mecánicos previos a mutación productiva; path canónico de `agent_stream.ndjson`; touchpoints mínimos prótesis↔Rust para margen y anti-deadlock.
