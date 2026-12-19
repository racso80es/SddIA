---
feature_name: configuracion-saneada
created: "2026-12-19"
updated: "2026-12-19"
process: feature
purpose: Objetivos estabilizados — Configuración Saneada (matriz write_only / forbidden / readable_mutable) en sddia-qa / Core
branch_name: feat/configuracion-saneada
persist_ref: docs/features/configuracion-saneada
pbi_ref: AUT-293
tracker_ref: AUT-293
tracker_channel: ".SddIA/state/tracker-outbound/AUT-293.jsonl"
refinement_execution_id: "2dc88a8c-ec8b-4218-8b47-939f5b8d2008"
execution_id: "4351a3a4-6f8c-469d-b141-7554bdad96fc"
phase: mayeuta-stabilization
status: requisitos-estabilizados
mayeuta_verdict: ok
norm_ref: features-documentation-pattern
---

# Objetivos — configuracion-saneada (AUT-293)

## Misión

Exponer en `sddia-qa` / Core una primitiva JSON determinista de **Configuración Saneada** regida por una matriz estricta (`write_only` / `forbidden` / `readable_mutable`) que permita consultar la configuración operativa (perfiles de runtime y estado booleano de credenciales IA) **sin exponer** `.env` crudo, secretos ni rutas absolutas de host (**DA-2**), y bloquear de forma fail-closed cualquier intento de lectura o escritura sobre claves `forbidden`.

**Por qué:** la consulta operativa de runtime/credenciales no puede filtrar secretos ni anclar rutas de host; la matriz SSOT + fail-closed convierte esa frontera en contrato verificable (gates de env + tests con secretos sintéticos).

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Tracker | **AUT-293** (Linear; canal `tracker-outbound/AUT-293.jsonl`) |
| Refine | `2dc88a8c-ec8b-4218-8b47-939f5b8d2008` — `verdict: refined`, `open_questions: []` |
| Título | Backend Ola 2 — Configuración Saneada |
| Clarificaciones | `clarify.md` (laudos D0–D6; veredicto **ok**) |
| `execution_id` | `4351a3a4-6f8c-469d-b141-7554bdad96fc` |
| Rama | `feat/configuracion-saneada` |
| Colateral | `AUT-287` (espacios/tabs en gate dotenv) — **no bloqueante** |

## Alcance

### Matriz SSOT (fail-closed por defecto)

| Clase | Comportamiento |
|-------|----------------|
| **write_only** | Lectura → solo `configured` + `source`; nunca el valor. Claves: `GEMINI_API_KEY`, `CURSOR_API_KEY`, `CURSOR_AUTH_TOKEN`, `GROK_BUILD_API_KEY`, `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`. |
| **forbidden** | Lectura y escritura rechazadas (código tipado, `exitCode != 0`). Incluye `SDDIA_AGY_ALLOW_SKIP_PERMISSIONS`, prefijo `SDDIA_LAB_*`, comandos CLI/runtime listados en `clarify.md` D2, `SDDIA_CURSOR_VSCDB`, `SDDIA_CURSOR_SQLITE_WRITE`. Clave desconocida ≡ forbidden. |
| **readable_mutable** | Valores no secretos sanitizados anti DA-2: rutas `instance.llm_runtime_local` / `instance.llm_registry` vía `cumulo.paths.json`; `SDDIA_LLM_ACTIVE_PROVIDER`, `SDDIA_GEMINI_THINKING_LEVEL`, `SDDIA_GEMINI_HTTP_TIMEOUT_SECS`, `SDDIA_AGENT_RUNTIME_TIMEOUT_SECS`. |

### Primitiva `sddia-qa`

- Consulta saneada (`--json`) y validación fail-closed de clave/operación.
- Carga jerárquica vía `load_hierarchical_env_merged` o lectura pura de bóvedas **sin** mutar `std::env` ni `source`.
- Compatibilidad con `gate_no_env_bypass` y `gate_env_dotenv_shell_hazard` (sin nuevas entradas en `LEGACY_SKIP_PENDING_DI`).
- Sanitización DA-2: `json_has_absolute_host_paths == false`.

### Proyección F5

- Alta del subcomando en `sddia-qa` `main.rs` + `capabilities_manifest.rs` (`qa_command_slugs`, `qa_cli_flags_ssot`) con `cli_flags` e `io_contracts`.

## Objetivos medibles

| ID | Objetivo | Criterio de cierre |
|----|----------|-------------------|
| **O1** | Consulta saneada | `--json` expone `readable_mutable` sanitizadas y `write_only` solo como `configured`/`source` |
| **O2** | Fail-closed forbidden | Lectura/escritura de `forbidden` o clave desconocida → `success: false`, `exitCode != 0` |
| **O3** | Sin shell / sin bypass | Cero `sh`/`bash`/`source`; gates env en verde sin ampliar `LEGACY_SKIP_PENDING_DI` |
| **O4** | Anti DA-2 | JSON sin rutas absolutas de host |
| **O5** | Manifest F5 | `capabilities-manifest --json` proyecta el subcomando con `cli_flags` e `io_contracts` |
| **O6** | Pruebas herméticas | `--lib` verde (tempfile + secretos sintéticos ausentes en stdout/stderr) + `verify-compiled-capsules --json` (`KA-TOR-01`: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`) |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1** | La consulta saneada (`--json`) devuelve todas las claves `readable_mutable` sanitizadas y, para cada clave `write_only`, únicamente `configured: true\|false` (jamás el valor real ni subcadenas del secreto, ni en stdout ni en stderr). |
| **AC-2** | Solicitar lectura o escritura sobre cualquier clave `forbidden` (incl. prefijo `SDDIA_LAB_*` y comandos CLI/runtime listados) o sobre una clave desconocida falla fail-closed (`success: false`, `exitCode != 0`, código tipado). |
| **AC-3** | La lectura de `env_hierarchy` no invoca shell, no usa `source` y no añade rutas a `LEGACY_SKIP_PENDING_DI`; `gate-no-env-bypass` y `gate-env-dotenv-shell-hazard` permanecen en verde. |
| **AC-4** | La salida JSON completa pasa `repo_baseline_status::json_has_absolute_host_paths(...) == false`. |
| **AC-5** | `capabilities-manifest --json` (F5) proyecta el subcomando en `qa_commands` con `cli_flags` e `io_contracts`. |
| **AC-6** | Tests unitarios `--lib` en verde bajo Cerbero (tempfile con bóvedas sintéticas y secretos falsos **ausentes** de stdout/stderr) y `verify-compiled-capsules --json` (`KA-TOR-01`) con conteos limpios y `success: true`. |

## Fuera de alcance

- Escritura remota HTTP/UI (**Ola 3**).
- Gestor KMS / vault externo.
- Modificación de `.dev/.env` del host en tests.
- Corrección de espacios/tabs en `gate-env-dotenv-shell-hazard` (**AUT-287**).
- Semillas Kaizen en `docs/todos/` desde Tekton/Argos (solo `agent:cumulo` / `Kaizen_Alert_Required`).

## Dependencias

- `depends_on: []` (ejecutable de forma independiente).
- Relación colateral no bloqueante: **AUT-287**.
- Predecesores de entorno: jerarquía de bóvedas / cargador jerárquico ya existentes (`load_hierarchical_env_merged`, `cumulo.paths.json`).
- Clarificaciones canónicas: `clarify.md`.

## Ley aplicada

- Norma `features-documentation-pattern` (un `.md` por fase + frontmatter).
- Proceso `feature`; Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
- Provider Linear: sin ficheros nuevos de backlog en `docs/todos/`.
