---
feature_name: aut-159-loop-detected-guard
created: "2026-12-03"
process: feature
purpose: Materialización AUT-159 — LoopFingerprint + StateDigestPort + loop_detected (MAN-30)
branch_name: feat/aut-159-loop-detected-guard
persist_ref: docs/features/aut-159-loop-detected-guard
tracker_ref: AUT-159
document_id: PBI-CORE-LOOP-GUARD
execution_id: "624a5adc-5c9e-453a-8a8c-63e0d659fdf4"
agent: tekton
phase: ejecucion
status: implemented
norm_ref: features-documentation-pattern
---

# Implementation — aut-159-loop-detected-guard (`AUT-159`)

## Resumen

Extiende `sddia-process-guard` (AUT-158) con `record_step` / `StateDigestPort` / ventana `N=3` y presupuesto de fase. DTO `LoopFingerprintDto` + SemVer `ProcessFractured` `1.1.0` (`repeated_fingerprints`). `execute-process` inyecta `WorkspaceHashDigestAdapter` y engancha `record_step` + `check_fracture` tras cada fase material; cero máquina de bucles en decision path EP (MAN-30).

## Configuración

| Variable / campo | Default |
|------------------|---------|
| `SDDIA_LOOP_REPEAT_THRESHOLD` / `loop_repeat_threshold` | **3** |
| `SDDIA_MAX_ITERS_WITHOUT_PHASE` / `max_iters_without_phase_transition` | **50** |
| Heredados AUT-158 | silence 300 / hard_cap 14400 / heartbeat 30 |

## Artefactos

| Pieza | Ruta |
|-------|------|
| Schema fingerprint | `SddIA/contracts/sddia.process.loop-fingerprint.schema.json` |
| Schema fractured 1.1.0 | `SddIA/contracts/sddia.process.fractured.schema.json` |
| DTOs | `SddIA/sddia-io/src/process_guard_contracts.rs` |
| Loop core | `SddIA/engine/sddia-process-guard/src/guard/loop_detect.rs` + `engine.rs` |
| Puerto digest | `…/ports/state_digest.rs` + `testing/fake_state_digest.rs` |
| Adapter workspace | `execute-process/.../adapters/workspace_digest.rs` |
| Hooks | `execution_guard/hooks.rs` (`record_step`) + `executor.rs` |

## MAN-30 / DI

- Igualdad de tuplas, streak y corte solo en `sddia-process-guard`.
- EP: adapters + `record_step` / `check_fracture` / `pulse_*`.
- `GitTreeDigestAdapter` opcional (digest inyectable); no en decisión Core.

## Resume (AUT-154)

`loop_detected` → `resumable: true`, `checkpoint_ref` preservado; no se borra `phase_reports.json` / workspace.

## Pendiente operativo

- Actualización `SddIA/events/domain/process-fractured.md` vía `entity-manager` (genoma protegido; Shell bloqueado en sesión).
- Oráculos `cargo` / `verify-contracts-parity` pendientes de Shell habilitado (ver `execution.md`).
