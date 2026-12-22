---
feature_name: sw-cycle-persist-v2
created: "2026-12-22"
updated: "2026-12-22"
process: feature
purpose: Estabilización Mayeuta — AUT-327 Ola 2 Dominio sw-cycle-persist v2 (DTOs estrictos, schemars/paridad, ops duales, capsule-json-io 2.0 y lector v1 RO)
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/sw-cycle-persist-v2
persist_ref: docs/features/sw-cycle-persist-v2
pbi_ref: AUT-327
tracker_ref: AUT-327
execution_id: "6a565ad5-39e4-494f-9ff6-c406ec07406b"
refinement_execution_id: "4612f480-bed3-432c-ac07-2f94108c8384"
norm_ref: features-documentation-pattern
architecture_ref: SDDIA-ARTIFACTS-ARCH-PRINCIPLES v1.3.0 (Ola 2 Dominio)
epic: FORJA-PERSISTENCIA-V2-BLOQUE1
mayeuta_verdict: ok
laudo: sw-cycle-persist-v2-ola2-dominio
open_decisions: 0
depends_on:
  - AUT-326
---

# Clarificación — sw-cycle-persist-v2

Transcript Mayeuta (2026-12-22). Fase **Estabilización de Requisitos** del proceso `feature`.
Semilla refinada: tracker **AUT-327** (`refine-item` `4612f480-bed3-432c-ac07-2f94108c8384`, verdict `refined`, `open_questions: []`).
Dependencia cerrada: **AUT-326** / `dual-artifact-store-core` (`validacion.md` global **APTO**, 2026-12-22).
Provider Linear: sin copia nueva bajo `docs/todos/`. Canal leído: `.SddIA/state/tracker-outbound/AUT-327.jsonl`.
Baseline de semilla: `39bf78cb`. Workspace-init recreó rama `feat/sw-cycle-persist-v2` desde `main`; `git_status` vía `skill:git-manager` muestra únicamente `?? docs/features/sw-cycle-persist-v2/`.
Esta parada: `clarify.md` + `objectives.md` en patrón v1 vigente de este expediente (solo `.md`); diseño Dedalo después. La entrega de DTOs/ops v2 es producto de la feature, no licencia de esta fase para emitir pares `.json` aquí.

---

## D0 — Apertura formal

| Pregunta | Decisión |
|----------|----------|
| Proceso | `feature` |
| `feature_name` | `sw-cycle-persist-v2` |
| Rama | `feat/sw-cycle-persist-v2` |
| `persist_ref` | `docs/features/sw-cycle-persist-v2` (`PersistKind::Feature`) |
| Tracker | **AUT-327** (Linear) |
| Épica | `FORJA-PERSISTENCIA-V2-BLOQUE1` |
| Spec constitucional | `SDDIA-ARTIFACTS-ARCH-PRINCIPLES` v1.3.0 (Ola 2 Dominio); persistencia de esa spec bajo `docs/` fuera de alcance |
| `execution_id` | `6a565ad5-39e4-494f-9ff6-c406ec07406b` |
| Refine previo | `4612f480-bed3-432c-ac07-2f94108c8384` — DoR feature cerrado |
| Dependencias | **AUT-326** APTO — Piso 1 `DualArtifactStore` + `RelRepoPath` + integridad fail-closed + `write_json_atomic` |
| Stop planning | esta parada: estabilización; Dedalo produce `spec.md` / `plan.md` |

**Toll:** un `persist_ref`, un PR.

---

## D1 — Estado actual (Filtro A, no narrativa)

