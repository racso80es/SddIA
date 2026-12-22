---
feature_name: dual-artifact-store-core
created: "2026-12-22"
updated: "2026-12-22"
process: feature
branch_name: feat/dual-artifact-store-core
persist_ref: docs/features/dual-artifact-store-core
pbi_ref: AUT-326
tracker_ref: AUT-326
execution_id: "2baa3ed9-ac20-4c13-afe0-939b44bc38b4"
refinement_execution_id: "d4bc4f7c-d281-4fb9-84fc-bb71eb51d85d"
norm_ref: features-documentation-pattern
architecture_ref: SDDIA-ARTIFACTS-ARCH-PRINCIPLES v1.3.0 (Ola 1 Core)
epic: FORJA-PERSISTENCIA-V2-BLOQUE1
status: requisitos-estabilizados
mayeuta_verdict: ok
laudo: dual-artifact-store-core-ola1-domain-blind
phase: Estabilización de Requisitos
agents: mayeuta
depends_on: []
---

# Objetivos — dual-artifact-store-core

## Misión

Implementar en **`sddia-core`**, con **`DOMAIN_BLIND == true`**, la base contractual y operativa de Persistencia de Artefactos v2 (Ola 1 Core) para **AUT-326**: primitiva hermana **`DualArtifactStore`**, contenedor **`ArtifactEnvelope<P, D>`**, integridad RFC 8785 + `sha2`, tipo **`RelRepoPath`**, **`write_json_atomic`** con guarda RAII, doble in-memory, **`contract_suite`**, **`CycleArtifactStoreDiFactory`** y enmienda genómica de **`features-documentation-pattern`** que autorice los cuatro pares `.json + .md` solo en `schema_version: "2.0.0"`.

**Por qué:** MAN-60 dejó `CycleArtifactStorePort` con cuatro operaciones de ciclo y DTOs agnósticos, y `sw-cycle-persist` como Piso 2 de `.md`. El kernel aún carece de primitiva dual universal, de hashing de integridad, de `RelRepoPath` anti-DA-2, de escritura atómica unificada y de suite/factory. La norma documental vigente prohíbe `.json` paralelos, de modo que la arquitectura v1.3.0 no puede adoptarse. Sin este corte, Ola 2 no tiene Piso 1 ciego sobre el que persistir pares verificables.

## Punto objetivo

> **O-AUT-326:** En `sddia-core`, un store dual agnóstico lee/escribe/valida pares con integridad fail-closed, rutas relativas léxicas y escritura atómica RAII; el puerto de ciclo previo permanece intacto; la suite y la factory cubren el mock in-memory; la norma documental autoriza los cuatro pares v2; las cápsulas cierran sin conteo mágico de binarios.

## Alcance

| Dentro | Fuera |
|--------|-------|
| Trait hermano `DualArtifactStore` + `ArtifactEnvelope` / `IntegrityBlock` / `DerivableState` | Extender o sustituir `CycleArtifactStorePort` |
| Cinco operaciones: `read` / `write` / `patch_state` / `seal` / `validate` | Firmas Rust literales en esta parada (las cierra Dedalo) |
| Errores tipados nuevos fail-closed, preservando los tres actuales | Autocorrección de `derived` o degradar mismatch a `warn` |
| `RelRepoPath` léxico; `Sha256Digest` distinto de Git SHA; `ArtifactRef` opaco | Confinamiento físico por symlink dentro del kernel |
| `write_json_atomic` en `sddia-core` con RAII, `sync_all`, rename y `.tmp` `<= 128 B` | Migrar consumidores (`pr_cycle_proofs`, `eda_bus_topology`, `daemons`, `ecosystem-health`, `sddia-daemon-runtime`) |
| JCS RFC 8785 + `sha2` (`sha256:<hex>`) | Adaptador de disco `ArtifactFsPort` (Ola 2) |
| `InMemoryCycleArtifactStore` de ambos traits + `contract_suite` + `CycleArtifactStoreDiFactory` | Cambios en `sddia-io`, `lancedb-memory-adapter`, `sw-cycle-persist` |
| XOR de par y regla binaria v1/v2 | Persistencia de `SDDIA-ARTIFACTS-ARCH-PRINCIPLES` bajo `docs/` |
| Enmienda genómica de la norma: 4 pares v2; `clarify`/`spec`/`implementation` solo `.md` | Corte A, PBI-3, contraste AUT-285/286/288 |
| Invariante cápsulas post-forja (sin número mágico) | Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos |

## Objetivos medibles

