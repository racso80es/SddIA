---

feature_name: aut-234-kaizen-cursor-runtime-popen-stream
created: "2026-12-14"
purpose: Estabilización de requisitos — Popen sin deadlock, margen timeout y agent_stream.ndjson en kalma2-agent-runtime-cursor (AUT-234)
process: feature
branch_name: feat/aut-234-kaizen-cursor-runtime-popen-stream
persist_ref: docs/features/aut-234-kaizen-cursor-runtime-popen-stream
document_id: PBI-KAIZEN-CURSOR-RUNTIME-POPEN-STREAM
tracker_ref: AUT-234
related:
  - AUT-169
  - KALMA2-AUD-4b9de6
phase: mayeuta-stabilization
agents: mayeuta
status: requisitos-estabilizados
execution_id: "aut234-lib-integration"
---
# Clarificación — aut-234-kaizen-cursor-runtime-popen-stream

Semilla Kaizen AUT-234 (sin PBI file-tracker en `docs/todos/`; tracker Linear `AUT-234`). Este artefacto fija laudos de requisitos; no es blueprint de implementación.

## D0 — Problema

En `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py`, `stream_infer_tokens` spawnea `subprocess.Popen` con `stdout=PIPE` **y** `stderr=PIPE`, drena solo `stdout` línea a línea y lee `stderr` **después** de `wait`. Eso es el patrón clásico de **deadlock por buffer de pipe** cuando el hijo escribe mucho a stderr (o a ambos pipes) mientras el padre bloquea en un único lector.

Además:

1. **Timeout sin cobertura de stream** — el `timeout` de `SDDIA_LLM_CLI_TIMEOUT_SECS` (default 120) se aplica solo a `proc.wait(...)` **tras** agotar el iterador de `stdout`; la fase de lectura no tiene presupuesto de pared. Un stream infinito o colgado no dispara timeout.
2. **Margen orquestador↔prótesis** — Rust (`agent_runtime.rs`) usa `DEFAULT_TIMEOUT_SECS = 660` frente al default Python `600` en AGENT_PHASE (`resolve_timeout_secs`). Ese margen (~60 s) debe **preservarse** para que el padre clasifique `PROVIDER_TIMEOUT` / `agent-runtime-timeout` **después** de que el hijo haya podido reportar timeout terminal (KALMA2-AUD-4b9de6), no al revés.
3. **Observabilidad stream-json** — el wrapper ya fuerza `--output-format stream-json` y parsea NDJSON (`parse_cli_structured_stdout`, AUT-169). Falta un artefacto durable de sesión (`agent_stream.ndjson`) bajo workspace/persist de fase para auditar el stream sin depender solo del buffer en memoria.
4. **Regresión Rust** — los tests `#[cfg(test)]` de `SddIA/engine/execute-process/src/engine/agent_runtime.rs` (`cargo test -p execute-process --lib agent_runtime`) deben permanecer verdes **bajo Cerbero** (shell-executor / aduana de comandos), sin inventar éxito fuera del whitelist.

## D1 — Laudos

