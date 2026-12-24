---
feature_name: sddia-invoke
created: "2026-12-24"
updated: "2026-12-24"
process: feature
branch_name: feat/sddia-invoke
persist_ref: docs/features/sddia-invoke
pbi_ref: AUT-340
document_id: PBI-CORE-MOTOR-OLA1-SDDIA-INVOKE-BIN
execution_id: "99f6961d-999f-48a5-aa68-36d042d3ec28"
norm_ref: features-documentation-pattern
agent: tekton
phase: execution
status: implementation-complete
---

# Implementación — sddia-invoke

## Entregables de código

Crate binario `SddIA/engine/sddia-invoke`:

| Módulo | Rol |
|--------|-----|
| `src/cli.rs` | Parser manual: `--skill|--tool|--action|--nft` (XOR), `--inputs`, `--inputs-file`, `--prefer-native`; flags desconocidos fail-closed |
| `src/inputs.rs` | Precedencia fail-closed de payload; objeto JSON obligatorio |
| `src/nft_ready.rs` | Slug kebab; validación frontmatter si `SddIA/nfts/{slug}.md` existe; passthrough si catálogo ausente |
| `src/dispatch.rs` | `InvokeCapabilityRequest` + `invoke_capability`; trait `CapabilityDispatch` para tests |
| `src/lib.rs` | Salida `capsule-json-io` en stdout (sin `OrchestratorEnvelope`) |
| `src/main.rs` | Entrada del binario |
| `tests/cli_contract.rs` | Contrato CLI vía `CARGO_BIN_EXE_sddia-invoke` |

Workspace: `SddIA/Cargo.toml` — `default-members` incluye `engine/sddia-invoke` (tras `engine/sddia-aduana`). `SddIA/Cargo.lock` actualizado.

## Dependencias (AC-1)

Path-deps: `sddia-aduana`, `sddia-io`. Auxiliares: `serde`, `serde_json`, `serde_yaml` (validación FM NFT). Dev: `tempfile`.

Sin `execute-process`, sin satélites, sin cambios en `SddIA/sddia-io`.

## Build y sellado

- `cargo build -p sddia-invoke` (debug y release), `CARGO_TARGET_DIR=SddIA/target`.
- Sellado dual: `execute-process --seal-capsules --inputs-file` con `names: ["sddia-invoke"]`, `write_genome: false`, `write_witness: true`, perfiles `debug` y `release`.
- Tras alta del crate, re-sello masivo de testigos (`42` nombres) en `release` y `debug` para restaurar `KA-TOR-01` (`source_drift` por `Cargo.lock`).

## Verificación (resumen)

Ver `oracle-green.log`. `KA-TOR-01`: `binary_count == crate_count == 42`, `stale_count: 0`, `missing_count: 0`, `success: true`. `capabilities-manifest` (F5) lista `sddia-invoke`. `gate-no-env-bypass`: `ok: true`, `0` violaciones.