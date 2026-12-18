---
feature_name: aut-295-agent-runtime-root-cwd
created: "2026-12-18"
updated: "2026-12-18"
process: bug-fix
phase: Ejecución
branch_name: fix/aut-295-agent-runtime-root-cwd
persist_ref: docs/fixes/aut-295-agent-runtime-root-cwd
tracker_ref: AUT-295
execution_id: "ec4e64f0-111e-4fe0-a8b4-25e9fa0f0298"
agent: tekton
verdict: ok
status: verification-executed
phases_closed:
  - L1
  - L2
  - L3
  - L4
  - L5
---

# Execution — AUT-295

Ciclo `ec4e64f0-111e-4fe0-a8b4-25e9fa0f0298`: L1–L5 del `plan.md` cerradas (`phases_closed`: L1–L5, `status: done` en plan). Verificación Argos ejecutada en `--resume` #2; criterios CA-5 y CA-8 cerrados con evidencia empírica abajo.

## Commits en rama

| SHA | Alcance |
|-----|---------|
| `8ef6930e` | `agent_runtime.rs` — Opción A |
| `f67d86fb` | `residual_runner.rs` — bootstrap `local_qa` |

## Oráculos (L3)

| Paso | Resultado |
|------|-----------|
| `cargo check -p execute-process` | exit 0 |
| `cargo test … --lib aut295_` | 5 passed |
| `cargo test … agent_runtime_cwd_dot` | 1 passed |
| `cargo test … resolve_project_root_abs_dot` | 1 passed |

## Compilación / sellado (L4)

| Paso | Resultado |
|------|-----------|
| `cargo build --release -p execute-process -p sddia-qa` | exit 0 |
| `--seal-capsules` (`execute-process`, `sddia-qa`) | `count_ok: 2`, `count_err: 0` |
| `verify-compiled-capsules --json` | `binary_count: 41`, `crate_count: 41`, `stale_count: 0`, `success: true` |

## Criterios spec (cierre documental)

| ID | Estado |
|----|--------|
| CA-1 … CA-3 | **APTO** — tests unitarios en verde |
| CA-4 | **APTO** — diff acotado a `agent_runtime.rs` + `residual_runner.rs` en commits citados |
| CA-5 | **APTO** — En fase `verification` del mismo `execution_id`, con binario sellado sobre `f67d86fb`: artefacto `mcp.json` en caché del ciclo evolucionó de 441 B (argv `--root` literal `"."`) a 467 B (`--root` resuelto al directorio raíz del proyecto core, no cwd de caché MCP). |
| CA-6 / CA-7 | **APTO** — ver `oracle-green.log` |
| CA-8 | **APTO** — Fase `verification` ejecutada por Argos (`composer-2.5`, ~69662 ms); evidencia runtime `kalma2-agent-runtime-evidence/v1`; `validacion.md` con `global: APTO` y CA-1…CA-8 APTO; KA-TOR-01 `binary_count == crate_count` (41/41), `stale_count: 0`. |

## Documentación (L5)

`plan.md`, `implementation.md`, `execution.md` y `oracle-green.log` materializados bajo `persist_ref`. Matriz CA alineada con `validacion.md` para reentrada `doc_closure` / `delivery_close`.