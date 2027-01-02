---
feature_name: sddia-qa-llm-runtime-status
created: "2027-01-02"
process: feature
branch_name: feat/sddia-qa-llm-runtime-status
persist_ref: docs/features/sddia-qa-llm-runtime-status
pbi_ref: AUT-380
execution_id: "c1f86c42-7bec-40fa-b0d1-190e4a593a55"
---

# Implementación — llm-runtime-status (AUT-380)

## Cambios

| Área | Detalle |
|------|---------|
| `SddIA/tools/sddia-qa/src/llm_runtime_status.rs` | Subcomando RO `llm-runtime-status --json`; proyecciones vía `resolve_llm_runtime` / `parse_quota_policy` |
| `SddIA/tools/sddia-qa/Cargo.toml` | Dependencia directa `sddia-aduana` |
| `capabilities_manifest.rs` | Slug, `F_JSON`, contrato `sddia.qa.llm-runtime-status.output/1.0.0` |
| `main.rs` / `lib.rs` | Wire CLI |

## Barrera P7

Sin cambios en `execute-process/src`, `sddia-core`, `sddia-io`.

## Tests

Vacunas `aut380_*` en `--lib` (v1, v2, DA-2, secretos, manifiesto).