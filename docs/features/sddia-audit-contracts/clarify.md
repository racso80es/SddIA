---
feature_name: sddia-audit-contracts
created: "2026-12-30"
updated: "2026-12-30"
process: feature
purpose: Estabilización Mayeuta — PBI-AUD-1 contrato cerrado AuditReportPayload / AuditReportDerived y paridad schemars en crate satélite
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/sddia-audit-contracts
persist_ref: docs/features/sddia-audit-contracts
pbi_ref: AUT-355
document_id: PBI-AUD-1
execution_id: "a99cddb6-f73d-431a-8f25-da3882a00846"
refinement_execution_id: "2ad29e52-9bda-4246-914d-92a3d501f78e"
norm_ref: features-documentation-pattern
mayeuta_verdict: ok
laudo: sddia-audit-contracts-pbi-aud-1-satellite-crate
open_decisions: 0
depends_on: []
---

# Clarificación — sddia-audit-contracts

Transcript Mayeuta (2026-12-30). Fase **Estabilización de Requisitos** del proceso `feature`.
Semilla refinada: **PBI-AUD-1** / tracker **AUT-355** (`refine-item` `2ad29e52-9bda-4246-914d-92a3d501f78e`, verdict `refined`, `open_questions: []`).
Dependencias: ninguna (`depends_on: []`).
Provider Linear: sin copia nueva bajo `docs/todos/`. Canal leído: `.SddIA/state/tracker-outbound/AUT-355.jsonl`.
Baseline DoR: `4902a985` (`main = origin/main`; workspace-init recreó rama `feat/sddia-audit-contracts` desde `main`; anclaje reconfirmado en árbol vivo).
Esta parada: `clarify.md` + `objectives.md`; diseño Dedalo después.

---

## D0 — Apertura formal

| Pregunta | Decisión |
|----------|----------|
| Proceso | `feature` |
| `feature_name` | `sddia-audit-contracts` |
| Rama | `feat/sddia-audit-contracts` |
| `persist_ref` | `docs/features/sddia-audit-contracts` |
| `document_id` | `PBI-AUD-1` |
| Tracker | **AUT-355** (Linear) |
| `execution_id` | `a99cddb6-f73d-431a-8f25-da3882a00846` |
| Refine previo | `2ad29e52-9bda-4246-914d-92a3d501f78e` — DoR feature cerrado |
| Dependencias | ninguna |
| Stop planning | esta parada: estabilización; Dedalo produce `spec.md` / `plan.md` |

**Toll:** un `persist_ref`, un PR.

La mención heredada a `sddia-core` en el título del issue queda sustituida por la sede `SddIA/crates/sddia-audit-contracts` (Laudo P1–P4, Opción 1b).

---

## D1 — Estado actual (Filtro A, no narrativa)

