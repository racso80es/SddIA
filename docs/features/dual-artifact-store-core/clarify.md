---
feature_name: dual-artifact-store-core
created: "2026-12-22"
updated: "2026-12-22"
process: feature
purpose: Estabilización Mayeuta — AUT-326 Ola 1 Core DOMAIN_BLIND DualArtifactStore, ArtifactEnvelope, RFC 8785, RelRepoPath y enmienda documental
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/dual-artifact-store-core
persist_ref: docs/features/dual-artifact-store-core
pbi_ref: AUT-326
tracker_ref: AUT-326
execution_id: "2baa3ed9-ac20-4c13-afe0-939b44bc38b4"
refinement_execution_id: "d4bc4f7c-d281-4fb9-84fc-bb71eb51d85d"
norm_ref: features-documentation-pattern
architecture_ref: SDDIA-ARTIFACTS-ARCH-PRINCIPLES v1.3.0 (Ola 1 Core)
epic: FORJA-PERSISTENCIA-V2-BLOQUE1
mayeuta_verdict: ok
laudo: dual-artifact-store-core-ola1-domain-blind
open_decisions: 0
depends_on: []
---

# Clarificación — dual-artifact-store-core

Transcript Mayeuta (2026-12-22). Fase **Estabilización de Requisitos** del proceso `feature`.
Semilla refinada: tracker **AUT-326** (`refine-item` `d4bc4f7c-d281-4fb9-84fc-bb71eb51d85d`, verdict `refined`, `open_questions: []`).
Provider Linear: sin copia nueva bajo `docs/todos/`. Canal leído: `.SddIA/state/tracker-outbound/AUT-326.jsonl`.
Baseline de semilla: `39bf78cb`; verificación pre-refinamiento locked `main @ d43780b7`. Workspace-init recreó rama `feat/dual-artifact-store-core` desde `main`; `git_status` vía `skill:git-manager` muestra únicamente `?? docs/features/dual-artifact-store-core/`.
Esta parada: `clarify.md` + `objectives.md` en patrón v1 vigente (solo `.md`); diseño Dedalo después. La enmienda de pares `.json + .md` es entrega de la feature, no licencia de esta fase.

---

## D0 — Apertura formal

| Pregunta | Decisión |
|----------|----------|
| Proceso | `feature` |
| `feature_name` | `dual-artifact-store-core` |
| Rama | `feat/dual-artifact-store-core` |
| `persist_ref` | `docs/features/dual-artifact-store-core` (PersistKind::Feature) |
| Tracker | **AUT-326** (Linear) |
| Épica | `FORJA-PERSISTENCIA-V2-BLOQUE1` |
| Spec constitucional | `SDDIA-ARTIFACTS-ARCH-PRINCIPLES` v1.3.0 (Ola 1 Core); persistencia de esa spec bajo `docs/` fuera de alcance |
| `execution_id` | `2baa3ed9-ac20-4c13-afe0-939b44bc38b4` |
| Refine previo | `d4bc4f7c-d281-4fb9-84fc-bb71eb51d85d` — DoR feature cerrado (Q1–Q5) |
| Dependencias | `depends_on: []`. Contexto vivo: MAN-60 (`CycleArtifactStorePort` + `sw-cycle-persist`) ya APTO; no se reabre |
| Stop planning | esta parada: estabilización; Dedalo produce `spec.md` / `plan.md` |

**Toll:** un `persist_ref`, un PR.

---

## D1 — Estado actual (Filtro A, no narrativa)

