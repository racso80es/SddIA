---
feature_name: sw-cycle-persist-v2
created: "2026-12-22"
updated: "2026-12-22"
process: feature
branch_name: feat/sw-cycle-persist-v2
persist_ref: docs/features/sw-cycle-persist-v2
pbi_ref: AUT-327
tracker_ref: AUT-327
execution_id: "6a565ad5-39e4-494f-9ff6-c406ec07406b"
refinement_execution_id: "4612f480-bed3-432c-ac07-2f94108c8384"
norm_ref: features-documentation-pattern
architecture_ref: SDDIA-ARTIFACTS-ARCH-PRINCIPLES v1.3.0 (Ola 2 Dominio)
epic: FORJA-PERSISTENCIA-V2-BLOQUE1
status: requisitos-estabilizados
mayeuta_verdict: ok
laudo: sw-cycle-persist-v2-ola2-dominio
phase: Estabilización de Requisitos
agents: mayeuta
depends_on:
  - AUT-326
---

# Objetivos — sw-cycle-persist-v2

## Misión

Evolucionar el **Piso 2** (`sw-cycle-persist`, cápsula homónima y schemas de dominio) a **Persistencia de Artefactos v2** (Ola 2 Dominio, **AUT-327**), consumiendo las primitivas Core de **AUT-326** (`DualArtifactStore`, `RelRepoPath`, integridad fail-closed, escritura atómica) sin reabrir ese contrato ni filtrar tipos de dominio hacia `sddia-core`.

**Por qué:** AUT-326 dejó Piso 1 ciego con store dual, hashes e integridad. El crate de dominio sigue en manifiestos v1 permisivos (`criteria` opcional, `CheckEntry.result` como `String`, sin `deny_unknown_fields` ni `integrity`); la cápsula acepta envelopes sin `meta`, despacha 5 ops v1 por `&str` y escribe con `std::fs::write`; `sddia-qa` solo verifica los 4 schemas v1 de ciclo. Sin este corte, Ola 2 no tiene DTOs estrictos, paridad `schemars` ni operaciones duales verificables, y el riesgo es mezclar épocas v1/v2 o reabrir Core.

## Punto objetivo

> **O-AUT-327:** Los cuatro artefactos duales v2 tienen DTOs estrictos, JSON Schema `schemars` y paridad en CI; la cápsula opera `read`/`write`/`patch_state`/`seal`/`validate` con `meta` 2.0 y escritura atómica; históricos v1 se leen en solo lectura; mezcla v1/v2 falla cerrado; cápsulas cierran sin conteo mágico de binarios.

## Alcance

| Dentro | Fuera |
|--------|-------|
| DTOs v2 de `objectives`, `plan`, `execution`, `validacion` (`schema_version: "2.0.0"`, `deny_unknown_fields`) | Reabrir `DualArtifactStore` o mutar `sddia-core` salvo consumo de helpers ya entregados |
| `PersistRef` endurecido vía `RelRepoPath`; `GitSha40` | Introducir `PersistRef` / `GitSha40` / `docs/` en Shared Kernel |
| `CheckOutcome` + `EvidenceAnchor`; `criteria` obligatorio en `objectives.json` v2 | Firmas Rust literales de payload `plan`/`execution` (las cierra Dedalo) |
| `derived` vía `DerivableState`; `integrity` fail-closed; sello convergente | Autocorregir `derived` o degradar mismatch a warn |
| JSON Schema `schemars` + registro en `verify-contracts-parity` | Migrar `execute-process`, hooks `pre-push` u otros consumidores a pares v2 |
| Ops v2 de cápsula + `meta` obligatorio + `enum` tipado + escritura atómica | Persistencia de `SDDIA-ARTIFACTS-ARCH-PRINCIPLES` bajo `docs/` |
| Lector v1 RO; `MixedSchemaVersion` ante mezcla | Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos |
| Conservar ops v1 para el camino histórico / clientes no migrados | Pares `.json` en este expediente de estabilización |

## Objetivos medibles