| Hecho | Evidencia |
|-------|-----------|
| Proceso `feature` reparte fases: estabilización → `agent:mayeuta` (`clarify.md`/`objectives.md`); diseño → `agent:dedalo` (consume cuerpo de `objectives.md` como `refined_requirements`) | `SddIA/library/codexes/codex-software-engineering/process/feature.md` |
| No existe el directorio `SddIA/crates/` ni el crate `sddia-audit-contracts` | MCP `fs_list` `SddIA/crates` → ENOENT |
| No existe `SddIA/contracts/sddia.audit.report.schema.json` | listado `SddIA/contracts/` (18 JSON Schema + `contracts-contract.md`) |
| Catálogo de familia declara 18 schemas; `verify-contracts-parity` emite vía `sddia-io` / `sw-cycle-persist` y **no** conoce `sddia.audit.report` | `contracts-contract.md` §3; `verify_contracts_parity.rs` `emit_for` |
| Workspace `SddIA/Cargo.toml` no declara miembro `crates/*` | `members` actuales: `sddia-io`, `sddia-core`, `engine/*`, `tools/*`, crates de códice, … |
| `DOMAIN_BLIND`: cero dominio SE / Git SHA en el puerto de artefactos | `SddIA/sddia-core/src/ports/cycle_artifact_store/contract.rs` L1, L14–L15 |
| `DerivableState` + `DerivedMismatch` existen y son ciegos | `derivable.rs` L5–L8; `error.rs` variante `DerivedMismatch` |
| `ArtifactEnvelope<P, D>` + `IntegrityBlock.narrative_sha256` ya sellan narrativa hermana | `envelope.rs` |
| `DualArtifactStore` (trait ciego) existe; persistencia de referencia, no cableado de este corte | `dual_port.rs` |
| `RelRepoPath` valida DA-2 (rechaza absolutas, `~`, `..`, UNC, unidad Windows) pero **no** implementa `Serialize` / `Deserialize` / `JsonSchema` | `rel_repo_path.rs` — derives solo `Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash` |
| `Slug` es kebab-case 1..64 y sí deriva serde; **sin** `JsonSchema` en el tipo | `slug.rs` |
| `GitSha40` de referencia conceptual vive en `sw-cycle-persist`; 0 acoplamiento exigido | `…/sw-cycle-persist/src/git_sha40.rs` |
| `execute-process` no depende de un crate de auditoría | `SddIA/engine/execute-process/Cargo.toml` |
| Canal tracker | `.SddIA/state/tracker-outbound/AUT-355.jsonl` (refine-item + lifecycle feature) |
| Semilla canónica | `.SddIA/workspaces/refine-item/2ad29e52-9bda-4246-914d-92a3d501f78e/item.refined.md` |

---

## D2 — Fisuras / tentaciones (triadas)

| ID | Tentación | Clasificación | Resolución |
|----|-----------|---------------|------------|
| L-01 | Alojar `AuditReportPayload` / `GitSha40` en `sddia-core` porque el título del issue lo nombra | *Contaminación Shared Kernel* | **L-SEDE** — sede efectiva `SddIA/crates/sddia-audit-contracts`. Título heredado no manda. |
| L-02 | Añadir serde/JsonSchema a `RelRepoPath` o `Slug` dentro de `sddia-core` «para reutilizarlos» | *Mutación prohibida del kernel* | **L-BLIND** — `0` cambios en `SddIA/sddia-core`. Reutilizar `RelRepoPath::parse` / `Slug::parse`. La forma serializable/JsonSchema vive en el crate satélite (p. ej. newtype). El mecanismo lo fija Dedalo. |
| L-03 | Meter el emisor del schema en `sddia-io` porque ahí viven los emisores Ola 0 | *0 B io* | **L-IO0** — `0 B` en `SddIA/sddia-io`. El emisor `schemars` reside en el crate satélite; `sddia-qa` lo conecta, análogo a `sddia.se.*` vía `sw-cycle-persist`. |
| L-04 | Acoplar o reexportar `GitSha40` desde `sw-cycle-persist` | *Acoplamiento de códice* | **L-SHA** — `GitSha40` local en el satélite (~35 LOC); referencia conceptual; 40 hex minúsculas; rechaza simbólicos. |
| L-05 | Incrustar `narrative_md` en el payload JSON | *Ruptura DualArtifactStore* | **L-NARR** — la narrativa reside en el `.md` hermano; integridad `narrative_sha256`. |
| L-06 | Hacer que `wave_zero_matrix` altere conteos o veredicto | *DerivableState contaminado* | **L-WAVE** — bloque opcional e informativo; ejes `1..=4`; no toca `counts_by_severity`, `total_findings` ni `verdict`. |
| L-07 | Dejar strings libres en `audit_kind`, `severity`, `category`, `layer`, `effort_est`, `verdict` | *Contrato abierto* | **L-CLOSED** — enums cerrados + `#[serde(deny_unknown_fields)]` en payload, derived, finding, location, candidate, matrix y ejes. |
| L-08 | Cablear writers de auditoría, handlers o deps en `execute-process` | *Barrera P7 / acreción* | **L-P7** — este corte es contrato + schema + paridad. Cero handlers, cero `match process_name`, cero deps nuevas en `execute-process`. |
| L-09 | Fijar conteo mágico de binarios en ACs | *Oráculo frágil* | **L-CAPSULE** — `binary_count == crate_count`, `stale/missing: 0`, `success: true`. |
| L-10 | Emitir rutas absolutas de host en `location.path` / `coupled_paths` / `constitution_ref` | *DA-2* | **L-DA2** — rutas de finding y de ejes: relativas válidas. `constitution_ref`: `RelRepoPath` **o** ID de documento; 0 absolutas. |
| L-11 | Omitir el alta del schema en el catálogo de familia | *SSOT de contratos* | **L-CATALOG** — `sddia.audit.report` entra en `SddIA/contracts/` y se refleja en `contracts-contract.md`. |
| L-12 | Materializar PBI en `docs/todos/` | *Provider Linear* | **L-TRACKER** — `pbi_ref: AUT-355`; KM solo `agent:cumulo` / `Kaizen_Alert_Required`. |