| Hecho | Evidencia |
|-------|-----------|
| Proceso `feature` reparte fases: estabilización → `agent:mayeuta` (`clarify.md`/`objectives.md`); diseño → `agent:dedalo` (consume cuerpo de `objectives.md` como `refined_requirements`) | `SddIA/library/codexes/codex-software-engineering/process/feature.md` |
| `CycleArtifactStorePort` expone 4 ops Ola 1: `resolve_ref`, `get_criteria_state`, `get_validation_verdict`, `record_scope_trim` | `SddIA/sddia-core/src/ports/cycle_artifact_store/port.rs` |
| `CycleArtifactStoreError` tiene 3 variantes: `NotFound`, `InvalidRequest`, `Storage` | `error.rs` |
| El directorio del puerto contiene solo `mod.rs`, `port.rs`, `error.rs`, `contract.rs`, `memory_mock.rs`. Ausentes: `DualArtifactStore`, `ArtifactEnvelope`, `IntegrityBlock`, `DerivableState`, `RelRepoPath`, `Sha256Digest`, `contract_suite`, `CycleArtifactStoreDiFactory` | listado MCP del directorio + lectura de módulos |
| `contract.rs` declara DTOs agnósticos; comentario «DTOs agnósticos — cero dominio SE (sin paths docs/, YAML, Git/SHA)»; `ArtifactRef` opaco (`id: String`); contrato `sddia.cycle.artifact-store` `1.0.0` | `contract.rs` |
| `InMemoryCycleArtifactStore` implementa solo `CycleArtifactStorePort` | `memory_mock.rs` |
| `sddia-core` declara `DOMAIN_BLIND: bool = true`. `Cargo.toml` depende de `sddia-core-memory`, `sddia-io`, `semver`, `serde`, `serde_json`, `thiserror`; sin `sha2`, `hex` ni crate JCS. Dev-dep `tempfile` | `lib.rs`, `Cargo.toml` |
| `SddIA/Cargo.lock` ya contiene `sha2` `0.10.9` y `0.11.0`, `digest` `0.10.7` y `0.11.3`, `hex` `0.4.3`. Ausentes crates `jcs` / `serde_jcs` / `json-canon` / `rfc8785` | lectura `SddIA/Cargo.lock` |
| `event_manager` publica `contract_suite` + `EventManagerDiFactory`; `cognitive_memory` publica `contract_suite` + `MemoryDiFactory`. El puerto de ciclo no replica ese patrón | `ports/event_manager/mod.rs`, `ports/cognitive_memory/mod.rs` |
| `write_json_atomic` está duplicada y heterogénea: `pr_cycle_proofs.rs` (temp `.json.tmp` + rename, sin `sync_all` ni RAII); `eda_bus_topology.rs` (misma forma); `daemons.rs` (escribe el path final, sin temp); `ecosystem-health` (temp + `sync_all` + rename, sin RAII Drop); `sddia-daemon-runtime` (temp + rename, sin `sync_all` ni RAII) | lecturas MCP de esos módulos |
| Norma canónica única: `SddIA/library/norms/features-documentation-pattern.md` (`cumulo.paths.json` `v1.17.0`, `directories.library_norms`). `SddIA/norms/features-documentation-pattern.md` ausente. Frontmatter `version: "1.0.0"`; cuerpo cita `v1.2.0`. Prohíbe artefactos `.json` paralelos a los `.md` de fase | lectura de norma + Cúmulo |
| Piso 2 ya existe: crate `sw-cycle-persist` (`PersistRef`, `GitSha40`, `ArtifactFsPort`, `GitRevResolverPort`) y adaptadores `execute-process` `engine/cycle_persist/`. Escritura actual materializa `.md` (`objectives.md`, `validacion.md`) | `sw-cycle-persist/src/lib.rs`, `cycle_persist/write.rs` |
| MAN-60 `validacion.md` global **APTO** (2026-12-02): Core `DOMAIN_BLIND` + `CycleArtifactStorePort` | `docs/features/man-60-sw-cycle-persist-architecture/validacion.md` |
| Consumidores directos de `sddia-core` no entran en el build WASI: exclusiones `event-bus-audit`, `repo-retention-purger`, `sddia-qa`, `sddia-workspace-server`, `kalma2-bridge` | `SddIA/scripts/qa/build-wasi-capsules.sh` |
| `event_manager/contract.rs` ya usa `std::fs` sin `cfg` wasm especial | lectura del contrato |
| Spec `SDDIA-ARTIFACTS-ARCH-PRINCIPLES` no está materializada bajo `docs/` ni `SddIA/principles/` del piloto; la semilla la sitúa en SDDIA Librería (externa) | listados MCP |
| Canal tracker | `.SddIA/state/tracker-outbound/AUT-326.jsonl` (refine-item + lifecycle feature) |
| Semilla canónica | `.SddIA/workspaces/refine-item/d4bc4f7c-d281-4fb9-84fc-bb71eb51d85d/item.refined.md` |

---

## D2 — Fisuras / tentaciones (triadas)

