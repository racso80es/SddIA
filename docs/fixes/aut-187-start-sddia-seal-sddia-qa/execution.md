---
feature_name: aut-187-start-sddia-seal-sddia-qa
created: "2026-12-07"
process: bug-fix
phase: Ejecución
agents: tekton
branch_name: fix/aut-187-start-sddia-seal-sddia-qa
persist_ref: docs/fixes/aut-187-start-sddia-seal-sddia-qa
tracker_ref: AUT-187
execution_id: "830dc9f8-6dff-445c-85a5-c10a669a52d9"
verdict: ok
phases_closed:
  - L1
  - L2
  - L3
---

# Execution — AUT-187

## Veredicto

ok. L1–L3 materializados en `start-sddia.sh` y `SddIA/sddia-runtime-parity` (vacuna `start_sddia_seal_vaccine`).

## Oráculo tests

Comando: `SDDIA_ALLOW_STALE_RUNTIME=0 SddIA/target/release/sddia-qa run-cargo-test -- -p sddia-runtime-parity --lib start_sddia_seal` → 3 passed, 0 failed.

| ID | Filtro | Resultado |
|----|--------|-----------|
| T1 | `t1_parses_release_pkgs_and_seal_names_from_start_sddia` | ok |
| T2 | `t2_release_pkgs_intersect_live_organs_subseteq_seal_names` | ok |
| T3 | `t3_negative_oracle_detects_removed_seal_name` | ok |

## Commits

- L1+L2: sellado ignición + vacuna AC-2 (git-manager).