---
feature_name: aut-166-tekton-headless-shell-resume
created: "2026-12-04"
process: bug-fix
branch_name: fix/aut-166-tekton-headless-shell-resume
persist_ref: docs/fixes/aut-166-tekton-headless-shell-resume
tracker_ref: AUT-166
document_id: PBI-CORE-TEKTON-HEADLESS-SHELL-RESUME
execution_id: "9bab89de-fa30-47d4-89c7-9958907d9ce1"
agent: tekton
---

# Implementation — AUT-166

## Resumen

Dos capas: (1) predicado de veredicto sobre el cuerpo de `execution.md` que impide `forge_already_present` cuando hay marcadores de oráculos incompletos; (2) vía gobernada MCP para baseline git (`git_status`) y `cargo test` acotado (`sddia-qa run-cargo-test`), sin abrir `cargo`/`git` en Cerbero.

## Cambios

### L1 — Motor (`execute-process`)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/lifecycle_phase_action.rs` | `strip_markdown_frontmatter`, `execution_body_oracles_incomplete`, `persist_execution_oracles_incomplete`; `maybe_apply_forge_closed` no sella si oráculos incompletos; tests T1/T2 + forge_closed bloqueado. |
| `SddIA/engine/execute-process/src/engine/executor.rs` | `try_skip_forge_agent_phase` no salta Ejecución si incompleto; `resume_skip_or_block` relanza (`Ok(None)`) si prior `forge_already_present` + incompleto; `verification_allowed_despite_barrier` exige oráculos completos; tests T3–T7/T10; fixture verde en `resume_skip_keeps_forge_already_present`. |

Marcadores canónicos (case-insensitive, cuerpo tras frontmatter): `NO EJECUTADO`, `Shell Rejected`, `oráculos pendientes` / `oraculos pendientes`.

### L2 — Capacidad MCP

| Archivo | Cambio |
|---------|--------|
| `SddIA/tools/sddia-qa/src/run_cargo_test.rs` | Parser argv acotado (`-p`, `--lib`, `--exact`, filtros, `-- --test-threads=N`); deny `--manifest-path` / shellish; invoca `cargo test` desde raíz repo. |
| `SddIA/tools/sddia-qa/src/main.rs` | Subcomando `run-cargo-test` + usage. |
| `SddIA/tools/sddia-workspace-server/src/cerbero.rs` | `validate_sddia_qa_argv`; tests T8: git DENY, cargo DENY, `sddia-qa run-cargo-test` ALLOW. |
| `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py` | Prompt Ejecución MCP: oráculos obligatorios vía `git_status` + `run_check`→`sddia-qa run-cargo-test`. |

## Fuera de alcance (sin tocar)

AUT-145, antigravity-cli-executor, delivery-close-cycle, apertura Cerbero de `cargo`/`git` crudos, reescritura íntegra de `_agent_handoff.md`.