| Hecho | Evidencia |
|-------|-----------|
| Proceso `feature` reparte fases: estabilización → `agent:mayeuta` (`clarify.md`/`objectives.md`); diseño → `agent:dedalo` (consume cuerpo de `objectives.md` como `refined_requirements`) | `SddIA/library/codexes/codex-software-engineering/process/feature.md` |
| Crate `sw-cycle-persist` exporta `PersistRef`, `GitSha40`, `ObjectivesManifest`, `ValidacionManifest`, puertos DI y ops v1 (`resolve_persist_ref`, `read_validacion`, `check_open_acs`, `verify_diff_seal`, `reseal_validacion`). `Cargo.toml` depende de `serde`/`serde_json`/`serde_yaml`/`thiserror`; **sin** `sddia-core` ni `schemars` | `src/lib.rs`, `Cargo.toml` |
| `ObjectivesManifest.criteria` es opcional (`#[serde(default)]`); sin `deny_unknown_fields`; parsea YAML/JSON de frontmatter | `objectives_manifest.rs` |
| `CheckEntry.result` es `String` libre; `ValidacionManifest` sin `EvidenceAnchor`, sin `derived`, sin bloque `integrity` | `validacion_manifest.rs` |
| `PersistRef` rechaza slug vacío, `/` y `..`; no usa `RelRepoPath` ni `Slug` Piso 1 (`[a-z0-9]+(?:-[a-z0-9]+)*`, 1..64) | `persist_ref.rs`; `sddia-core/src/primitives/slug.rs` |
| `GitSha40` ya exige exactamente 40 hex y rechaza `HEAD` / refs simbólicas | `git_sha40.rs` |
| No existen DTOs duales v2 de `plan` ni `execution` | listado `src/` del crate |
| Cápsula `sw-cycle-persist-capsule`: `validate_meta` acepta envelope **sin** `meta`; dispatch por `&str` con 5 ops v1; `StdArtifactFs::write_text` usa `std::fs::write` no atómico | `SddIA/tools/sw-cycle-persist/src/main.rs`; `Cargo.toml` |
| `CYCLE_SCHEMA_CATALOG` cubre solo 4 schemas v1 de ciclo (`artifact-ref`, `criteria-state`, `validation-verdict`, `scope-trim-evidence`). `sddia-io` declara `schemars = 0.8` y `cycle_emit.rs` emite esos DTOs agnósticos. Ausentes schemas de `objectives`/`plan`/`execution`/`validacion` v2 en `SddIA/contracts/` | `verify_contracts_parity.rs`; listado `SddIA/contracts/` |
| Tras AUT-326, `sddia-core` expone `RelRepoPath`, `DualArtifactStore` (`read`/`write`/`patch_state`/`seal`/`validate`, `ReadMode` `StateOnly`/`NarrativeOnly`/`Full`), `DerivableState`, `ArtifactEnvelope` con `deny_unknown_fields`, errores `DerivedMismatch`/`PairIncomplete`/`StateIntegrityMismatch`/`NarrativeIntegrityMismatch`/`MixedSchemaVersion`, `atomic_write` | listados y lecturas MCP de `ports/cycle_artifact_store/` y `primitives/` |
| Norma documental `features-documentation-pattern` **1.3.0**: autoriza 4 pares `.json + .md` solo con `schema_version: "2.0.0"`; `clarify`/`spec`/`implementation` siguen solo `.md`; dual v2 **opcional por envelope** en tareas nuevas | `SddIA/library/norms/features-documentation-pattern.md` |
| AUT-326 `validacion.md` global **APTO**; `sddia-core` `DOMAIN_BLIND == true` | `docs/features/dual-artifact-store-core/validacion.md`; `sddia-core/src/lib.rs` |
| Este `persist_ref` arranca con `objectives.md` mínimo de workspace-init; sin ninguno de los 4 `.json` → época v1 de este expediente | listado MCP + `git_status` |
| Spec `SDDIA-ARTIFACTS-ARCH-PRINCIPLES` no está materializada bajo `docs/` ni `SddIA/principles/` del piloto | listados MCP |
| Canal tracker | `.SddIA/state/tracker-outbound/AUT-327.jsonl` (refine-item + lifecycle feature) |
| Semilla canónica | `.SddIA/workspaces/refine-item/4612f480-bed3-432c-ac07-2f94108c8384/item.refined.md` |

---

## D2 — Fisuras / tentaciones (triadas)

| ID | Tentación | Clasificación | Resolución |
|----|-----------|---------------|------------|
| L-01 | Reabrir `DualArtifactStore` o mutar `sddia-core` más allá de consumir helpers ya entregados | *Breaking change de Piso 1* | **L-CONSUME** — Ola 2 consume primitivas AUT-326; no reabre el contrato dual ni introduce dominio en Core. |
| L-02 | Meter `docs/`, YAML, `PersistRef` o `GitSha40` en `sddia-core` | *Contaminación Shared Kernel* | **L-BLIND** — esos tipos permanecen en Piso 2 (`sw-cycle-persist`). |
| L-03 | Migrar ya `execute-process`, hooks `pre-push` u otros consumidores a pares v2 | *Acreción de capa posterior* | **L-CLIENTS** — migración de consumidores fuera de este corte. |
| L-04 | Escribir pares `.json` en este expediente de estabilización | *Norma v2 opcional + escritor aún v1* | **L-DOCS-NOW** — esta fase escribe solo `.md`. El expediente permanece v1 mientras no exista ninguno de los 4 `.json`. |
| L-05 | Migrar en caliente históricos v1 o permitir mezcla v1/v2 | *Integridad de época* | **L-V1RO** — lector v1 solo lectura; si existe cualquiera de los 4 `.json`, el expediente opera en v2 estricto (`MixedSchemaVersion` ante mezcla). |
| L-06 | Mantener `meta` opcional o dispatch por `&str` | *Envelope permisivo* | **L-META** — `meta` obligatorio (`schemaVersion: "2.0"`, `entityKind: "tool"`, `entityId: "sw-cycle-persist"`) y `request` sobre `enum` tipado. |
| L-07 | Seguir escribiendo con `std::fs::write` | *Escritura no atómica* | **L-ATOMIC** — escrituras de cápsula/adaptador vía primitiva atómica de `sddia-core`. |
| L-08 | Autocorregir `derived` o degradar mismatch a warn | *Fail-open* | **L-HASH** — recálculo determinista; `DerivedMismatch` e integridad fail-closed; `sealed.payload_sha256` converge con `integrity.state_sha256`. |
| L-09 | Fijar conteo mágico de binarios en ACs | *Oráculo frágil* | **L-CAPSULE** — `binary_count == crate_count`, `stale/missing: 0`, `success: true`. |
| L-10 | Materializar PBI en `docs/todos/` o emitir semilla Kaizen desde Mayeuta | *Provider Linear / KM* | **L-TRACKER** — `pbi_ref: AUT-327`; KM solo `agent:cumulo` / `Kaizen_Alert_Required`. |
| L-11 | Cerrar firmas Rust literales de payload `plan`/`execution` o el cableado disco de `ArtifactFsPort` en esta parada | *Diseño prematuro* | **L-DESIGN** — invariantes aquí; firmas y cableado disco los cierra Dedalo. |
| L-12 | Persistir `SDDIA-ARTIFACTS-ARCH-PRINCIPLES` bajo `docs/` | *Fuera de alcance de semilla* | **L-SCOPE** — la spec constitucional no se materializa en este corte. |

