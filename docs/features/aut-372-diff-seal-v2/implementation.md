---
feature_name: aut-372-diff-seal-v2
updated: "2027-01-01"
execution_id: "ba6cedb9-8c24-452f-8b42-421d74e25de1"
---
# Implementación — AUT-372 diff_seal v2

## Decisiones WZ-E3-01 / WZ-E3-02

- **WZ-E3-01:** Digest `V2Strict` excluye `validacion.json` (persist y raíces de ciclo) e incluye `{persist}/validacion.md`; pathspec enumera `validacion.md` ajenos. Sello dual vía `clear_sealed_block` + `seal_or_reseal_validacion_v2` sin mutar `.md`.
- **WZ-E3-02:** DCC/reseal/pre-PR/accept/CI cableados epoch-aware; `orphan_merge` mantiene proof primario con fallback envelope v2 (`producer.execution_id` / `diff_digest`).

## Ficheros productivos (creados/modificados)

| Ámbito | Fichero | Cambio |
|---|---|---|
| SWCP | `fs_dual_store.rs` | `clear_sealed_block` |
| SWCP | `ops/seal_validacion_v2.rs` | **nuevo** helper + tests unitarios |
| SWCP | `ops/mod.rs`, `lib.rs` | exports |
| EP | `diff_seal.rs` | digest, listado, CI, ready, reseal, accept |
| EP | `delivery_close.rs` | sello/commit `validacion.json` v2 |
| EP | `qa_attestation.rs` | worktree v2 |
| EP | `pr_cycle_proofs.rs`, `tracker_pbi_meta.rs` | anclas v2 |
| EP | `cycle_persist/mod.rs` | reexports |
| EP | `tests/aut372_diff_seal_v2.rs` | **nuevo** integración AC-1..AC-4 |

## Blast radius KA-TOR-01

Paquete Cargo `sw-cycle-persist-capsule` → slug F5 `sw-cycle-persist`; más `execute-process`, `sddia-qa`, `sddia-artifacts`. Recompilación y resellado release+debug de los cuatro binarios.

## Barrera P7

| Métrica | Valor |
|---|---:|
| Baseline @ 2ada36a3 | 106262 |
| Final `execute-process/src/` | 106634 |
| Techo | 109000 |
| Δ | +372 |

Invariantes: 0 cambios `sddia-core/`, `sddia-io/`, handlers, deps `Cargo.toml`, workflow `sddia-diff-digest` YAML, CLI `sddia-qa` verify/reseal diff.

## Evidencia

Ver `oracle-green.log` (tests, sellado, oráculos). No se editó `validacion.md` manualmente.