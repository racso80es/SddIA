---
feature_name: aut-338-sddia-aduana-core
created: "2026-12-23"
process: refactorization
agent: tekton
phase: execution-ide
persist_ref: docs/refactors/aut-338-sddia-aduana-core
tracker_ref: AUT-338
execution_id: "0923ca58-715a-464d-a9df-ec8505ec743f"
branch_name: refactor/aut-338-sddia-aduana-core
---

# Execution — aut-338-sddia-aduana-core (Tekton, turno 2/2)

## Fases cerradas

Alcance IDE local T0..T-close (sin `--resume-execution`, sin push, sin PR).

```yaml
phases_closed:
  - ola0-red-oracles-baseline
  - t1-create-sddia-aduana-crate
  - t2-move-core-kator-envelope
  - t3-split-capsules-reexport
  - t4-qa-compat-io-intact
  - regress-lib-ka-tor-close
```

## Notas de regresión (scope lock)

Tests `execute-process --lib` con fallo local **no** reproducido en CI (no reparados en este PBI):

- `engine::phase_capsules::evolution_write_before_digest_auto_seal_tests::t_aut244_consecutive_evolution_write_single_commit`
- `engine::phase_capsules::evolution_write_before_digest_auto_seal_tests::t_auto_1_auto_seal_writes_and_commits_evolution_only`

`execution_id_reentry_refreshes_stale_frontmatter` → **OK** en esta sesión.

## Fricción de entorno

- `ENOSPC` en la partición de trabajo del operador (`$HOME`) durante T-close: `cargo clean` sobre `SddIA/target` (~70 GiB liberados) y rebuild/workspace para restaurar KA-TOR-01.

## Pendiente siguiente turno

`--resume-execution` con `doc_closure` y Argos (`validacion.md` `global: APTO` solo tras veredicto).