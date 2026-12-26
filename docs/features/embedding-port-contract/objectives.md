---
feature_name: embedding-port-contract
created: "2026-12-26"
updated: "2026-12-26"
process: feature
branch_name: feat/embedding-port-contract
persist_ref: docs/features/embedding-port-contract
pbi_ref: AUT-347
document_id: PBI-CORE-MEM3-P1-EMBEDDING-PORT-DI
execution_id: "31b7d05b-8abd-4711-8e7d-82bac786ec2b"
refinement_execution_id: "629283fe-e0cb-4a9b-aaec-a1e93c716070"
norm_ref: features-documentation-pattern
status: requisitos-estabilizados
mayeuta_verdict: ok
laudo: embedding-port-contract-kernel-blind-di-failclosed
phase: Estabilización de Requisitos
agents: mayeuta
depends_on: []
baseline_sha: 857d7cf2
---

# Objetivos — embedding-port-contract

## Misión

Definir en `sddia-core-memory` (`SddIA/core/memory`) y exponer por DI kernel-safe en `sddia-core` el puerto **DOMAIN_BLIND** y object-safe **`EmbeddingPort: Send + Sync`**, el descriptor inmutable **`EmbeddingDescriptor { provider, model, dim, norm }`**, el enum **`EmbeddingError`** y la suite **`embedding_contract_suite`** sin I/O. `LocalHashingEmbedder` implementa el puerto para tests `--lib` o selección explícita. La fábrica resuelve `SDDIA_EMBEDDING_PROVIDER` / `embedding.provider` con precedencia **MAN-36** y **fail-closed**.

**Por qué:** hoy el sustrato de embeddings es `EmbeddingGenerator` + `LocalHashingEmbedder` acoplado en satélite LanceDB y adaptador de átomos. No hay puerto object-safe, descriptor ni DI de embeddings. Sin este contrato, Ola 3 no puede sustituir hashing por un proveedor semántico sin contaminar el núcleo ni degradar en silencio.

## Punto objetivo

> **O-MEM3-P1:** Un consumidor obtiene `Arc<dyn EmbeddingPort>` vía la fábrica DI de `sddia-core`; `embedding_contract_suite` pasa sobre hashing sin red ni I/O; un selector ausente, desconocido o no registrado falla con `ProviderUnavailable` y **nunca** cae a hashing; `sddia-core-memory` y `sddia-core` siguen sin HTTP/ML/`tokio` y `sddia-io` no cambia.

## Alcance

| Dentro | Fuera |
|--------|-------|
| `EmbeddingPort` + `EmbeddingDescriptor` + `EmbeddingError` en `sddia-core-memory` | Cutover productivo de `lancedb-memory-adapter`, `lancedb_atoms_repo`, ingest o preferencias (Ola 3 sucesores) |
| `LocalHashingEmbedder` como `EmbeddingPort` (`local-hashing` / `sddia-local-hashing-v1` / `384` / `l2`) | Proveedor semántico HTTP/ML/ONNX |
| `embedding_contract_suite` reutilizable sin I/O | Fallback silencioso a hashing |
| Reexport + fábrica DI kernel-safe en `sddia-core` | Lectura de bóveda que meta red/`tokio` en el kernel |
| Selector `SDDIA_EMBEDDING_PROVIDER` / `embedding.provider` (MAN-36) | Reabrir `CognitiveMemoryPort` / MEM-01…05 / MEM2 |
| Conservar `EmbeddingGenerator` y `MemoryStoreError` | Diff en `sddia-io` |
| P7 Cero Engorde + invariante cápsulas | Handlers nuevos / ramas `match process_name` / deps nuevas en `execute-process` |

## Objetivos medibles