| Ref | Pregunta | Laudo |
|-----|----------|-------|
| **L-DEADLOCK** | ¿Qué se considera Popen seguro? | Todo `Popen`/`Command` de la prótesis que capture **ambos** pipes debe drenar `stdout` y `stderr` **concurrentemente** (hilos lectores, `communicate` con timeout de pared, o volcado a fichero/DEVNULL) de modo que **ningún** pipe llene el buffer del SO mientras el padre espera. Prohibido el patrón actual: leer solo un pipe y diferir el otro al post-`wait`. |
| **L-SCOPE-PY** | ¿Dónde aplica el fix de deadlock? | Obligatorio en `stream_infer_tokens` (CHAT_STREAM / infer CLI). Si Dedalo detecta el mismo anti-patrón en otros `Popen`/`run` de la prótesis con ambos PIPE y consumo asimétrico, el mismo invariante aplica; no expandir a spawns que ya usan `subprocess.run`+`communicate` implícito salvo regresión demostrada. |
| **L-TIMEOUT-WALL** | ¿Cómo se aplica el timeout al stream? | Presupuesto de **pared** desde el spawn: lectura de pipes + `wait` comparten un único deadline. Al expirar: kill del grupo/proceso, captura parcial de lo ya drenado, señalización explícita de timeout (sin reclasificar a soft-config). |
| **L-MARGIN** | ¿Qué es el «margen timeout»? | Invariante de sistema: timeout efectivo del orquestador Rust (`agent_runtime` / env `SDDIA_AGENT_RUNTIME_TIMEOUT_SECS*`) debe quedar **estrictamente por encima** del timeout de la prótesis Python en la misma fase (margen ≥ 60 s en defaults actuales 660 vs 600; suelo Ejecución 2400 alineado en ambos). Prohibido bajar el default Rust a ≤ default Python o subir Python por encima del padre sin ajustar el margen. |
| **L-STREAM-FILE** | ¿Qué es `agent_stream.ndjson`? | Durante AGENT_PHASE (CLI headless con `stream-json`) y/o infer stream, materializar líneas NDJSON crudas en `agent_stream.ndjson` bajo `workspace_path` de la fase (o, si hay `persist_ref` y Dedalo lo homologa, bajo ese árbol **sin** contaminar `_agent_handoff.md`). El fichero es evidencia de stream / debug; el parseo canónico de texto+usage sigue en `parse_cli_structured_stdout` / peaje AUT-169. Fallo de escritura = fail-soft (log); no tumba la fase por I/O del stream file. |
| **L-COMPAT-169** | ¿Relación con AUT-169? | No reabrir captura `data.usage` / Filtro A. Este PBI asegura drenaje seguro + artefacto NDJSON; el peaje de usage permanece tal cual. |
| **L-TESTS-RS** | ¿Qué prueba el lado Rust? | Suite lib de `agent_runtime` (timeouts, wait_child, margen/suelo Ejecución, kill de grupo, no-regresión stdin budget) verde vía `cargo test -p execute-process --lib agent_runtime` (o filtro equivalente del crate). Ejecución de verificación **bajo Cerbero** / shell-executor whitelist — sin bypass raw ni inventar APTO. |
| **L-TESTS-PY** | ¿Qué prueba el lado Python? | Tests deterministas de la prótesis: (a) hijo que satura stderr mientras escribe stdout → padre termina sin deadlock en presupuesto; (b) stream que no cierra → timeout de pared; (c) existencia/append de `agent_stream.ndjson` con líneas NDJSON válidas cuando hay stream. Extender `test_kalma2_runtime_timeout.py` u homólogo bajo `SddIA/scripts/tools/`. |
| **L-CERBERO** | ¿Qué implica «bajo Cerbero»? | La aduana de verificación (Argos/Cerbero) no acepta evidencia de tests inventada ni comandos fuera de whitelist. El CA de tests Rust se declara APTO solo con corrida real permitida por Cerbero/`run_check`/`sddia-qa`; si el harness no puede materializar, el check permanece NO_APTO y se reporta — **L-TRUTH**. |
| **L-TRUTH** | ¿Se inventa éxito? | No. Sin stdout/artefacto de test o sin materialización de `agent_stream.ndjson` cuando el escenario lo exige, no hay APTO. |
| **L-SCOPE-OUT** | ¿Fuera? | Rediseño SDK `cursor_sdk`; mutar peaje/rollup AUT-169; cambiar semántica soft-config vs timeout terminal; genoma de agentes; semillas KM en `docs/todos/` (solo Cumulo / `Kaizen_Alert_Required`). |

## D2 — Criterios observables

| ID | Criterio |
|----|----------|
| **AC-DEADLOCK** | Escenario hijo con stderr abundante + stdout activo: prótesis termina dentro del presupuesto sin hang; pipes drenados. |
| **AC-WALL** | Stream que no cierra / hijo colgado: timeout de pared; proceso hijo no queda zombie; error de timeout terminal (no soft). |
| **AC-MARGIN** | Defaults/alineación: timeout Rust fase > timeout Python fase (margen ≥ 60 s en no-ejecución; suelo Ejecución 2400 coherente). Test o assert documental+unitario. |
| **AC-NDJSON** | Tras fase CLI stream-json (o infer stream), existe `agent_stream.ndjson` con ≥1 línea JSON parseable cuando hubo salida estructurada. |
| **AC-RS-LIB** | `cargo test -p execute-process --lib agent_runtime` verde bajo Cerbero / camino de verificación autorizado. |
| **AC-PY** | Suite Python de timeout/deadlock/stream verde. |
| **AC-NONREG** | AUT-169 / parse usage / veredicto blocked / evidencia git-manager: sin regresión. |

## D3 — Fuera de alcance

- Reabrir captura/propagación `llm_usage` (AUT-169) salvo no-regresión.
- Cambiar taxonomía soft-config / DNS transient / veredicto barrier.
- Forjar semillas bajo `docs/todos/` desde Mayeuta/Tekton/Argos.
- Bypass Cerbero o evidencia git raw destructiva.

## D4 — Dependencias / evidencia verificada

| Hecho | Evidencia |
|-------|-----------|
| Popen stdout+stderr PIPE, drain solo stdout | `kalma2-agent-runtime-cursor.py` `stream_infer_tokens` (~L1736–1759) |
| Timeout solo en `wait` post-stream | mismo bloque `proc.wait(timeout=…)` |
| Margen Rust 660 vs Python 600 | `agent_runtime.rs` `DEFAULT_TIMEOUT_SECS=660`; Python `resolve_timeout_secs` default 600 |
| stream-json + parse NDJSON | `_ensure_structured_output_flags`; `parse_cli_structured_stdout` |
| Tests timeout/lib existentes | `test_kalma2_runtime_timeout.py`; `agent_runtime.rs` `mod tests` |
| Related | AUT-169 usage capture; KALMA2-AUD-4b9de6 timeout terminal |

## D5 — Handoff Dedalo

1. Diseñar touchpoint mínimo en la prótesis (drenaje concurrente + deadline de pared + escritura `agent_stream.ndjson`).
2. Homologar path exacto del NDJSON (`workspace_path` vs `persist_ref`) sin tocar handoff machine.
3. Asegurar invariante de margen timeout Rust↔Python en tests lib/Python.
4. Definir oráculos mecánicos (rojo→verde) antes de mutar productivo; verificación bajo Cerbero.
