---
feature_name: aut-369
created: "2026-12-31"
process: bug-fix
phase: design
agent: dedalo
branch_name: fix/aut-369
persist_ref: docs/fixes/aut-369
pbi_ref: AUT-369
execution_id: "412efc4a-03d6-406d-9f6f-be935341988f"
status: ready_for_execution
---

# Plan — AUT-369 (blueprint para Tekton)

SSOT de diseño y ACs: `docs/fixes/aut-369/spec.md`. Orden por dependencia (primitivas → store → ops → motor). Cada paso: test rojo primero, luego verde.

| Paso | Defecto | Fichero(s) | Acción | ACs |
|------|---------|------------|--------|-----|
| P1 | D5 | `SddIA/sddia-core/src/primitives/rel_repo_path.rs` | `impl Serialize`/`Deserialize` (parse en deserialización) + tests | AC-9 |
| P2 | D3 | `SddIA/sddia-core/src/ports/cycle_artifact_store/dual_store.rs` | `patch_state`/`seal`: narrativa paired ausente ⇒ `PairIncomplete`; presente ⇒ `verify_narrative_hash` | AC-6 |
| P3 | D1, D5 | `SWCP/dto_v2/check.rs` (+ tests en `dto_v2/mod.rs`) | `is_closed` sin `NoApto`; `Artifact.rel_path: RelRepoPath` con `#[schemars(with = "String")]` | AC-1, AC-9 |
| P4 | D2 | `SWCP/validacion_manifest.rs` | `NO_APLICABLE` / `NO-APLICABLE` / `NO APLICABLE` ⇒ `NotApplicable` | AC-2 |
| P5 | D3 | `SWCP/fs_dual_store.rs` | `read_verified_narrative` + `write_envelope_only`; `patch_state` (con `verify_state_hash`) y `seal` sin reescribir `.md` | AC-3, AC-4, AC-5 |
| P6 | D4 | `SWCP/ops/read_validacion.rs` | `project_validacion_v2` con `ReadMode::Full` | AC-7 |
| P7 | D4, D2 | `SWCP/ops/check_open_acs.rs` | V2Strict fail-closed (objectives.json obligatorio, `Full`, errores de validación propagan si el slot existe); `is_closed()` como única fuente | AC-7, AC-8 |
| P8 | D6 | `SddIA/engine/execute-process/src/engine/cycle_persist/repo_artifact_fs.rs` | `RelRepoPath` + `write_bytes_atomic`; vigilar P7 (mover tests inline a `tests/` si falta margen) | AC-10, AC-11 |
| P9 | — | — | `cargo test -p sddia-core -p sw-cycle-persist -p execute-process` + `aut354` + warning gate; evidencia en `execution.md` | AC-11 |

`SWCP = SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src`.

Criterio de parada: si P8 rompe el presupuesto P7 incluso moviendo los tests inline, o si algún consumidor productivo de `read_validacion` depende de leer v2 sin `.md`, Tekton se detiene y reporta `blocked` (sin relajar umbrales ni volver a `StateOnly`).

## Fases de cierre (T0–T4)

| Fase | Alcance | status |
|------|---------|--------|
| T0 | workspace-init + diseño | done |
| T1 | P3–P5 sw-cycle-persist (D1–D3) | done |
| T2 | P6–P7 check_open_acs / read_validacion (D4) + tests AC-7/8 | done |
| T3 | P8 RepoArtifactFs + `write_bytes_atomic` en sw-cycle-persist (D6) | done |
| T4 | oráculos cargo + sellado cápsulas + re-verificación Argos/DCC | done |
