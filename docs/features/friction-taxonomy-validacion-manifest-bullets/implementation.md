---
feature_name: friction-taxonomy-validacion-manifest-bullets
created: "2026-12-15"
process: feature
branch_name: feat/friction-taxonomy-validacion-manifest-bullets
persist_ref: docs/features/friction-taxonomy-validacion-manifest-bullets
document_id: PBI-CORE-FRICTION-TAXONOMY-VALIDACION-MANIFEST-BULLETS
tracker_ref: AUT-253
execution_id: "9d712939-9521-46a5-a5f7-7643b0a03195"
agent: tekton
---

# Implementation — AUT-253

| Área | Cambio |
|------|--------|
| `SddIA/sddia-io/src/execution_telemetry_contracts.rs` | Tras `validacion parse:`: `starts_with("ValidacionManifest:")` → `YamlFrontmatterInvalid`. Ramal Shell: `contains("Shell Rejected")` **o** (`starts_with("- Desbloqueo:")` ∧ `contains("Shell")`) → `HeadlessShellDenied`. Test `aut253_validacion_manifest_and_bullet_shell` (VM + bullet + `custom_noise` + smoke AUT-245/AUT-225). |
| `execution_telemetry_build.rs` | Sin cambio (L-EXTRACT). |
| Schema / `FrictionCodeDto` | Sin cambio (L-SCOPE-OUT). |
| `validacion_manifest.rs` | Sin cambio (L-SOURCE-MSG). |

## ACs oraculados

| ID | Evidencia |
|----|-----------|
| AC-VM | `aut253_validacion_manifest_and_bullet_shell` verde: prefijo `ValidacionManifest:` → `YamlFrontmatterInvalid`, `raw_code` intacto |
| AC-BULLET | mismo test: `- Desbloqueo:` con `Shell` → `HeadlessShellDenied`, `raw_code` intacto |
| AC-NONREG | `aut225_four_prefixes_and_edges`, `aut227_five_friction_cubets_and_precedence`, `aut245_three_unclassified_rollup_buckets` y `custom_noise` → `Unclassified` verdes en el mismo `--lib` |
| AC-LIB | `cargo test -p sddia-io --lib`: 36 passed, 0 failed |
| AC-KA-TOR-01 | `verify-compiled-capsules --json`: `binary_count` 41, `crate_count` 41, `stale_count` 0, `missing_count` 0, `success` true |