---

## D3 — Decisiones estabilizadas

| ID | Decisión |
|----|----------|
| **L-MISSION** | Evolucionar Piso 2 (`sw-cycle-persist` + cápsula + schemas de dominio) a Persistencia de Artefactos v2, consumiendo primitivas Core de AUT-326, con DTOs estrictos, paridad `schemars`, operaciones duales, `capsule-json-io` 2.0 y lector v1 de solo lectura. |
| **L-DTO** | Los 4 artefactos duales (`objectives`, `plan`, `execution`, `validacion`) llevan `schema_version: "2.0.0"` y `#[serde(deny_unknown_fields)]`. Cada slot paired se materializa como par `.json` (estado) + `.md` (narrativa). |
| **L-PERSIST** | `PersistRef` endurece slug/segmentos apoyándose en `RelRepoPath` (y charset de slug Piso 1). Conserva escritura canónica plural `docs/{features,fixes,refactors}/<slug>` y lectura del alias `docs/refactor/<slug>` sin mutar histórico. `GitSha40` permanece en 40 hex. |
| **L-CHECK** | Verificaciones v2 usan uniones etiquetadas `CheckOutcome` + `EvidenceAnchor`. `criteria` es obligatorio (no vacío cuando aplica) en `objectives.json` v2. |
| **L-DERIVED** | Recálculo determinista de `derived` vía `DerivableState`; divergencia → `DerivedMismatch` sin autocorrección. |
| **L-HASH** | Bloque `integrity` unidireccional (`state_sha256` + `narrative_sha256`) fail-closed. En `validacion`, `sealed.payload_sha256` converge con `integrity.state_sha256`. |
| **L-SCHEMA** | Derivar `JsonSchema` (`schemars`) sobre los DTOs v2, emitir `.schema.json` en `SddIA/contracts/` y registrar verificación en `sddia-qa verify-contracts-parity`. Los 4 schemas v1 de ciclo se conservan. Schemas de dominio no introducen tipos SE en `sddia-core`. |
| **L-OPS** | Cápsula/librería implementan ops v2: `read` (`state_only` \| `narrative_only` \| `full`), `write`, `patch_state`, `seal`, `validate` (detectando `PairIncomplete` y `MixedSchemaVersion`). Las 5 ops v1 permanecen disponibles para el camino histórico de solo lectura / clientes aún no migrados. |
| **L-META** | Envelope de cápsula exige `meta` (`schemaVersion: "2.0"`, `entityKind: "tool"`, `entityId: "sw-cycle-persist"`); `request` se deserializa sobre `enum` tipado de operaciones. |
| **L-ATOMIC** | Reemplazar escrituras directas de `StdArtifactFs` por escritura atómica vía `sddia-core`. |
| **L-V1RO** | Expediente sin ninguno de los 4 `.json` → lector v1 RO bajo `docs/{features,fixes,refactors,refactor}/`, sin mutar ni migrar en caliente. Si existe cualquiera de ellos → v2 estricto. |
| **L-DEP** | Bloqueante: **AUT-326** APTO. MAN-60 permanece contexto de Piso 2 v1; no se reabre. |
| **L-CAPSULE** | Post-forja: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. |
| **L-SCOPE** | Fuera: reabrir primitivas Core de AUT-326; migrar `execute-process` / `pre-push`; persistir la spec constitucional bajo `docs/`; semillas Kaizen en `docs/todos/`. |
| **L-TRACKER** | Canal **AUT-327**; sin fichero nuevo en `docs/todos/`. |
| **L-GIT** | Git solo vía `skill:git-manager`. |
| **L-STOP** | Esta invocación cierra estabilización; handoff a Dedalo (`spec` / `plan`). |