| ID | Objetivo | Criterio |
|----|----------|----------|
| **O1** | Primitivas duales y helpers en kernel ciego | AC-1 |
| **O2** | Trait hermano + mock dual + suite + factory | AC-2 |
| **O3** | Suite cubre errores tipados, roundtrip y anti-traversal | AC-3 |
| **O4** | `--lib` verde con oráculo de `.tmp` | AC-4 |
| **O5** | Cápsulas saneadas | AC-5 |
| **O6** | Norma documental enmendada por vía genómica | AC-6 |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1** | El 100 % de las primitivas de persistencia dual, hashing RFC 8785 + `sha2`, `RelRepoPath` y `write_json_atomic` con RAII residen en `sddia-core` con `DOMAIN_BLIND == true` y cero imports de dominio. |
| **AC-2** | `DualArtifactStore` es trait hermano aditivo; `CycleArtifactStorePort` permanece intacto; `InMemoryCycleArtifactStore` implementa ambos; existen `contract_suite` y `CycleArtifactStoreDiFactory`. |
| **AC-3** | `contract_suite` cubre `DerivedMismatch`, `PairIncomplete`, `StateIntegrityMismatch`, `NarrativeIntegrityMismatch` y `MixedSchemaVersion`, roundtrip atómico y rechazo anti-DA-2 / anti-traversal sobre `InMemoryCycleArtifactStore`. |
| **AC-4** | `cargo test -p sddia-core --lib` en verde: tests en memoria `< 1 ms` por caso; disco real únicamente en tests `TempDir` de `write_json_atomic`, con aserción de sufijo `.tmp` de longitud `<= 128 B`. |
| **AC-5** | `sddia-qa verify-compiled-capsules --json` con `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. |
| **AC-6** | La enmienda de `SddIA/library/norms/features-documentation-pattern.md` autoriza los 4 pares `.json + .md` solo para `schema_version: "2.0.0"`, mantiene `clarify`, `spec` e `implementation` como solo `.md`, preserva históricos v1, alinea la versión de norma (`1.0.0` / `v1.2.0`) y actualiza `hash_signature`. |

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Tracker | **AUT-326** (Linear; canal `.SddIA/state/tracker-outbound/AUT-326.jsonl`) |
| Semilla | Kaizen refinada (`refine-item` `d4bc4f7c-…`, verdict `refined`, Q1–Q5 cerradas) |
| Contexto Ola previa | **MAN-60** APTO: `CycleArtifactStorePort` + crate `sw-cycle-persist` |
| Hueco vivo | Puerto de ciclo sin primitiva dual, sin suite/factory, sin `RelRepoPath`; `write_json_atomic` duplicada; norma prohíbe `.json` de fase |
| Dependencias de crate | `sddia-core` aún sin `sha2`/`hex`/JCS; lock ya trae `sha2`/`digest`/`hex`; sin crate RFC 8785 |
| Baseline de semilla | `39bf78cb`; pre-refine locked `d43780b7` |
| Clarificaciones | `clarify.md` (laudos L-*; veredicto **ok**) |
| Continuidad | Dedalo: `spec.md` / `plan.md` |
| `execution_id` | `2baa3ed9-ac20-4c13-afe0-939b44bc38b4` |

## No objetivos

- Reabrir el puerto de ciclo Ola 1 ni el crate `sw-cycle-persist` más allá de no romperlos.
- Implementar el adaptador real de disco o migrar consumidores de escritura atómica.
- Introducir tipos de dominio (`PersistRef`, `GitSha40`, YAML, rutas `docs/`) en `sddia-core`.
- Aplicar ya pares `.json` en este expediente de estabilización: `clarify.md` y `objectives.md` siguen el patrón v1 vigente.
- Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos.

## Dependencias

- `depends_on: []` según semilla refinada.
- Contexto ya en `main`: MAN-60 / `CycleArtifactStorePort` / `sw-cycle-persist`.
- SSOT: `process/feature.md`, puerto `cycle_artifact_store`, `features-documentation-pattern.md`, `cumulo.paths.json`.
- Norma `features-documentation-pattern`.
- Clarificaciones canónicas: `clarify.md`.

## Ley aplicada

- Norma `features-documentation-pattern` (un `.md` por fase + frontmatter)
- Proceso `feature`; Git exclusivamente vía `skill:git-manager`
- Jerarquía: Acción → Agente → Skill → Tools
- Tracker Linear: cierre documental sin fichero nuevo en `docs/todos/`
- Clarificaciones canónicas: `clarify.md`
- Materialización del piloto solo vía MCP `sddia-workspace-server`
