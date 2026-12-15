---
feature_name: aut-254-runtime-concurrency-status
created: "2026-12-15"
process: feature
branch_name: feat/aut-254-runtime-concurrency-status
persist_ref: docs/features/aut-254-runtime-concurrency-status
document_id: PBI-CORE-RUNTIME-CONCURRENCY-STATUS
tracker_ref: AUT-254
execution_id: "96980ffd-bdd1-479f-bf94-c8e9051bb59d"
---

# Objetivos — aut-254-runtime-concurrency-status

## Misión

Incorporar el subcomando determinista de solo lectura `runtime-concurrency-status` `--json` (filtro opcional `--execution-id <ID>`) en `sddia-qa` para consultar concurrencia de procesos mutantes, binarios activos bajo `SddIA/target/debug/`, bloqueo `.git/index.lock` y el registro `.SddIA/state/active-executions.json` sin leer sustrato interno desde shell. Sustituye los `[BYPASS_PROVISIONAL_IDE]` de la familia F1 (`CONTRABANDO_SUSTRATO`).

## Alcance

- Añadir `SddIA/tools/sddia-qa/src/runtime_concurrency_status.rs` (export en `lib.rs`) y registrarlo en `SddIA/tools/sddia-qa/src/main.rs` (`usage()` L43–L81 y `match cmd` L213–L322).
- Contrato JSON: `success`, `mutating_active[]`, `debug_target_active[]`, `benign_daemons[]`, `git_index_lock`, `active_executions` (resumen; detalle filtrado o `null` con `--execution-id`), `safe_to_mutate`.
- Reutilizar `ACTIVE_EXECUTIONS_REL` / `lookup_active_execution` de `execution_registry.rs`; excluir PID/PPID propio; tokens exactos `argv[0]` / `--process`.
- Solo lectura (0 mutaciones); 0 rutas absolutas de host (DA-2); sin hardcodes de conteos/rutas abs en prod ni tests.
- Tests `--lib` con `TempDir` (índice ausente/vacío, lookup, `index.lock`, tokens, DA-2).
- Ancla locked: `SddIA/core/cumulo.paths.json` SHA `48602be3`. `depends_on: []`.

## Criterios de aceptación

1. `SDDIA_ALLOW_STALE_RUNTIME=0 <sddia_qa_release> runtime-concurrency-status --json` → JSON válido con `success: true` y todos los campos del contrato; 0 rutas absolutas (DA-2).
2. Con `--execution-id <ID>` → entrada del índice o `null`; sin mutar disco.
3. Tests unitarios `--lib` en `TempDir` cubren índice ausente/vacío, lookup, `.git/index.lock`, tokens exactos y DA-2.
4. Diseño `DOMAIN_BLIND` (agnóstico de cliente e IDE).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager` (operaciones de proceso/ecosistema).
- Documentación bajo `features-documentation-pattern` (`clarify.md` / `objectives.md`).
- Jerarquía: Acción → Agente → Skill → Tools.
- Persistencia piloto solo vía MCP `sddia-workspace-server` (aduana 1×N).