| ID | Tentación | Clasificación | Resolución |
|----|-----------|---------------|------------|
| L-01 | Extender o sustituir `CycleArtifactStorePort` con las ops duales | *Breaking change de ciclo* | **L-SIBLING** — `DualArtifactStore` es trait hermano aditivo; el puerto de ciclo permanece intacto. |
| L-02 | Meter `docs/`, YAML, Git, `PersistRef` o SHA Git en `sddia-core` | *Contaminación de Shared Kernel* | **L-BLIND** — Piso 1 `DOMAIN_BLIND`; esos tipos viven en Piso 2 (`sw-cycle-persist` / Ola 2). |
| L-03 | Implementar ya el adaptador de disco `ArtifactFsPort` para el store dual | *Acreción de Ola 2* | **L-INMEM** — Ola 1: `InMemoryCycleArtifactStore` + `contract_suite` + `DiFactory`. Disco real solo en tests `TempDir` de `write_json_atomic`. |
| L-04 | Migrar ya los consumidores duplicados de `write_json_atomic` | *Alcance de capas posteriores* | **L-PROMOTE** — esta feature publica la primitiva en `sddia-core`; la migración de consumidores queda fuera. |
| L-05 | Incrustar hashes del `.json` en el `.md` o autocorregir `derived` | *Integridad bidireccional / fail-open* | **L-HASH** — integridad unidireccional `.json → .md`; mismatch fail-closed; `DerivedMismatch` sin autocorrección. |
| L-06 | Parsear `RelRepoPath` tocando disco o siguiendo symlinks dentro del kernel | *Frontera I/O* | **L-PATH** — parseo léxico en `sddia-core`; confinamiento físico en borde I/O o helper explícito. |
| L-07 | Autorizar pares `.json` en esta misma estabilización, antes de enmendar la norma | *Norma vigente* | **L-DOCS-NOW** — esta fase escribe solo `.md`. La autorización v2 llega con la enmienda genómica. |
| L-08 | Forjar la norma por escritura directa de `.md` | *Huérfano EDA / anemia* | **L-NORM** — enmienda por vía genómica (`entity-manager` / `SddIA/evolution/` + `gate-entity-no-anemia`) y `hash_signature` actualizado. |
| L-09 | Fijar conteo mágico de binarios en ACs | *Oráculo frágil* | **L-CAPSULE** — `binary_count == crate_count`, `stale/missing: 0`, `success: true`. |
| L-10 | Materializar PBI en `docs/todos/` o emitir semilla Kaizen desde Mayeuta | *Provider Linear / KM* | **L-TRACKER** — `pbi_ref: AUT-326`; KM solo `agent:cumulo` / `Kaizen_Alert_Required`. |
| L-11 | Cerrar firmas Rust literales o el modelado de `sealed` en esta parada | *Diseño prematuro* | **L-DESIGN** — invariantes funcionales aquí; firmas, `sealed` domain-blind y encaje de `seal`/`DiFactory` en Dedalo (`stop_after: ["design"]`). |
| L-12 | Absorber Corte A, PBI-3, contraste AUT-285/286/288 o cableado `sddia-io` | *Acreción de épica* | **L-SCOPE** — fuera de AUT-326; no bloquean este corte. |

---

## D3 — Decisiones estabilizadas

