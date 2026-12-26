---
feature_name: embedding-port-contract
created: "2026-12-26"
process: feature
branch_name: feat/embedding-port-contract
persist_ref: docs/features/embedding-port-contract
pbi_ref: AUT-347
agent: tekton
execution_id: "31b7d05b-8abd-4711-8e7d-82bac786ec2b"
---

# Implementación — AUT-347 (embedding-port-contract)

## T1 — Contrato en `sddia-core-memory`

- Módulo `SddIA/core/memory/src/embedding/`: `EmbeddingDescriptor`, `EmbeddingError`, trait `EmbeddingPort` (default `embed_batch`), `embedding_contract_suite`, constante `EMBEDDING_PROVIDER_LOCAL_HASHING`.
- `lib.rs`: `pub mod embedding` + reexports públicos; `EmbeddingGenerator` / `MemoryStoreError` intactos.

## T2 — Hashing como puerto + suite

- `impl EmbeddingPort for LocalHashingEmbedder` en `inference_binding.rs` (mapeo a `EmbeddingError`; legado `MemoryStoreError` sin cambios).
- Test `suite_passes_on_local_hashing` con `Instant` &lt; 1 ms.

## T3 — Reexport + `EmbeddingDiFactory`

- `SddIA/sddia-core/src/ports/embedding/`: reexport wire + `EmbeddingDiFactory` / `EmbeddingProviderLayers` (MAN-36 inyectado, fail-closed).
- `ports/mod.rs`: `pub mod embedding;` sin glob.

## T4 — Verificación

- Clippy `-D warnings` en `sddia-core-memory` + `sddia-core`.
- Build `-p` blast radius (14 binarios) release + debug; sellado testigo release/debug.
- KA-TOR-01: `verify-compiled-capsules` → `42/42`, `stale_count: 0`, `success: true` (incluye rebuild `sddia-artifacts` / `sddia-invoke` por drift).
- Ajustes clippy mínimos en `cycle_artifact_store` (desbloqueo gate, sin cambio semántico).

## Touchpoints producto

| Ruta | Rol |
|------|-----|
| `SddIA/core/memory/src/embedding/**` | Contrato + suite + tests AC-1/AC-2 |
| `SddIA/core/memory/src/lib.rs` | Reexports |
| `SddIA/core/memory/src/services/inference_binding.rs` | `EmbeddingPort` hashing |
| `SddIA/sddia-core/src/ports/embedding/**` | Reexport + fábrica + tests AC-3/AC-4 |
| `SddIA/sddia-core/src/ports/mod.rs` | Módulo embedding |
| `SddIA/sddia-core/src/ports/cycle_artifact_store/{contract_suite,dual_store}.rs` | Clippy gate (no funcional) |

Fuera de alcance respetado: sin cutover satélite/átomos; sin fila binding embedding; `sddia-io` diff vacío vs `origin/main`.