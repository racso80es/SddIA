---
feature_name: aut-251-resume-relay-awaiting-agents
created: "2026-12-15"
process: bug-fix
phase: execution
branch_name: fix/aut-251-resume-relay-awaiting-agents
persist_ref: docs/fixes/aut-251-resume-relay-awaiting-agents
tracker_ref: AUT-251
agent: tekton
status: forge-complete
verdict: ok
execution_id: "6079427d-7ed5-4493-a839-1c04fbca5e1a"
phases_closed:
  - id: H1
    status: done
  - id: H2
    status: done
  - id: H3
    status: done
---

# Execution — AUT-251

## Invocaciones

1. `SDDIA_ALLOW_STALE_RUNTIME=0 SDDIA_AGENT_RELAY_IDE=1 ./sddia-run.sh --process bug-fix --inputs-file /tmp/aut251_bugfix.json` — `execution_id` `6079427d-7ed5-4493-a839-1c04fbca5e1a`, rama `fix/aut-251-resume-relay-awaiting-agents`. Diseño `simulated`. Sobre sin `execution_status` (binario previo al fix).

## Oráculos

| Oráculo | Resultado |
|---------|-----------|
| `CARGO_TARGET_DIR=SddIA/target RUSTFLAGS="-D warnings" cargo build --release --manifest-path SddIA/Cargo.toml -p execute-process -p sddia-qa` | ok — `Finished release` en 47.85s |
| `execute-process --seal-capsules` (`execute-process`, `sddia-qa`, `write_genome: false`, `write_witness: true`) | ok — `count_ok: 2`, `count_err: 0` |
| `sddia-qa verify-compiled-capsules --json` | ok — 41/41, `stale_count: 0`, `missing_count: 0`, `success: true` |
| `cargo test -p execute-process --lib -- aut251_ aut232_ t2_skipped_simulated` | ok — 4 passed, 0 failed |
| `cargo test -p execute-process --lib` | ok — 1248 passed, 0 failed, 1 ignored, 29.15s. Sin carrera `aut235`. Sin `--test-threads=1` |
| Residuo `--lib` `aut-234/validacion.md` y `_agent_handoff.md` | revertido / borrado antes del commit |

## H1

`final_active_status_from_reports` devuelve `awaiting_agents` con `Verificación` `simulated` sin razón `prior_agent_phase_not_executed`. `fail_soft: true` permanece `completed`.

## H2

`project_execution_status_fields` escribe `execution_status` y `awaiting_agents` en el `data` de `run_generic`.

## H3

Tests `aut251_simulated_verification_without_prior_reason_is_awaiting_agents` y `aut251_run_generic_projects_awaiting_agents_under_relay` en verde, junto a `aut232_prior_barrier_persists_awaiting_agents_not_completed` y `t2_skipped_simulated_awaiting_are_not_failure`.
