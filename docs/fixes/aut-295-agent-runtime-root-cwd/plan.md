---
feature_name: aut-295-agent-runtime-root-cwd
created: "2026-12-18"
process: bug-fix
branch_name: fix/aut-295-agent-runtime-root-cwd
persist_ref: docs/fixes/aut-295-agent-runtime-root-cwd
tracker_ref: AUT-295
execution_id: "ec4e64f0-111e-4fe0-a8b4-25e9fa0f0298"
phases:
  - id: L1
    name: Opción A — argv --root y cwd repo para core (agent_runtime.rs)
    status: done
  - id: L2
    name: Guarda bootstrap local_qa execution_missing (residual_runner.rs)
    status: done
  - id: L3
    name: Oráculos unitarios cargo check y tests focalizados
    status: done
  - id: L4
    name: Release build + sellado selectivo execute-process y sddia-qa + KA-TOR-01
    status: done
  - id: L5
    name: Alineación documental persist_ref pre-resume
    status: done
---

# Plan — AUT-295

Orden: **L1 → L2 → L3 → L4 → L5**.

| Fase | Trabajo | Evidencia |
|------|---------|-----------|
| L1 | Parche Opción A en `agent_runtime.rs` (`resolve_project_root_abs`, `project_root_is_this_repo`, `agent_runtime_cwd`, argv `--root` abs preservando `"."` en JSON) | commit `8ef6930e` |
| L2 | Exención acotada `ppr_local_qa_bootstrap_apto_coherence_exempt` en `residual_runner.rs` | commit `f67d86fb` |
| L3 | `cargo check -p execute-process`; tests `aut295_` (5), `agent_runtime_cwd_dot` (1), `resolve_project_root_abs_dot` (1) | `oracle-green.log` |
| L4 | `cargo build --release -p execute-process -p sddia-qa`; `--seal-capsules` (`count_ok: 2`); invariante `binary_count == crate_count`, `stale_count: 0` | `oracle-green.log` |
| L5 | `plan.md`, `implementation.md`, `execution.md`, `oracle-green.log` en `persist_ref` | este directorio |

Verificación y cierre de entrega (`verification`, `doc_closure`, `delivery_close`) pendientes del `--resume` en el ciclo vivo `ec4e64f0-…`.