---

## D3 — Decisiones estabilizadas

| ID | Decisión |
|----|----------|
| **L-MISSION** | Dotar al ecosistema de un contrato cerrado y verificable para informes de auditoría recurrente: `AuditReportPayload` y `AuditReportDerived` (`DerivableState`) en el crate librería satélite `SddIA/crates/sddia-audit-contracts`, con JSON Schema `SddIA/contracts/sddia.audit.report.schema.json` (`"$id": "sddia.audit.report"`, `schema_version: "1.0.0"`). |
| **L-SEDE** | Opción 1b: crate satélite. Alta como miembro del workspace `SddIA/Cargo.toml` (hoy `crates/` no existe). |
| **L-P1** | Payload y derived cerrados según semilla refinada: `schema_version` exacto `"1.0.0"`; `AuditKind` `system_deep_audit \| wave_zero_probe`; perfiles `red-team-security \| constitutional-drift \| pruning-man30 \| lab-meta-telemetry` o `initiative_id`; findings y `pbi_candidates` tipados; `unverified_gaps: Vec<String>`. |
| **L-DERIVE** | Regla determinista: `total_findings > 0` → `AUDIT_FINDINGS`; `total_findings == 0 && !unverified_gaps.is_empty()` → `AUDIT_PARTIAL`; en otro caso → `AUDIT_OK`. Discrepancia almacenado vs calculado → `DerivedMismatch`. `AuditVerdict` en `SCREAMING_SNAKE_CASE`. |
| **L-P2** | `wave_zero_matrix: Option<WaveZeroMatrix>` cerrado; `axes` con cardinalidad `1..=4`. |
| **L-P3** | `0` cambios en `sddia-core`; `0 B` en `sddia-io`; `0` cambios en `execute-process`; `0` acoplamiento con `sw-cycle-persist`. Reutilizar `RelRepoPath`, `Slug`, `DerivableState` y `ArtifactEnvelope<P, D>` desde `sddia-core` **sin mutarlos**. |
| **L-BLIND** | Tipos de `sddia-core` que hoy no serializan (`RelRepoPath`) o no emiten JsonSchema (`RelRepoPath`, `Slug`) se envuelven en el satélite; la validación léxica sigue siendo la del kernel. Dedalo fija el wrapper. |
| **L-P4** | Schema Draft 2020-12, `additionalProperties: false`, envelope completo `ArtifactEnvelope<AuditReportPayload, AuditReportDerived>`; generado con `schemars`; conectado en `verify_contracts_parity.rs`. |
| **L-NARR** | `narrative_md` fuera del payload JSON. |
| **L-CATALOG** | Alta del schema + fila en el catálogo de familia. |
| **L-QA** | Único binario de blast radius esperado: `sddia-qa` (conexión de paridad). Talla `S`. |
| **L-SCOPE** | Fuera: persistir informes vía un writer nuevo; mutar kernel/io/orquestador; acoplar `sw-cycle-persist`; incrustar narrativa. |
| **L-CAPSULE** | Post-forja: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; prohibido conteo numérico mágico de binarios. |
| **L-DA2** | 0 rutas absolutas de host en payload / schema / evidencia. |
| **L-TRACKER** | Canal **AUT-355**; sin fichero nuevo en `docs/todos/`. |
| **L-GIT** | Git solo vía `skill:git-manager`. |
| **L-STOP** | Esta invocación cierra estabilización; handoff a Dedalo (`spec` / `plan`). |

