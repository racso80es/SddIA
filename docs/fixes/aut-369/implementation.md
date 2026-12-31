---
feature_name: aut-369
process: bug-fix
phase: execution
agent: tekton
branch_name: fix/aut-369
persist_ref: docs/fixes/aut-369
pbi_ref: AUT-369
execution_id: "412efc4a-03d6-406d-9f6f-be935341988f"
status: implemented
---

# Implementation — AUT-369 (PBI-4a)

## Cambios por defecto (spec P1–P8)

| ID | Alcance |
|----|--------|
| D1 | `CheckOutcome::is_closed` excluye `NoApto`; tests en `dto_v2/mod.rs` |
| D2 | `CheckResult::parse` acepta `NO_APLICABLE` / `NO-APLICABLE` / `NO APLICABLE`; `check_open_acs` usa `is_closed()` |
| D3 | `read_verified_narrative` + `write_envelope_only` en `fs_dual_store`; `patch_state`/`seal` con `verify_state_hash` y sin reescribir `.md`; paridad en `sddia-core` `dual_store.rs` |
| D4 | `read_validacion` v2 con `ReadMode::Full`; `check_open_acs` V2Strict fail-closed (objectives.json obligatorio, validación propagada si slot presente) |
| D5 | `RelRepoPath` Serialize/Deserialize en `sddia-core`; `EvidenceAnchor::Artifact.rel_path: RelRepoPath` |
| D6 | `RepoArtifactFs`: `RelRepoPath` + `write_bytes_atomic`; tests en `execute-process/tests/repo_artifact_fs.rs` (P7) |

## Ficheros tocados

- `SddIA/sddia-core/src/primitives/rel_repo_path.rs`
- `SddIA/sddia-core/src/ports/cycle_artifact_store/dual_store.rs`
- `SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/dto_v2/check.rs`
- `SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/dto_v2/mod.rs`
- `SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/validacion_manifest.rs`
- `SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/fs_dual_store.rs`
- `SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/read_validacion.rs`
- `SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/check_open_acs.rs`
- `SddIA/engine/execute-process/src/engine/cycle_persist/repo_artifact_fs.rs`
- `SddIA/engine/execute-process/tests/repo_artifact_fs.rs` (nuevo)

## Consumidores v2 endurecidos (fail-closed Full)

- `read_validacion` → `check_open_acs` (V2Strict), proyección manifest v2
- Cualquier op que lea validación v2 vía `FsDualArtifactStore::read(Full)` (p. ej. gates que reusan `read_validacion`)

## Notas

- Rama objetivo: `fix/aut-369` (working tree modificado; commit no solicitado en esta fase).
- `fs_patch` MCP falló (hunk mismatch); cambios en `fs_dual_store` / `check_open_acs` aplicados en el piloto materializado y reflejados en `git_status`.
