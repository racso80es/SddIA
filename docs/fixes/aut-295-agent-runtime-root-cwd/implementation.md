---
feature_name: aut-295-agent-runtime-root-cwd
created: "2026-12-18"
updated: "2026-12-18"
process: bug-fix
phase: execution
branch_name: fix/aut-295-agent-runtime-root-cwd
persist_ref: docs/fixes/aut-295-agent-runtime-root-cwd
pbi_ref: AUT-295
tracker_ref: AUT-295
execution_id: "ec4e64f0-111e-4fe0-a8b4-25e9fa0f0298"
agent: tekton
status: forge-complete
norm_ref: features-documentation-pattern
related:
  - AUT-278
  - AUT-291
---

# Implementation — AUT-295

## Alcance materializado (producto)

| Artefacto | Estado |
|-----------|--------|
| `SddIA/engine/execute-process/src/engine/agent_runtime.rs` | commit `8ef6930e` — Opción A `--root`/cwd |
| `SddIA/engine/execute-process/src/engine/residual_runner.rs` | commit `f67d86fb` — bootstrap `local_qa` / `execution_missing` |
| `diff_seal.rs` / `workspace_init.rs` / `sddia-io` / `kalma2-bridge` / otros `Cargo.toml` | sin tocar (DA-2) |

## Commit `8ef6930e` (agent_runtime.rs)

1. **`resolve_project_root_abs`** — `"."` / vacío / relativo → unión contra `repo`; absoluto se conserva.
2. **`project_root_is_this_repo`** — vacío / `"."` / mismo directorio canónico ⇒ core.
3. **`agent_runtime_cwd`** — `repo` si core; caché MCP `sddia-agent-mcp/<execution_id>` solo para proyecto externo.
4. **argv MCP `--root`** — ruta absoluta vía `resolve_project_root_abs`; el sobre JSON mantiene `"."` (DA-2).
5. **Tests** — `agent_runtime_cwd_dot_and_repo_abs_stay_on_repo`, `agent_runtime_cwd_is_outside_repo_when_project_bound`, `resolve_project_root_abs_dot_and_relative`.

## Commit `f67d86fb` (residual_runner.rs)

`ppr_local_qa_bootstrap_apto_coherence_exempt` cuando `local_qa=true`, sin `pr_url`, sin `plan.md`/`execution.md` y fault único `execution_missing`; omite atestación `qa-attestation/1.0` en esa rama exenta. Complementa el cierre pre-push; no sustituye cascada documental de `bug-fix`.

## DA-2

`path_for_json` y `workspace_init` sin mutación de producto. JSON de `project_root` puede seguir siendo `"."`.

## Sellado (prep pre-resume)

Tras rebuild `--release` en rama `f67d86fb`:

- Sellado selectivo: `execute-process`, `sddia-qa` (`write_genome: false`, `write_witness: true`) → `count_ok: 2`.
- KA-TOR-01: `binary_count == crate_count` (41 == 41), `stale_count: 0`, `success: true`.

Detalle en `oracle-green.log`.