| ID | Objetivo | Criterio |
|----|----------|----------|
| **O1** | Puerto object-safe DOMAIN_BLIND + descriptor + errores | AC-1 |
| **O2** | Hashing cumple suite `< 1 ms` sin I/O | AC-2 |
| **O3** | Reexport + fábrica DI MAN-36 fail-closed | AC-3 |
| **O4** | Cero engorde núcleo / I/O / P7 | AC-4 |
| **O5** | Tests `--lib` de ambos crates en verde | AC-5 |
| **O6** | Cápsulas saneadas (invariante, sin conteo mágico) | AC-6 |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1** | `EmbeddingPort` es object-safe (`Arc<dyn EmbeddingPort>`), `Send + Sync` y DOMAIN_BLIND, con `embed_text`, `embed_batch`, `descriptor() -> EmbeddingDescriptor { provider, model, dim, norm }` y `EmbeddingError::{ModelMismatch, DimensionMismatch, EmptyInput, ProviderUnavailable, InvalidResponse}` tipados. |
| **AC-2** | `LocalHashingEmbedder` implementa `EmbeddingPort` (`sddia-local-hashing-v1`, `dim: 384`, `norm: "l2"`) y `embedding_contract_suite(&LocalHashingEmbedder)` pasa en verde en `< 1 ms` sin red ni I/O. |
| **AC-3** | `SddIA/sddia-core` reexporta el puerto, descriptor, errores y suite contractual, y expone la fábrica DI kernel-safe por selector `SDDIA_EMBEDDING_PROVIDER` / `embedding.provider` bajo precedencia MAN-36 con comportamiento fail-closed (sin fallback silencioso a hashing ante proveedor desconocido, ausente o fallido). |
| **AC-4** | `SddIA/core/memory/Cargo.toml` y `SddIA/sddia-core/Cargo.toml` mantienen `0` dependencias HTTP/red/ML/`tokio`; `git diff origin/main -- SddIA/sddia-io/` es vacío (`0 B`); `0` handlers nuevos, `0` ramas nuevas en `match process_name` y `0` deps nuevas en `execute-process` (Checklist P7 «Cero Engorde»). |
| **AC-5** | `RUSTFLAGS="-Dwarnings" cargo test --manifest-path SddIA/Cargo.toml -p sddia-core-memory -p sddia-core --lib` pasa en verde para la suite contractual y tests de fábrica DI. |
| **AC-6** | En implementación, compilación selectiva `-p` de los binarios dependientes de `sddia-core-memory` en `CARGO_TARGET_DIR=SddIA/target`, resellado en `release` y `profile: "debug"` con `execute-process --seal-capsules --inputs-file`, y `sddia-qa verify-compiled-capsules --json` en verde con `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` antes de DCC. |

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Tracker | **AUT-347** (Linear, proyecto `core`) |
| Semilla | **PBI-CORE-MEM3-P1-EMBEDDING-PORT-DI** refinada (`refine-item` `629283fe-…`, verdict `refined`) |
| Hueco vivo | `0` `EmbeddingPort`; hashing directo en satélite y átomos |
| Espejo DI | `MemoryDiFactory` + reexport `ports/cognitive_memory` |
| Precedencia | `memory_provider_resolve.rs` (MAN-36) — no hay clave embedding hoy |
| Clarificaciones | `clarify.md` (laudos L-*; veredicto **ok**) |
| Continuidad | Dedalo: `spec.md` / `plan.md` |
| `execution_id` | `31b7d05b-8abd-4711-8e7d-82bac786ec2b` |
| Baseline DoR | `857d7cf2` |

## No objetivos

- Recablear call-sites productivos de hashing al nuevo puerto (sucesores Ola 3).
- Introducir proveedor semántico, HTTP, ML u ONNX.
- Fallback implícito a `LocalHashingEmbedder`.
- Mutar `sddia-io`, reabrir `CognitiveMemoryPort` o absorber MEM-02…05 / MEM2.
- Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos.

## Dependencias

Ninguna bloqueante (`depends_on: []`).
SSOT de espejo: `ports/cognitive_memory`, `MemoryDiFactory`, `memory_provider_resolve.rs`, `capability-bindings.md`.
Norma `features-documentation-pattern`.
Clarificaciones canónicas: `clarify.md`.

## Nota de implementación (plan Dedalo / Tekton)

Blast radius declarado en semilla (compilar `-p`, sin `--workspace`, `CARGO_TARGET_DIR=SddIA/target`): `email-watcher`, `event-bus-audit`, `event-watcher`, `execute-process`, `github-bridge-watcher`, `iota-publish-relay`, `kalma2-bridge`, `lancedb-memory-adapter`, `linear-bridge-watcher`, `repo-retention-purger`, `sddia-qa`, `sddia-workspace-server`, `sw-cycle-persist`, `telegram-watcher`. El oráculo de cierre de cápsulas es el invariante AC-6, no un conteo numérico fijo.

## Ley aplicada

- Norma `features-documentation-pattern` (un `.md` por fase + frontmatter)
- Proceso `feature`; Git exclusivamente vía `skill:git-manager`
- Jerarquía: Acción → Agente → Skill → Tools
- Tracker Linear: cierre documental sin fichero nuevo en `docs/todos/`
- Clarificaciones canónicas: `clarify.md`
