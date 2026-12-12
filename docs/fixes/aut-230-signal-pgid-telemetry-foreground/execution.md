---
feature_name: aut-230-signal-pgid-telemetry-foreground
created: "2026-12-12"
process: bug-fix
phase: execution
branch_name: fix/aut-230-signal-pgid-telemetry-foreground
persist_ref: docs/fixes/aut-230-signal-pgid-telemetry-foreground
tracker_ref: AUT-230
document_id: PBI-FIX-SIGNAL-PGID-TELEMETRY-FOREGROUND
execution_id: "376083b3-72e6-4548-b26a-6aa9e76fdf83"
agent: tekton
verdict: ok
phases_closed:
  - t0-baseline-red
  - t1-signals-wait
  - t2-io-timeouts
  - t3-terminal-dump
  - t4-verify-close
---

# Execution — AUT-230

## Invocaciones

1. Diseño: `bug-fix` + `stop_after` — `execution_id` `376083b3-72e6-4548-b26a-6aa9e76fdf83`.
2. Resume host: `SDDIA_ALLOW_STALE_RUNTIME=0 ./sddia-run.sh --process bug-fix --foreground --inputs-file /tmp/aut230_bugfix_resume.json`.
3. Resume Shell (Tekton IDE): T4 oráculos + commit git-manager + cascada DCC.

## T0 — baseline / vigilancia AUT-193

| Oráculo | Resultado |
|---------|-----------|
| `sddia-qa run-cargo-test -- -p execute-process --lib` | **ok parcial** — suite `aut193_*`: **0 fallos** (5 tests verdes). Delta L-AUT193: no hay 2 rojos con prefijo `aut193_*` en árbol actual. |

### Rojos preexistentes (excluidos veredicto AUT-230)

| Test `--lib` |
|--------------|
| `engine::done_gate::tests::ac17_git_still_requires_pbi_archived` |
| `engine::linear_direct_cycle_e2e::tests::ac7_branch_pr_full_cycle_with_comments` |
| `engine::pull_request_review::tests::promote_verdict_after_veredicto_enables_pre_handoff_attestation` |

## Oráculos T4

| Oráculo | Resultado |
|---------|-----------|
| `sddia-qa run-cargo-test -- -p execute-process --lib aut230_` | **ok** — 8 passed |
| `cargo build --release -p execute-process -p sddia-qa` (`RUSTFLAGS="-D warnings"`) | **ok** |
| `execute-process --seal-capsules` (`write_genome:false`, `write_witness:true`) | **ok** |
| `sddia-qa verify-compiled-capsules --json` (KA-TOR-01) | **ok** — 41/41, `stale_count: 0`, `missing_count: 0`, `success: true` |

## Touchpoints `.rs`

- `SddIA/engine/execute-process/src/engine/process_signals.rs`
- `SddIA/engine/execute-process/src/engine/mod.rs`
- `SddIA/engine/execute-process/src/main.rs`
- `SddIA/engine/execute-process/src/engine/agent_runtime.rs`
- `SddIA/engine/execute-process/src/engine/executor.rs`
- `SddIA/engine/execute-process/src/engine/phase_terminal.rs`