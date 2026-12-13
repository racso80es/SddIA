---
feature_name: aut-236-execute-process-lib-fixtures
created: "2026-12-13"
process: bug-fix
phase: execution
branch_name: fix/aut-236-execute-process-lib-fixtures
persist_ref: docs/fixes/aut-236-execute-process-lib-fixtures
tracker_ref: AUT-236
execution_id: "d877daf9-3cbd-404f-9f4e-0c365e0e1361"
agent: tekton
verdict: ok
status: forge-complete
phases_closed:
  - id: ola0-oracle-red
    status: done
  - id: f1-ac17-fixture
    status: done
  - id: f2-promote-fixture
    status: done
  - id: ola1-oracle-green
    status: done
---

# Execution — AUT-236

## Invocaciones

1. `SDDIA_ALLOW_STALE_RUNTIME=0 ./sddia-run.sh --process bug-fix --inputs-file /tmp/aut236_bugfix_inputs.json` — `execution_id` `d877daf9-3cbd-404f-9f4e-0c365e0e1361`, rama `fix/aut-236-execute-process-lib-fixtures`.
2. Relevo IDE Tekton: F1–F2 + oráculos bajo `persist_ref`.

## Oráculos

| Oráculo | Resultado |
|---------|-----------|
| Ola 0 `ac17_git_still_requires_pbi_archived` | **failed** (documentado en `oracle-red.log`) |
| Ola 0 `promote_verdict_after_veredicto_enables_pre_handoff_attestation` | **failed** (documentado en `oracle-red.log`) |
| `cargo test -p execute-process --lib -- --test-threads=1` | **ok** — `1206 passed; 0 failed; 1 ignored` (`oracle-green.log`) |
| Filtros AC-1 / AC-3 (dos tests reparados) | **ok** — ambos `... ok` en Ola 1 |