---
feature_name: aut-278
created: "2026-12-17"
process: bug-fix
phase: execution
branch_name: fix/aut-278
persist_ref: docs/fixes/aut-278
tracker_ref: AUT-278
execution_id: "8d0f1c8e-195e-4796-89ec-bd360aca576a"
agent: tekton
status: implemented
norm_ref: features-documentation-pattern
related:
  - AUT-272
  - AUT-273
  - AUT-275
  - AUT-277
  - AUT-269
  - AUT-166
---

# Implementation — AUT-278: proyectar artefactos MCP a `persist_ref` y promover `blocked` en `--resume`

## Resumen

Cierra CONTRABANDO_SUSTRATO (cache MCP → `repo/{persist_ref}`) y PEGAMENTO_COGNITIVO (`blocked` en diseño no promocionaba). Helper de proyección con lista blanca `spec.md`/`plan.md`, disparos post-diseño y en `--resume`, y match ampliado a `blocked` solo si `design_artifacts_ready`.

## Superficies

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/agent_runtime.rs` | `project_mcp_design_artifacts_from_root` / `_to_persist`; override test thread-local; disparo `project_design_phase_artifacts` post-invoke diseño |
| `SddIA/engine/execute-process/src/engine/executor.rs` | `project_resume_design_artifacts` antes de gates; L617 incluye `blocked`; proyección en `executed` diseño y gate `execution` |
| `docs/fixes/aut-278/` | `spec.md`, oráculos, este doc, `execution.md` |

## Decisiones (D1–D4)

- **D1:** doble disparo — post-diseño `allow_overwrite_if_newer: true`; `--resume` `false` (no clobber de destino no vacío).
- **D2:** promoción `awaiting_agents` \| `simulated` \| `blocked` solo tras proyectar y `design_artifacts_ready == true`; `blocked` sin ready → `Ok(None)` fail-closed.
- **D3:** guardrails — tokens relativos sin `..`/absolutos; `src != dst`; whitelist estricta; no copia `_agent_handoff.md` / `.cursor/mcp.json` / `agent_stream.ndjson`.
- **D4:** sin mutar `agent_runtime_cwd` ni `sddia-workspace-server`; `design_artifacts_ready` solo como oráculo.

## Tests

| ID | Ubicación |
|----|-----------|
| `aut278_proj_spec_and_plan` | `agent_runtime` |
| `aut278_resume_no_clobber_manual_edit` | `agent_runtime` |
| `aut278_blocked_ready` | `executor` |
| `aut278_blocked_not_ready` | `executor` |
| `aut278_executed_design_projects` | `executor` |