| ID | Objetivo | Criterio |
|----|----------|----------|
| **O1** | DTOs v2 estrictos y `PersistRef` endurecido | AC-1 |
| **O2** | `derived` + integridad fail-closed | AC-2 |
| **O3** | Schemas `schemars` y paridad CI | AC-3 |
| **O4** | Cápsula v2 con `meta` y escritura atómica | AC-4 |
| **O5** | Compatibilidad histórica v1 RO | AC-5 |
| **O6** | Suite y tests de crates en verde | AC-6 |
| **O7** | Cápsulas saneadas | AC-7 |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1** | Los 4 artefactos duales v2 (`objectives`, `plan`, `execution`, `validacion`) disponen de DTOs estrictos (`schema_version: "2.0.0"`, `deny_unknown_fields`), `PersistRef` apoyado en `RelRepoPath`, `CheckOutcome` + `EvidenceAnchor`, y `criteria` obligatorio en `objectives.json` v2. |
| **AC-2** | `derived` se recalcula vía `DerivableState` (`DerivedMismatch` ante divergencia); el bloque `integrity` es fail-closed; `sealed.payload_sha256` converge con `integrity.state_sha256`. |
| **AC-3** | Existen JSON Schema `schemars` de los 4 artefactos v2 en `SddIA/contracts/` y `sddia-qa verify-contracts-parity --json` cierra con `0` errores, conservando el catálogo v1 de ciclo. |
| **AC-4** | La cápsula implementa `read` (`state_only`/`narrative_only`/`full`), `write`, `patch_state`, `seal` y `validate`; exige `meta` 2.0; deserializa `request` sobre `enum` tipado; escribe de forma atómica vía `sddia-core`. |
| **AC-5** | Expedientes históricos sin los 4 `.json` se leen en v1 solo lectura bajo `docs/{features,fixes,refactors,refactor}/`; la mezcla v1/v2 produce `MixedSchemaVersion`; no hay migración en caliente. |
| **AC-6** | La suite cubre ops v2, errores fail-closed (`DerivedMismatch`, `PairIncomplete`, `StateIntegrityMismatch`, `NarrativeIntegrityMismatch`, `MixedSchemaVersion`), rechazo de `meta` ausente y fixtures v1 RO. `cargo test` en `sw-cycle-persist`, `sw-cycle-persist-capsule`, `sddia-io` y `sddia-qa` en verde. |
| **AC-7** | `sddia-qa verify-compiled-capsules --json` con `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. |

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Tracker | **AUT-327** (Linear; canal `.SddIA/state/tracker-outbound/AUT-327.jsonl`) |
| Semilla | Kaizen refinada (`refine-item` `4612f480-…`, verdict `refined`, `open_questions: []`) |
| Dependencia | **AUT-326** / `dual-artifact-store-core` — `validacion.md` global **APTO** |
| Hueco vivo | Piso 2 v1 permisivo; cápsula sin `meta` obligatorio ni ops duales; schemas v2 de dominio ausentes |
| Baseline de semilla | `39bf78cb` |
| Clarificaciones | `clarify.md` (laudos L-*; veredicto **ok**) |
| Continuidad | Dedalo: `spec.md` / `plan.md` |
| `execution_id` | `6a565ad5-39e4-494f-9ff6-c406ec07406b` |
| `persist_ref` tipado | `docs/features/sw-cycle-persist-v2` (`PersistKind::Feature`) |

## No objetivos

- Reabrir primitivas Core de AUT-326 o el puerto `CycleArtifactStorePort`.
- Migrar consumidores (`execute-process`, `sddia-qa` de ciclo v1, `pre-push`) a pares v2.
- Mutar o migrar en caliente expedientes históricos v1.
- Aplicar ya pares `.json` en este expediente de estabilización: `clarify.md` y `objectives.md` siguen el patrón `.md` vigente de este directorio v1.
- Persistir la spec constitucional bajo `docs/`.
- Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos.

## Dependencias

- **AUT-326** (Ola 1 Core) — cerrada APTO; `RelRepoPath`, `DualArtifactStore`, integridad fail-closed, `write_json_atomic`.
- Contexto ya en `main`: MAN-60 / crate `sw-cycle-persist` v1 / cápsula de 5 ops.
- SSOT: `process/feature.md`, `features-documentation-pattern.md` 1.3.0, `capsule-json-io` 2.0.
- Norma `features-documentation-pattern`.
- Clarificaciones canónicas: `clarify.md`.

## Ley aplicada

- Norma `features-documentation-pattern` (un `.md` por fase + frontmatter)
- Proceso `feature`; Git exclusivamente vía `skill:git-manager`
- Jerarquía: Acción → Agente → Skill → Tools
- Tracker Linear: cierre documental sin fichero nuevo en `docs/todos/`
- Clarificaciones canónicas: `clarify.md`
- Materialización del piloto solo vía MCP `sddia-workspace-server`