---

## D4 — Criterios de aceptación (contrato de Done)

| ID | Criterio |
|----|----------|
| **AC-1** | Los 4 artefactos duales v2 (`objectives`, `plan`, `execution`, `validacion`) disponen de DTOs estrictos (`schema_version: "2.0.0"`, `deny_unknown_fields`), `PersistRef` apoyado en `RelRepoPath`, `CheckOutcome` + `EvidenceAnchor`, y `criteria` obligatorio en `objectives.json` v2. |
| **AC-2** | `derived` se recalcula vía `DerivableState` (`DerivedMismatch` ante divergencia); el bloque `integrity` es fail-closed; `sealed.payload_sha256` converge con `integrity.state_sha256`. |
| **AC-3** | Existen JSON Schema `schemars` de los 4 artefactos v2 en `SddIA/contracts/` y `sddia-qa verify-contracts-parity --json` cierra con `0` errores, conservando el catálogo v1 de ciclo. |
| **AC-4** | La cápsula implementa `read` (`state_only`/`narrative_only`/`full`), `write`, `patch_state`, `seal` y `validate`; exige `meta` 2.0; deserializa `request` sobre `enum` tipado; escribe de forma atómica vía `sddia-core`. |
| **AC-5** | Expedientes históricos sin los 4 `.json` se leen en v1 solo lectura; la mezcla v1/v2 produce `MixedSchemaVersion`; no hay migración en caliente. |
| **AC-6** | La suite cubre ops v2, errores fail-closed (`DerivedMismatch`, `PairIncomplete`, `StateIntegrityMismatch`, `NarrativeIntegrityMismatch`, `MixedSchemaVersion`), rechazo de `meta` ausente y fixtures v1 RO. `cargo test` en `sw-cycle-persist`, `sw-cycle-persist-capsule`, `sddia-io` y `sddia-qa` en verde. |
| **AC-7** | `sddia-qa verify-compiled-capsules --json` con `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. |

Oráculos mecánicos (para Dedalo/plan, no implementación aquí): tests de crate y cápsula; `verify-contracts-parity --json`; `verify-compiled-capsules --json`; fixtures v1 RO. Cada AC de `spec.md`/`plan.md` declara oráculo mecánico ejecutable y captura en rojo antes de cambios productivos (`KZ-PRM-01`).

---

## D5 — Preguntas abiertas

Ninguna. DoR feature ya cerrado en refine-item (`open_questions: []`); Filtro A confirma anclaje (Piso 1 AUT-326 vivo; Piso 2 aún v1 permisivo). Firmas Rust exactas de payload `plan`/`execution`, forma concreta de `CheckOutcome`/`EvidenceAnchor`, cableado disco de `ArtifactFsPort` y coexistencia de ops v1 en el `enum` de cápsula las fija Dedalo respetando **L-DTO** / **L-OPS** / **L-V1RO** / **L-META** / **L-CONSUME** / **L-DESIGN**.

---

## D6 — Handoff a Dedalo

Entradas: semilla `item.refined.md` (AUT-327), este `clarify.md`, `objectives.md`, `process/feature.md`, crate `sw-cycle-persist`, cápsula `SddIA/tools/sw-cycle-persist/`, `sddia-io` (`cycle_emit.rs`, `schemars`), `verify_contracts_parity.rs`, primitivas AUT-326 (`DualArtifactStore`, `RelRepoPath`, `atomic_write`, errores fail-closed), norma `features-documentation-pattern` 1.3.0, custodia `docs/features/dual-artifact-store-core/`.

Restricciones no relajables: consumir Core sin reabrirlo; `DOMAIN_BLIND` en `sddia-core`; DTOs v2 estrictos; `meta` obligatorio; escritura atómica; lector v1 RO; `MixedSchemaVersion`; invariante cápsulas sin número mágico; 0 abs host; sin KM desde Mayeuta/Tekton/Argos; sin materializar `docs/todos/`; este expediente de estabilización permanece en `.md` v1.

Continúa en `spec.md` / `plan.md`.

## Ley aplicada

- `features-documentation-pattern` (un `.md` por fase + frontmatter) — vigente v1.3.0; este expediente permanece v1 en esta parada
- `CONSTITUTION_CORE` — Triaje C/A/B; Verdad Objetiva
- Proceso `feature`; Git vía `skill:git-manager`
- Tracker Linear: sin materializar PBI en `docs/todos/`
- Materialización del piloto solo vía MCP `sddia-workspace-server`
