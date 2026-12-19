---
feature_name: cognitive-memory-port
created: "2026-12-19"
updated: "2026-12-19"
process: feature
purpose: Registro de implementación — CognitiveMemoryPort DOMAIN_BLIND (AUT-298)
branch_name: feat/cognitive-memory-port
persist_ref: docs/features/cognitive-memory-port
pbi_ref: AUT-298
tracker_ref: AUT-298
execution_id: "dd88612e-8cc1-4edf-9895-793ee7cb3f78"
phase: ide-implementation
status: implemented-pre-resume
---

# Implementación — cognitive-memory-port (`AUT-298`)

## Alcance materializado

| Artefacto | Acción |
|-----------|--------|
| `SddIA/sddia-core/src/ports/cognitive_memory/mod.rs` | **Nuevo** — submódulos y reexport interno |
| `contract.rs` | `CONTRACT_ID`, `TrustTier`, `MemoryAtom`, `QueryBudget`, requests/results |
| `error.rs` | `CognitiveMemoryError` |
| `port.rs` | trait `CognitiveMemoryPort: Send + Sync` |
| `memory_mock.rs` | `InMemoryMemoryMock` (sin FS/red; truncado `max_scan` → `max_results`) |
| `version_gate.rs` | Gate SemVer (`semver` ya en crate; sin deps nuevas) |
| `memory_factory.rs` | `MemoryDiFactory`, rol `test` → `mock:in-memory-cognitive-memory` |
| `contract_suite.rs` | `run_cognitive_memory_contract_suite` + test mock |
| `SddIA/sddia-core/src/ports/mod.rs` | `pub mod cognitive_memory` (sin `pub use` global: evita colisión con `event_manager`) |
| `cycle_artifact_store/memory_mock.rs` | Ajuste clippy `ok_or` (mismo crate, aduana `-D warnings`) |

## Sin tocar

`Cargo.toml` (workspace), `sddia-io`, `sddia-core-memory`, adapters LanceDB, genoma SddIA/, `.SddIA/`.

## Invariantes

- Cero imports `lancedb` / `arrow` / `tokio` en `sddia-core`.
- `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` tras sellado (ver `oracle-green.log`).

## Evidencia

`oracle-green.log`, `run-dcc-pre-pr-validation-suite.sh` exit 0.