| ID | Decisión |
|----|----------|
| **L-MISSION** | Entregar en `sddia-core` (`DOMAIN_BLIND == true`) la base contractual y operativa de Persistencia de Artefactos v2 Ola 1: primitiva dual agnóstica, hashing RFC 8785 + `sha2`, `RelRepoPath`, `write_json_atomic` con RAII, doble in-memory, `contract_suite`, `CycleArtifactStoreDiFactory` y enmienda de `features-documentation-pattern`. |
| **L-SIBLING** | `DualArtifactStore` es trait hermano aditivo. `CycleArtifactStorePort` y sus consumidores / `sddia-io` permanecen sin breaking change. `InMemoryCycleArtifactStore` implementa ambos traits. |
| **L-ENVELOPE** | Contenedor `ArtifactEnvelope<P, D>` con `schema_version` semver `"2.0.0"` en v2, `identity`, `producer`, `payload`, `derived`, `integrity`, `sealed` y `#[serde(deny_unknown_fields)]` en mutación/escritura. El LLM aporta solo `payload` + `narrative_md`; Rust hidrata el resto. Modelado domain-blind de `sealed` lo cierra Dedalo. |
| **L-HASH** | `IntegrityBlock` unidireccional: `state_sha256` = hash canónico RFC 8785 / JCS de `{schema_version, identity, producer, derived, payload}`; `narrative_sha256` = SHA-256 exacto del UTF-8 de `<base>.md`. Prohibido incrustar hashes del `.json` en el `.md`. `read(state_only)` valida solo `state_sha256` sin `stat` sobre `.md`; `full`/`validate`/cierre validan ambos, siempre fail-closed. En `validacion.json`, `sealed.payload_sha256` converge con `integrity.state_sha256` (excluyendo `sealed`). |
| **L-DERIVED** | Trait `DerivableState`: `compute_derived(&payload)` al escribir; `DerivedMismatch` en `read`/`validate` sin autocorrección. |
| **L-OPS** | Contrato funcional mínimo (5 ops; firmas en design): `read` (`state_only \| narrative_only \| full`), `write` (atómico de par), `patch_state` (atómico solo `.json`, preserva `narrative_sha256`), `seal` (estampa sello sin mutar `payload` ni `.md`, `payload_sha256 == state_sha256`; Dedalo evalúa trait propio o complementario) y `validate` (solo lectura). |
| **L-ERRORS** | Ampliar `CycleArtifactStoreError` con `DerivedMismatch`, `PairIncomplete`, `StateIntegrityMismatch`, `NarrativeIntegrityMismatch`, `MixedSchemaVersion`, preservando `NotFound`, `InvalidRequest`, `Storage`. |
| **L-PATH** | `RelRepoPath` rechaza rutas absolutas / DA-2, `..`, segmentos vacíos y caracteres de control. Parseo/deserialización en `sddia-core` es léxico. Comentario de `contract.rs` distingue `Sha256Digest` (integridad de contenido) de Git SHA; `ArtifactRef` permanece opaco. |
| **L-ATOMIC** | Promover `write_json_atomic` a `sddia-core`: síncrono (`std::fs`, temp hermano + `sync_all` + `rename` POSIX), RAII `Drop` que limpia el temporal ante fallo, sufijo `.tmp` corto, aserción de longitud `<= 128 B` en tests `--lib` (límite `ecryptfs` `143 B`). Sin `tokio`. |
| **L-JCS** | Serialización JSON canónica RFC 8785 + `sha2` con forma `sha256:<hex>`. Dependencia nueva o implementación JCS mínima sobre `serde_json::Value`; Dedalo elige. |
| **L-PISO** | Piso 1 (`sddia-core`): `RelRepoPath`, `Sha256Digest`, `HttpsUrl`, UUIDs/slugs/timestamps, `ArtifactKind` (`paired: bool`), primitivas duales, `write_json_atomic`, JCS + `sha2`, mock, `contract_suite`, `CycleArtifactStoreDiFactory` (patrón `EventManagerDiFactory` / `MemoryDiFactory`). Cero imports de `codex-software-engineering`, YAML, Git, `docs/`, `lancedb`, `arrow` ni `tokio`. Piso 2 fuera de este corte: `docs/`, YAML, `GitSha40`, `GitTreeSha`, `DiffDigest`, `PersistRef`, `TrackerRef`, `BranchName`, DTOs de software, `CheckOutcome`, `EvidenceAnchor`, `GlobalVerdict`, adaptador `ArtifactFsPort`. |
| **L-PAIR** | XOR (`PairIncomplete`): los 4 pares (`objectives`, `plan`, `execution`, `validacion`) no admiten medio par en `full`/`validate`/cierre; se ignoran efímeros `_*.json` y `backfill-manifest.json`. |
| **L-SCHEMA** | Regla binaria v1/v2 (`MixedSchemaVersion`): si en un expediente existe cualquiera de los 4 `.json`, el expediente completo opera en v2 estricto; si no existe ninguno, aplica lector legacy v1 solo lectura. Mezcla parcial v1/v2 prohibida. |
| **L-NORM** | Enmendar `SddIA/library/norms/features-documentation-pattern.md` por vía genómica: autorizar en v2 los 4 pares `.json + .md` exclusivamente para `schema_version: "2.0.0"`; mantener `clarify.md`, `spec.md` e `implementation.md` como solo `.md`; preservar v1 en históricos; alinear desfase `1.0.0` vs `v1.2.0`; actualizar `hash_signature`. |
| **L-TEST** | `cargo test -p sddia-core --lib` en verde. Tests en memoria `< 1 ms` por caso. Disco real únicamente en tests `TempDir` de `write_json_atomic`. `contract_suite` cubre los 5 errores tipados nuevos, roundtrip atómico y rechazo anti-DA-2 / anti-traversal sobre el mock. |
| **L-CAPSULE** | Post-forja: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. |
| **L-SCOPE** | Fuera: migrar consumidores de `write_json_atomic`; cambios en `sddia-io`, `lancedb-memory-adapter`, `sw-cycle-persist`; Corte A (`PBI-0a`/`PBI-0b`); RBAC R2 (`PBI-3`); contraste `AUT-285`/`AUT-286`/`AUT-288`; persistir la spec constitucional bajo `docs/`. |
| **L-TRACKER** | Canal **AUT-326**; sin fichero nuevo en `docs/todos/`. |
| **L-GIT** | Git solo vía `skill:git-manager`. |
| **L-STOP** | Esta invocación cierra estabilización; handoff a Dedalo (`spec` / `plan`). |

