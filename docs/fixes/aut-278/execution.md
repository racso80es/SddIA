---
feature_name: aut-278
created: "2026-12-17"
process: bug-fix
phase: Ejecución
branch_name: fix/aut-278
persist_ref: docs/fixes/aut-278
tracker_ref: AUT-278
execution_id: "8d0f1c8e-195e-4796-89ec-bd360aca576a"
agent: tekton
verdict: ok
status: forge-complete
phases_closed:
  - id: l1-mcp-projection
    status: done
  - id: l2-blocked-promotion
    status: done
  - id: l3-unit-tests
    status: done
  - id: l4-ka-tor-01
    status: done
---

# Execution — AUT-278

`plan.md` no emitido: spec declara fix quirúrgico; `bug-fix` no exige plan.

## Baseline git (MCP `git_status`)

```
 M SddIA/engine/execute-process/src/engine/agent_runtime.rs
 M SddIA/engine/execute-process/src/engine/executor.rs
?? docs/audits/AUT-278.md
?? docs/fixes/aut-278/
```

## L1 — Proyección MCP → persist_ref

| Ítem | Resultado |
|------|-----------|
| Helper | `project_mcp_design_artifacts_from_root` + wrapper `…_to_persist` |
| Post-diseño | `project_design_phase_artifacts` tras invoke (overwrite-if-newer) |
| Resume | `project_resume_design_artifacts` antes de gates diseño/`execution` (no clobber) |

## L2 — Promoción `blocked`

| Ítem | Resultado |
|------|-----------|
| Match | `awaiting_agents \| simulated \| blocked` + `is_design_phase` |
| Ready | solo promociona si `design_artifacts_ready` tras proyectar |
| Fail-closed | `blocked` sin spec → `Ok(None)` |

## L3 — Oráculos `sddia-qa` (MCP `run_check`)

| Comando | Resultado |
|---------|-----------|
| `sddia-qa run-cargo-test -p execute-process --lib aut278_` | exit 0 — 5 passed (`proj`, `no_clobber`, `blocked_ready`, `blocked_not_ready`, `executed_design_projects`) |
| filtro `agent_runtime_cwd_is_outside_repo_when_project_bound` | exit 0 — 1 passed |
| filtro `resume_after_provider_switch_from_awaiting_agents_advances_when_design_ready` | exit 0 — 1 passed |

Executable: `/home/racso/Proyectos/SddIA/SddIA/target/release/sddia-qa` (basename admitido; `sddia-qa` suelto → PATH miss, reintento con ruta release).

## L4 — KA-TOR-01

| Comando | Resultado |
|---------|-----------|
| `sddia-qa verify-compiled-capsules` | exit 0 — `OK — 41/41 binarios nativos presentes y frescos` |

## Criterios

| ID | Estado |
|----|--------|
| AC-1 | done — proyección cache → `repo/{persist_ref}` antes de `design_artifacts_ready` |
| AC-2 | done — `blocked` promociona con ready=true |
| AC-3 | done — suite `aut278_` + regresiones en verde |
| AC-4 | done — KA-TOR-01 verde |

## Ola 0

`oracle-red.log` presente (repro A/B pre-fix @ `9258f99a`). Evidencia verde en `oracle-green.log` + esta ejecución Tekton.