---

## D4 — Criterios de aceptación (contrato de Done)

| ID | Criterio |
|----|----------|
| **AC-1** | Crate satélite `SddIA/crates/sddia-audit-contracts` compilando con `AuditReportPayload`, `AuditReportDerived`, `WaveZeroMatrix`, `GitSha40` local y todos los enums cerrados (`#[serde(deny_unknown_fields)]`), reutilizando `RelRepoPath`, `Slug`, `DerivableState` y `ArtifactEnvelope<P, D>` de `sddia-core` sin mutar ese crate. |
| **AC-2** | Tests unitarios `cargo test -p sddia-audit-contracts --lib` en verde (`RUSTFLAGS="-Dwarnings"`, `--manifest-path SddIA/Cargo.toml`), cubriendo: rechazo de campos desconocidos, rechazo de rutas absolutas (DA-2) y SHAs simbólicos, rechazo de `line_start < 1` o `line_end < line_start`, validación `axes` (`1..=4`), independencia de `wave_zero_matrix` en `DerivableState`, y detección de `DerivedMismatch` en los 3 estados de `AuditVerdict`. |
| **AC-3** | JSON Schema `SddIA/contracts/sddia.audit.report.schema.json` (`"$id": "sddia.audit.report"`, `schema_version: "1.0.0"`, Draft 2020-12, `additionalProperties: false`, envelope completo) generado con `schemars` desde `sddia-audit-contracts` y conectado en `SddIA/tools/sddia-qa/src/verify_contracts_parity.rs`. |
| **AC-4** | `sddia-qa verify-contracts-parity --json` retorna `ok: true` (`exitCode: 0`) e invariante `KA-TOR-01` cumplido (`binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`). |
| **AC-5** | `0` cambios en `SddIA/sddia-core/`, `0 B` en `SddIA/sddia-io/`, `0` cambios en `SddIA/engine/execute-process/` y `0` acoplamiento con `sw-cycle-persist`. |

Oráculos mecánicos (para Dedalo/plan, no implementación aquí): tests `--lib` del crate satélite (deny_unknown_fields, DA-2, GitSha40, líneas, axes, independencia wave-zero, DerivedMismatch ×3); `verify-contracts-parity --json`; `verify-compiled-capsules` / KA-TOR-01; diff de paths prohibidos = vacío.

---

## D5 — Preguntas abiertas

Ninguna. DoR feature ya cerrado en refine-item; Filtro A confirma anclaje (crate ausente; schema ausente; kernel ciego; `RelRepoPath` sin serde). La forma exacta del wrapper serializable de `RelRepoPath`/`Slug`, el alta de miembro workspace, la fila de catálogo y el punto de conexión en `sddia-qa` los fija Dedalo respetando **L-SEDE** / **L-BLIND** / **L-IO0** / **L-P7** / **L-P4** / **L-CATALOG**.

---

## D6 — Handoff a Dedalo

Entradas: semilla `item.refined.md` (PBI-AUD-1), este `clarify.md`, `objectives.md`, `process/feature.md`, `sddia-core` (`contract.rs`, `derivable.rs`, `envelope.rs`, `dual_port.rs`, `rel_repo_path.rs`, `slug.rs`), `git_sha40.rs` de referencia, `verify_contracts_parity.rs`, `contracts-contract.md`, `SddIA/Cargo.toml`.

Restricciones no relajables: sede satélite; payload/derived/matrix cerrados; derivación determinista; wave-zero informativo; `0` kernel / `0 B` io / `0` execute-process / `0` acoplamiento `sw-cycle-persist`; DA-2; narrativa fuera del JSON; paridad `schemars`; invariante cápsulas sin número mágico; sin KM desde Mayeuta/Tekton/Argos; sin materializar `docs/todos/`.

Continúa en `spec.md` / `plan.md`.

## Ley aplicada

- `features-documentation-pattern` (un `.md` por fase + frontmatter)
- `CONSTITUTION_CORE` — Triaje C/A/B; Verdad Objetiva
- Proceso `feature`; Git vía `skill:git-manager`
- Tracker Linear: sin materializar PBI en `docs/todos/`
