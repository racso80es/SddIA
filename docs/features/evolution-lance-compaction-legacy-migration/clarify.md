---
feature_name: evolution-lance-compaction-legacy-migration
created: "2026-12-20"
updated: "2026-12-20"
process: feature
purpose: Estabilización Mayeuta — PBI-MEM2-06 compactación evolution.lance + migración JSON legado (M4)
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/evolution-lance-compaction-legacy-migration
persist_ref: docs/features/evolution-lance-compaction-legacy-migration
pbi_ref: AUT-304
document_id: PBI-MEM2-06
execution_id: "f6756acd-42d8-4514-b15d-9e875c3f8b21"
refinement_execution_id: "f1eef8ab-606c-42cc-90d9-c7acf1b74fec"
norm_ref: features-documentation-pattern
mayeuta_verdict: ok
laudo: evolution-lance-m4-compact-import-legacy-relative
open_decisions: 0
---

# Clarificación — evolution-lance-compaction-legacy-migration

Transcript Mayeuta (2026-12-20). Fase **Estabilización de Requisitos** del proceso `feature`.
Semilla refinada: **PBI-MEM2-06** / tracker **AUT-304** (`refine-item` `f1eef8ab-606c-42cc-90d9-c7acf1b74fec`, verdict `refined`, `open_questions: []`).
Provider Linear: sin copia nueva bajo `docs/todos/`. Canal leído: `.SddIA/state/tracker-outbound/AUT-304.jsonl` (si existe; no bloquea DoR).
Baseline DoR: `003a55c3` (workspace-init recreó rama desde `main`; anclaje reconfirmado en árbol vivo).

---

## D0 — Apertura formal

| Pregunta | Decisión |
|----------|----------|
| Proceso | `feature` |
| `feature_name` | `evolution-lance-compaction-legacy-migration` |
| Rama | `feat/evolution-lance-compaction-legacy-migration` |
| `persist_ref` | `docs/features/evolution-lance-compaction-legacy-migration` |
| `document_id` | `PBI-MEM2-06` |
| Tracker | **AUT-304** (Linear) |
| `execution_id` | `f6756acd-42d8-4514-b15d-9e875c3f8b21` |
| Refine previo | `f1eef8ab-606c-42cc-90d9-c7acf1b74fec` — DoR feature cerrado |
| Dependencias | `depends_on: []` (sin bloqueo sobre `MemoryAtom`) |
| Stop planning | esta parada: `clarify.md` + `objectives.md`; diseño Dedalo después |

**Toll:** un `persist_ref`, un PR.

---

## D1 — Estado actual (Filtro A, no narrativa)

| Hecho | Evidencia |
|-------|-----------|
| `import_legacy_evolution_json` lee dir, omite `.tmp`, exige `id`, upsert vía `store_event` | `lancedb_evolution_repo/src/lib.rs` (`import_legacy_evolution_json`) |
| Segunda pasada del import es idempotente (mismo row_count) | test `import_legacy_json_is_idempotent` |
| No existe `migrate_json_to_lancedb` en el árbol de evolución | grep/símbolos del crate evolution |
| `match` de `lancedb-memory-adapter` despacha evolution/preferences/thought/atoms; **no** compacta ni importa legado | `tools/lancedb-memory-adapter/src/main.rs` `fn run` `match op` |
| `preferences.purge` solo toca tabla de preferencias | mismo `main.rs` (`preferences_purge`) |
| `count_uncompacted_versions` solo **cuenta** ficheros bajo `_versions` (RO; no compacta) | `tools/sddia-qa/src/memory_store_status.rs` |
| `evolution_schema` cerrado (id/polarity/payload/metadata/embedding/model/dim/norm) | `evolution_schema()` en `lancedb_evolution_repo` |
| Pin `lancedb = 0.37.1` en crates `sddia-infrastructure-lancedb-*` | `lancedb_evolution_repo/Cargo.toml` |
| Paths SSOT: `vectorStore` / `lancedbStore` relativos | `SddIA/core/cumulo.paths.json` |
| Hermano MEM2-01 (átomos) excluye M4 explícitamente (`L-M4`) | `docs/features/cognitive-memory-atom-contracts/clarify.md` |

---

## D2 — Fisuras / tentaciones (triadas)

| ID | Tentación | Clasificación | Resolución |
|----|-----------|---------------|------------|
| L-01 | Inventar `migrate_json_to_lancedb` paralelo al import | *Duplicación* | **L-IMPORT** — reutilizar `import_legacy_evolution_json` únicamente. |
| L-02 | Borrar o mover JSON de origen tras migrar | *Pérdida de evidencia* | **L-JSON-KEEP** — el JSON permanece en disco. |
| L-03 | Ensanchar `evolution_schema` | *Contaminación de sustrato* | **L-SCHEMA** — esquema cerrado; sin columnas nuevas. |
| L-04 | Usar conteo vivo de `_versions` como umbral de aceptación | *Oráculo frágil* | **L-THRESHOLD** — AC no depende de ese número; idempotencia de 2ª compactación. |
| L-05 | Meter rutas absolutas de host en payloads/ops | *Soberanía de cúmulo* | **L-PATH** — solo rutas relativas vía `cumulo.paths.json`. |
| L-06 | Fijar conteo numérico de binarios en AC | *Oráculo frágil* | **L-CAPSULE** — invariante `binary_count == crate_count`, stale/missing 0, `success: true`. |
| L-07 | Mezclar M4 con átomos / `memory_atoms` | *Acreción / talla* | **L-SCOPE** — sustrato = `evolution.lance` / tabla `evolution`; átomos fuera. |
| L-08 | Implementar `memory-maintain` aquí | *Acreción MEM2-02* | **L-DELEGATE** — fuera; MEM2-02 declarará dependencia y delegará. |
| L-09 | Materializar PBI en `docs/todos/` | *Provider Linear* | **L-TRACKER** — `pbi_ref: AUT-304`; KM solo `agent:cumulo` / `Kaizen_Alert_Required`. |
| L-10 | Tratar `count_uncompacted_versions` como la compactación | *Confusión RO/RW* | **L-QA-RO** — QA status permanece lectura; compactación vive en op de mantenimiento del satélite. |

