---
feature_name: aut-372-diff-seal-v2
updated: "2027-01-01"
process: feature
phase: Ejecución
agent: tekton
execution_id: "ba6cedb9-8c24-452f-8b42-421d74e25de1"
branch_name: feat/aut-372-diff-seal-v2
head_at_close: "365cea5e"
pbi_ref: AUT-372
tekton_verdict: ok
---
# Implementación — AUT-372 diff_seal v2

## PBI (canal AUT-372)

Requisitos refinados en `item.refined.md` del EXEC `refine-item` `2bb45f3d-f6a0-4187-ae85-6e4ffe8f84dc` (Linear AUT-372 / PBI-4d); sin fichero `AUT-372` en disco (`clarify.md` D0).

## Decisiones WZ-E3-01 / WZ-E3-02

- **WZ-E3-01:** Digest `V2Strict` excluye `validacion.json` (persist y raíces de ciclo) e incluye `{persist}/validacion.md`; pathspec enumera `validacion.md` ajenos. Sello dual vía `clear_sealed_block` + `seal_or_reseal_validacion_v2` sin mutar `.md`.
- **WZ-E3-02:** DCC/reseal/pre-PR/accept/CI cableados epoch-aware; `orphan_merge` mantiene proof primario con fallback envelope v2 (`producer.execution_id` / `diff_digest`).

## Ficheros productivos (creados/modificados)

| Ámbito | Fichero | Cambio |
|---|---|---|
| SWCP | `SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/fs_dual_store.rs` | `clear_sealed_block` |
| SWCP | `SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/seal_validacion_v2.rs` | **nuevo** helper + tests §9.1 |
| SWCP | `SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/mod.rs`, `lib.rs` | exports |
| EP | `SddIA/engine/execute-process/src/engine/diff_seal.rs` | digest, listado, CI, ready, reseal, accept |
| EP | `SddIA/engine/execute-process/src/engine/delivery_close.rs` | sello/commit `validacion.json` v2 |
| EP | `SddIA/engine/execute-process/src/engine/qa_attestation.rs` | worktree v2 |
| EP | `SddIA/engine/execute-process/src/engine/pr_cycle_proofs.rs`, `tracker_pbi_meta.rs` | anclas v2 |
| EP | `SddIA/engine/execute-process/src/engine/cycle_persist/mod.rs` | reexports |
| EP | `SddIA/engine/execute-process/tests/aut372_diff_seal_v2.rs` | **nuevo** integración AC-1..AC-4 |

Sin cambios: `sddia-core/`, `sddia-io/`, handlers `EP/handlers/*`, `.github/workflows/sddia-index-qa.yml`, deps `Cargo.toml`.

## Blast radius KA-TOR-01

`sw-cycle-persist-capsule`, `execute-process`, `sddia-qa`, `sddia-artifacts` (release+debug sellados previamente; `verify-compiled-capsules` verde en cierre Tekton).

## Barrera P7

| Métrica | Valor |
|---|---:|
| Baseline diseño @ 2ada36a3 | 106262 |
| Post-implementación (`aut354_ac3_p7_line_budget`) | ≤ 109000 (oráculo ok) |
| Δ objetivo spec | +372 |

## Evidencia

Oráculos MCP en `execution.md` y histórico `oracle-green.log`. No se editó `validacion.md` manualmente en este persist.