---

## D4 — Criterios de aceptación (contrato de Done)

| ID | Criterio |
|----|----------|
| **AC-1** | Las primitivas de persistencia dual, hashing RFC 8785 + `sha2`, `RelRepoPath` y `write_json_atomic` con RAII residen en `sddia-core` con `DOMAIN_BLIND == true` y cero imports de dominio (`codex-software-engineering`, `docs/`, YAML, Git, `lancedb`, `arrow`, `tokio`). |
| **AC-2** | `DualArtifactStore` es trait hermano; `CycleArtifactStorePort` permanece intacto; `InMemoryCycleArtifactStore` implementa ambos; `contract_suite` y `CycleArtifactStoreDiFactory` existen siguiendo el patrón de `event_manager` / `cognitive_memory`. |
| **AC-3** | `contract_suite` cubre `DerivedMismatch`, `PairIncomplete`, `StateIntegrityMismatch`, `NarrativeIntegrityMismatch` y `MixedSchemaVersion`, roundtrip atómico y rechazo anti-DA-2 / anti-traversal sobre `InMemoryCycleArtifactStore`. |
| **AC-4** | `cargo test -p sddia-core --lib` en verde: tests en memoria `< 1 ms` por caso; disco real solo en tests `TempDir` de `write_json_atomic`, con aserción de sufijo `.tmp` de longitud `<= 128 B`. |
| **AC-5** | `sddia-qa verify-compiled-capsules --json` con `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. |
| **AC-6** | La enmienda de `SddIA/library/norms/features-documentation-pattern.md` autoriza los 4 pares `.json + .md` solo para `schema_version: "2.0.0"`, mantiene `clarify`, `spec` e `implementation` como solo `.md`, preserva históricos v1, alinea la versión de norma y actualiza `hash_signature` por vía genómica. |

Oráculos mecánicos (para Dedalo/plan, no implementación aquí): suite `--lib` sobre mock in-memory; tests `TempDir` del helper atómico; búsqueda determinista de literales de dominio en `sddia-core`; `verify-compiled-capsules`; gate `gate-entity-no-anemia` + `hash_signature` de la norma; suite DCC cuando aplique. Cada AC de `spec.md`/`plan.md` declara oráculo mecánico ejecutable y captura en rojo antes de cambios productivos (`KZ-PRM-01`).

---

## D5 — Preguntas abiertas

Ninguna. DoR feature ya cerrado en refine-item (`open_questions: []`); Filtro A confirma anclaje. Firmas Rust exactas, modelado domain-blind de `sealed` (genérico opcional `S` o trait/slot separado), encaje de `seal` en `DualArtifactStore` o trait complementario, elección de crate JCS vs implementación mínima, y superficie concreta de `contract_suite`/`DiFactory` los fija Dedalo respetando **L-SIBLING** / **L-ENVELOPE** / **L-HASH** / **L-OPS** / **L-PISO** / **L-PATH** / **L-JCS**.

---

## D6 — Handoff a Dedalo

Entradas: semilla `item.refined.md` (AUT-326), este `clarify.md`, `objectives.md`, `process/feature.md`, puerto `cycle_artifact_store/*`, `sddia-core/{lib.rs,Cargo.toml}`, `Cargo.lock`, `features-documentation-pattern.md`, duplicados `write_json_atomic`, `event_manager` + `cognitive_memory` como patrón de suite/factory, `sw-cycle-persist` como frontera Piso 2, custodia MAN-60.

Restricciones no relajables: trait hermano; `DOMAIN_BLIND`; integridad unidireccional fail-closed; `RelRepoPath` léxico; RAII + `.tmp` `<= 128 B`; Ola 1 solo in-memory + suite + factory; enmienda normativa genómica; invariante cápsulas sin número mágico; 0 abs host; sin KM desde Mayeuta/Tekton/Argos; sin materializar `docs/todos/`; esta fase documental permanece en `.md` v1.

Continúa en `spec.md` / `plan.md`.

## Ley aplicada

- `features-documentation-pattern` (un `.md` por fase + frontmatter) — vigente v1 en esta parada
- `CONSTITUTION_CORE` — Triaje C/A/B; Verdad Objetiva
- Proceso `feature`; Git vía `skill:git-manager`
- Tracker Linear: sin materializar PBI en `docs/todos/`
- Materialización del piloto solo vía MCP `sddia-workspace-server`
