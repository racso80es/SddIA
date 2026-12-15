---
feature_name: friction-taxonomy-validacion-manifest-bullets
created: "2026-12-15"
updated: "2026-12-15"
process: feature
branch_name: feat/friction-taxonomy-validacion-manifest-bullets
persist_ref: docs/features/friction-taxonomy-validacion-manifest-bullets
document_id: PBI-CORE-FRICTION-TAXONOMY-VALIDACION-MANIFEST-BULLETS
tracker_ref: AUT-253
execution_id: "9d712939-9521-46a5-a5f7-7643b0a03195"
agent: tekton
verdict: ok
status: complete
phases_closed:
  - ola0-red-oracles
  - map-friction-matchers
  - lib-tests-aut253
  - seal-verify-close
---

# Ejecución — AUT-253

| Fase | Estado |
|------|--------|
| ola0-red-oracles | closed — corpus en rollup `2026-12-14` (`ValidacionManifest: missing field \`result\`` y bullet `- Desbloqueo: Shell…`); test `aut253_validacion_manifest_and_bullet_shell` materializado |
| map-friction-matchers | closed — `map_friction_code` en `execution_telemetry_contracts.rs` |
| lib-tests-aut253 | closed — `cargo test -p sddia-io --lib`: 36 passed, 0 failed |
| seal-verify-close | closed — release `-p` + `--seal-capsules` `count_ok: 9`; `verify-compiled-capsules` `binary_count == crate_count == 41`, `stale_count: 0`, `missing_count: 0`, `success: true` |

## Oráculo `--lib`

Evidencia en disco: `oracle-green.log` (mismo `persist_ref`).

`CARGO_TARGET_DIR=SddIA/target`, `RUSTFLAGS="-D warnings"`, `cargo test --manifest-path SddIA/Cargo.toml -p sddia-io --lib`.

Verdes: `aut253_validacion_manifest_and_bullet_shell`, `aut225_four_prefixes_and_edges`, `aut227_five_friction_cubets_and_precedence`, `aut245_three_unclassified_rollup_buckets`.

## Release y sello

Paquetes `-p`: `sddia-io`, `email-watcher`, `event-watcher`, `execute-process`, `github-bridge-watcher`, `iota-publish-relay`, `kalma2-bridge`, `sddia-qa`, `sddia-workspace-server`, `telegram-watcher`.

`--seal-capsules` con `write_genome: false`, `write_witness: true`, `count_err: 0`, `count_ok: 9`, `profile: release`.
