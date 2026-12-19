---
feature_name: configuracion-saneada
created: "2026-12-19"
updated: "2026-12-19"
process: feature
purpose: Estabilización de requisitos — Configuración Saneada (matriz write_only / forbidden / readable_mutable) en sddia-qa / Core sin exponer secretos ni rutas absolutas DA-2
branch_name: feat/configuracion-saneada
persist_ref: docs/features/configuracion-saneada
pbi_ref: AUT-293
tracker_ref: AUT-293
tracker_channel: ".SddIA/state/tracker-outbound/AUT-293.jsonl"
refinement_execution_id: "2dc88a8c-ec8b-4218-8b47-939f5b8d2008"
execution_id: "4351a3a4-6f8c-469d-b141-7554bdad96fc"
phase: mayeuta-stabilization
status: clarificado
mayeuta_verdict: ok
norm_ref: features-documentation-pattern
---

# Clarificación — configuracion-saneada (AUT-293)

Transcript Mayeuta (2026-12-19). Fase **Estabilización de Requisitos** del proceso `feature`.
Semilla: refine-item `2dc88a8c-ec8b-4218-8b47-939f5b8d2008` (`verdict: refined`, `open_questions: []`).
Canal tracker: **AUT-293** (provider Linear; sin copia nueva bajo `docs/todos/`).

## D0 — Semilla y canal

| Hecho | Laudo |
|-------|-------|
| Tracker `pbi_ref` | **AUT-293** — canal `.SddIA/state/tracker-outbound/AUT-293.jsonl` (`refine-item` → `feature` / `lifecycle-phase-action`, 2026-12-19). |
| Título estabilizado | **Backend Ola 2 — Configuración Saneada: matriz write_only / forbidden / readable_mutable**. |
| Refine | `item.refined.md` en workspace refine-item citado; `effort_est: M`, `value_class: CAPACIDAD`, `depends_on: []`. |
| Stub previo | `objectives.md` de workspace-init (misión placeholder) — **reemplazado** en esta fase por requisito termodinámico. |
| `execution_id` feature | **4351a3a4-6f8c-469d-b141-7554bdad96fc** / rama `feat/configuracion-saneada`. |

## D1 — Misión del qué

| Pregunta | Decisión |
|----------|----------|
| ¿Qué se entrega? | Primitiva JSON determinista en `sddia-qa` / Core de **Configuración Saneada**. |
| ¿Para qué? | Consultar configuración operativa (perfiles runtime + estado booleano de credenciales IA) **sin** exponer `.env` crudo, secretos ni rutas absolutas de host (**DA-2**). |
| ¿Modo de fallo? | Fail-closed: clave desconocida ≡ `forbidden`; lectura/escritura sobre `forbidden` → `success: false`, `exitCode != 0`, código tipado. |

## D2 — Matriz SSOT (clasificación de claves)

| Clase | Semántica | Claves canónicas |
|-------|-----------|------------------|
| **write_only** | Nunca se devuelve el valor; en lectura solo `{"configured": true\|false, "source": "env\|vault\|none"}` | `GEMINI_API_KEY`, `CURSOR_API_KEY`, `CURSOR_AUTH_TOKEN`, `GROK_BUILD_API_KEY`, `OPENAI_API_KEY`, `ANTHROPIC_API_KEY` |
| **forbidden** | Bloqueadas en lectura y escritura | `SDDIA_AGY_ALLOW_SKIP_PERMISSIONS`, prefijo `SDDIA_LAB_*`, `SDDIA_AGENT_RUNTIME_COMMAND`, `SDDIA_AGENT_RUNTIME_CLI`, `SDDIA_LLM_CLI_COMMAND`, `SDDIA_LLM_INFER_COMMAND`, `SDDIA_LLM_CHAT_COMMAND`, `SDDIA_CURSOR_VSCDB`, `SDDIA_CURSOR_SQLITE_WRITE` |
| **readable_mutable** | Valores no secretos sanitizados (anti DA-2) | Runtime/oráculos vía `cumulo.paths.json` (`instance.llm_runtime_local`, `instance.llm_registry`); `SDDIA_LLM_ACTIVE_PROVIDER`, `SDDIA_GEMINI_THINKING_LEVEL`, `SDDIA_GEMINI_HTTP_TIMEOUT_SECS`, `SDDIA_AGENT_RUNTIME_TIMEOUT_SECS` |

**L-DEFAULT:** toda clave no listada en la matriz se trata como **forbidden**.

## D3 — Primitiva y carga de entorno

| ID | Decisión |
|----|----------|
| **L-LOADER** | Reutilizar `execute_process::core::env::load_hierarchical_env_merged` **o** lectura pura de `.dev/.env` / `.SddIA/.dev/.env` sin mutar `std::env` del proceso y sin `source`. |
| **L-PATHS** | Anclar rutas `env_hierarchy`, `instance.llm_registry`, `instance.llm_runtime_local` a `SddIA/core/cumulo.paths.json`. |
| **L-NOSHELL** | Prohibido invocar `sh`/`bash` o `source` sobre bóvedas. |
| **L-GATES** | Mantener verdes `gate_no_env_bypass` y `gate_env_dotenv_shell_hazard`; **prohibido** añadir excepciones a `LEGACY_SKIP_PENDING_DI`. |
| **L-DA2** | Salida JSON completa debe pasar `repo_baseline_status::json_has_absolute_host_paths(...) == false`. |

## D4 — Proyección F5 (capabilities)

| ID | Decisión |
|----|----------|
| **L-F5** | Registrar el subcomando en `SddIA/tools/sddia-qa/src/main.rs` y `capabilities_manifest.rs` (`qa_command_slugs`, `qa_cli_flags_ssot`) con `cli_flags` e `io_contracts`. |
| **L-MANIFEST** | `capabilities-manifest --json` debe proyectar el subcomando en `qa_commands`. |

## D5 — Fuera de alcance (sellado)

| Tema | Laudo |
|------|-------|
| Escritura remota HTTP/UI | **Ola 3** — fuera |
| KMS / vault externo | Fuera |
| Mutar `.dev/.env` del host en tests | Fuera (usar `tempfile` sintético) |
| Fix espacios/tabs en `gate-env-dotenv-shell-hazard` | **AUT-287** — colateral no bloqueante; no reabrir aquí |

## D6 — Gobernanza de entrega

| Tema | Decisión |
|------|----------|
| Proceso | `feature` v1.3.4; rama `feat/configuracion-saneada` |
| Git | Solo vía `skill:git-manager` |
| Tracker | Linear AUT-293; **sin** ficheros nuevos en `docs/todos/` |
| KM / TODOs | Solo `agent:cumulo` o evento `Kaizen_Alert_Required` |
| Norma documental | `features-documentation-pattern` (un `.md` por fase + frontmatter) |
| Handoff | Cuerpo de `objectives.md` → Dedalo como `refined_requirements` |

## Preguntas abiertas

Ninguna bloqueante (`refine` sellado; esta estabilización no reabre el DoR).

## Veredicto

**ok** — Requisitos estabilizados. Handoff a Dedalo con matriz D2, invariantes L-LOADER/L-NOSHELL/L-DA2/L-F5 y AC 1…6 de `objectives.md`.