---

## D3 — Decisiones estabilizadas

| ID | Decisión |
|----|----------|
| **L-SAT** | Exponer en el **adaptador satélite** (`lancedb-memory-adapter`) la capacidad de mantenimiento M4 sobre `evolution.lance`. |
| **L-COMPACT** | Compactar versiones de la tabla/dataset de evolución de forma **idempotente** (2ª llamada sin efecto destructivo / sin error). |
| **L-IMPORT** | Migración controlada = invocar `import_legacy_evolution_json` con directorio **relativo** resuelto desde `cumulo.paths.json` (p. ej. bajo `paths.vectorStore` / convención evolution JSON). |
| **L-JSON-KEEP** | Tras la operación, el JSON de origen **permanece** en disco. |
| **L-SCHEMA** | `evolution_schema` **no** se ensancha. |
| **L-THRESHOLD** | Umbral de aceptación **no** usa el número vivo de versiones sin compactar. |
| **L-PATH** | Cero rutas absolutas de host en contratos de op/payloads. |
| **L-CAPSULE** | Post-forja: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; prohibido número mágico de binarios. |
| **L-SCOPE** | Fuera: átomos (`MemoryAtom`), selector MEM-02, schemas MEM-03, poda MEM-04, status MEM-05, `memory-maintain` (MEM2-02). |
| **L-DELEGATE** | Sucesor **PBI-MEM2-02** declarará `depends_on` hacia este corte porque `memory-maintain` delegará aquí. |
| **L-QA-RO** | `count_uncompacted_versions` / `memory-store-status` no sustituyen la op de compactación. |
| **L-TRACKER** | Canal **AUT-304**; sin fichero nuevo en `docs/todos/`. |
| **L-GIT** | Git solo vía `skill:git-manager`. |
| **L-STOP** | Esta invocación cierra estabilización; handoff a Dedalo (`spec` / `plan`). |

**Nota de diseño (Dedalo):** la forma exacta del despacho (una op compuesta vs. ops `evolution.compact_*` + `evolution.import_legacy_*`) queda libre siempre que cubra **L-COMPACT** + **L-IMPORT** y respete el resto de laudos.

---

## D4 — Criterios de aceptación (contrato de Done)

| ID | Criterio |
|----|----------|
| **AC-1** | La cápsula compacta versiones de `evolution.lance` y la segunda llamada es idempotente. |
| **AC-2** | La migración reutiliza `import_legacy_evolution_json` bajo ruta relativa de cúmulo. |
| **AC-3** | El JSON de origen permanece después de la operación. |
| **AC-4** | No se ensancha `evolution_schema`. |
| **AC-5** | Cierre de cápsulas: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` (sin conteo numérico fijo de binarios). |

Oráculos mecánicos (para Dedalo/plan, no implementación aquí): tests del adaptador/satélite (compact 2×; import reutilizando símbolo existente; JSON intacto; schema snapshot); sellado/KA-TOR-01; suite DCC cuando aplique.

---

## D5 — Preguntas abiertas

Ninguna. DoR feature ya cerrado en refine-item; Filtro A confirma anclaje. Nombre(s) de operation JSON y API interna de compactación Lance los fija Dedalo respetando **L-COMPACT** / **L-IMPORT** / **L-PATH** / **L-SCHEMA**.

---

## D6 — Handoff a Dedalo

Entradas: semilla `item.refined.md` (PBI-MEM2-06), este `clarify.md`, `objectives.md`, `lancedb_evolution_repo` (`import_legacy_evolution_json`, `evolution_schema`, tests), `lancedb-memory-adapter/src/main.rs` (`match op`, resolución `lancedbStore`), `cumulo.paths.json`, `memory_store_status.rs` (solo contexto RO).

Restricciones no relajables: reutilizar import existente; JSON origen intacto; sin ensanchar schema; compactación idempotente; rutas relativas de cúmulo; AC sin umbral de versiones vivas; invariante cápsulas sin número mágico; sin átomos/MEM2-02; sin KM desde Mayeuta/Tekton/Argos.

Continúa en `spec.md` / `plan.md`.

## Ley aplicada

- `features-documentation-pattern` (un `.md` por fase + frontmatter)
- `CONSTITUTION_CORE` — Triaje C/A/B; Verdad Objetiva
- Proceso `feature`; Git vía `skill:git-manager`
- Tracker Linear: sin materializar PBI en `docs/todos/`
