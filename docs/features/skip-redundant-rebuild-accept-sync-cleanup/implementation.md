---
feature_name: skip-redundant-rebuild-accept-sync-cleanup
created: "2026-12-21"
updated: "2026-12-21"
process: feature
branch_name: feat/skip-redundant-rebuild-accept-sync-cleanup
persist_ref: docs/features/skip-redundant-rebuild-accept-sync-cleanup
pbi_ref: AUT-311
document_id: AUT-311
execution_id: "1daebd12-d4b0-4a53-9683-bc321919bc4e"
norm_ref: features-documentation-pattern
agent: tekton
phase: Ejecución
status: forged
---

# Implementación — skip-redundant-rebuild-accept-sync-cleanup

## Touchpoints

| Área | Archivo | Cambio |
|------|---------|--------|
| Recycle | `SddIA/engine/execute-process/src/engine/runtime_recycle.rs` | Filtro KA-TOR-01 post-`compute_recycle_targets`; skip/parcial build+seal; telemetría; tests AC-1…5 |
| Consumo | `capsule_paths` / `capsule_digest` | Solo lectura: `read_capsule_witness`, `compute_capsule_source_digest`, `sha256_file_hex` |
| Handler | `accept_pr.rs` | Sin cambio funcional (persiste `runtime_recycle` en state) |

## Decisiones de implementación

1. **Clasificador local** (`TargetFreshness` / `classify_target_freshness` / `partition_recycle_targets`) en `runtime_recycle` — no reusa `check_organ` ni reabre inventario (`L-SCOPE`).
2. **Fail-closed** — ELF/witness/digest ausente o mismatch ⇒ `Missing`/`Stale`; nunca `Fresh` (`L-FAILCLOSED` / AC-5).
3. **Gate** — tras `!plan.skipped`, `partition_recycle_targets` antes de cargo (`L-GATE`).
4. **All-fresh** — 0× `cargo build`, 0× `run_batch`; JSON `reason: ka_tor_01_targets_fresh`, `freshness_gate: all_fresh`, `build_skipped: true` (`L-ALL-FRESH` / AC-2).
5. **Parcial** — `-p` + `run_batch.names` solo sobre `rebuild` (`L-PARTIAL` / AC-3).
6. **Daemon** — `targets_require_daemon_restart(&plan.targets)` en ambos caminos (`L-DAEMON` / AC-4).
7. **BuildRunner** — trait `ReleaseBuildRunner` + `CargoReleaseBuildRunner`; `recycle_plan_with_freshness` / `maybe_recycle_after_merge_with_runner` para oráculos sin cargo real.
8. **Endurecimiento ELF** — contraste opcional `witness.elf_sha256` vs `sha256_file_hex(elf)` ⇒ `Stale`.

## Verificación post-forja (T4)

- Release selectivo `-p execute-process` y `-p sddia-qa`; `seal-capsules` con `write_witness: true`.
- KA-TOR-01 y DCC pre-PR suite: evidencia en `oracle-green.log` y `execution.md`.
