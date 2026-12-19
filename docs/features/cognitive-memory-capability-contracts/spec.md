---
feature_name: cognitive-memory-capability-contracts
created: "2026-12-19"
updated: "2026-12-19"
process: feature
base: main
scope: "Tres schemas Sustrato B memory.* + fail-closed verify-capability-contracts + F5 io_contracts frontera"
branch_name: feat/cognitive-memory-capability-contracts
persist_ref: docs/features/cognitive-memory-capability-contracts
pbi_ref: AUT-299
document_id: PBI-MEM-03
execution_id: "a7f8c42d-5123-4718-b16a-998aab470279"
refinement_execution_id: "562e7f41-12a3-42ca-a7df-ff00748fc789"
norm_ref: features-documentation-pattern
agent: dedalo
phase: diseno-blueprint
version_spec: "1.0.0"
status: blueprint-ready
mayeuta_verdict: ok
laudo: cognitive-memory-capability-contracts-schemas-failclosed-f5
tracker_channel: ".SddIA/state/tracker-outbound/AUT-299.jsonl"
---

# Especificación técnica — cognitive-memory-capability-contracts

Entrada: `objectives.md` + `clarify.md` (laudos L-*) + semilla **PBI-MEM-03** / canal **AUT-299** (refine `562e7f41-…`, verdict `refined`). Dependencia cerrada: **AUT-298** / **PBI-MEM-01**.

## 0. Evidencia anclaje (revalidada Dedalo)

| Artefacto | Estado vivo | Implicación forja |
|-----------|-------------|-------------------|
| `capability-taxonomy.md` | Declara `memory.evolution_store` / `memory.pref_vector` / `memory.thought_graph` **1.0.0** (ids `memory:evolution-store` / `memory:pref-vector` / `memory:thought-graph`) | **No** mutar taxonomía (**L-TAX**) |
| `capability-contracts/index.md` | Solo `memory.pref_query` + `memory.pref_write` | Añadir **3** filas 1:1 vía forja |
| Disco `capability-contracts/` | **0** ficheros de los tres stems | `entity-manager` create ×3 |
| `verify_capability_contracts.rs` | `None => {}` si taxonomía sin disco **ni** índice | Fail-closed (**L-FAILCLOSED**) |
| `capabilities_manifest.rs` `fm_io_contracts` | Une `io_contracts:` legacy + `provides[].contract` | Genoma frontera ya tiene `provides` → F5 no vacío (**L-F5**) |
| `SddIA/tools/lancedb-memory-adapter.md` | `provides` de los tres contratos; sin clave `io_contracts` | Verificar proyección; **no** inventar subcomando QA (**L-NOCMD**) |
| `memory.pref_write` / `pref_query` | Envelope sin `namespace`/`trust_tier` | **Intactos** (**L-LEGACY**) |
| `ports/cognitive_memory/contract.rs` | `TrustTier` = `core_sovereign` \| `user_verified` \| `external_capsule` | Literales cerrados en schemas (**L-ATOM** / **L-PORT**) |
| Puerto Shared Kernel | AUT-298 APTO | **Cero** diff de puerto (**L-PORT**) |

## 1. Contexto y decisión

Publicar los tres contratos Sustrato B nombrados por taxonomía, indexarlos, cerrar el brazo silencioso de la aduana y asegurar proyección F5 de `io_contracts` en la cápsula frontera — frontera contractual verificable para el cutover MEM-02+.

| Vector | Laudo |
|--------|-------|
| Stems | **L-STEMS** — exactamente tres `{name}.schema.json` |
| Identidad | **L-XSDDIA** — `x-sddia` + fila índice 1:1 |
| SemVer | **L-SEMVER** — `1.0.0` = taxonomía |
| Átomo | **L-ATOM** — `namespace` + `trust_tier` (enum MEM-01) |
| Aduana | **L-FAILCLOSED** — hueco taxonomía↔disco↔índice ⇒ FAIL |
| F5 | **L-F5** — `io_contracts` no vacíos vía frontmatter genoma |
| Forja | **L-FORGE** — create gobernado; sync `index.md` |
| Legacy | **L-LEGACY** — no tocar pref_write/pref_query |
| Puerto | **L-PORT** — no mutar CognitiveMemoryPort |
| Cápsulas | **L-CAPSULE** — invariante post-forja; 0 DA-2 indebido |
| Alcance | **L-SCOPE** — fuera MEM-02/04/05 |
| Tracker | **L-TRACKER** — AUT-299; sin `docs/todos/` |
| Git | **L-GIT** — solo `skill:git-manager` |

## 2. Arquitectura objetivo

```mermaid
flowchart LR
  TAX["capability-taxonomy\n3 stems v1.0.0"] --> VERIFY["sddia-qa\nverify-capability-contracts"]
  DISK["3 × *.schema.json\n+ x-sddia"] --> VERIFY
  IDX["index.md filas 1:1"] --> VERIFY
  VERIFY -->|hueco| FAIL["FAIL fail-closed"]
  VERIFY -->|alineado| OK["ok: true"]
  GEN["genoma lancedb-memory-adapter\nprovides[].contract"] --> F5["capabilities-manifest F5\nio_contracts"]
```

Reglas de capas:

1. **Taxonomía** — SSOT de ids/versiones; este PBI **materializa** schemas, no inventa ids.
2. **Forja** — única vía de alta (`capability_contract` create); prohíbe edición manual de `x-sddia`/`hash_signature`.
3. **Aduana** — paridad disco↔índice↔taxonomía; brazo doble-ausencia deja de ser no-op.
4. **F5** — proyección desde genoma frontera; sin subcomando QA nuevo.

## 3. Contratos Sustrato B (**L-STEMS** / **L-XSDDIA** / **L-SEMVER** / **L-ATOM**)

### 3.1 Stems y rutas

| Stem | Archivo | `catalog[].id` | SemVer |
|------|---------|----------------|--------|
| `memory.evolution_store` | `SddIA/library/norms/capability-contracts/memory.evolution_store.schema.json` | `memory:evolution-store` | `1.0.0` |
| `memory.pref_vector` | `…/memory.pref_vector.schema.json` | `memory:pref-vector` | `1.0.0` |
| `memory.thought_graph` | `…/memory.thought_graph.schema.json` | `memory:thought-graph` | `1.0.0` |

### 3.2 Identidad (`x-sddia`)

Inyectada **solo** por forja create:

| Campo | Regla |
|-------|-------|
| `uuid` | UUID v4 único en catálogo |
| `version` | `1.0.0` (= taxonomía) |
| `hash_signature` | `sha256:<hex>` canónico **sin** clave `x-sddia` |

`schema_json` de entrada a create: objeto Draft 2020-12 **sin** `x-sddia`. Tras create, `sync_contract_index_row` añade fila en `index.md`.

### 3.3 Forma JSON Schema (corte Dedalo)

Familia envelope alineada a `memory.pref_*` (`exitCode` / `result` / `error_log`) **más** propiedades atómicas MEM-01.

**Común a los tres** (obligatorio):

| Propiedad | Schema | Regla |
|-----------|--------|-------|
| `exitCode` | `integer` | required |
| `namespace` | `string`, `minLength: 1` | required; opaco |
| `trust_tier` | `string` enum cerrado | required; exactamente `core_sovereign` \| `user_verified` \| `external_capsule` |
| `result` | `object` | stem-específico (abajo) |
| `error_log` | `string` | opcional |
| `additionalProperties` | `true` | paridad envelope legacy |

`$schema`: `https://json-schema.org/draft/2020-12/schema`  
`$id`: `https://sddia.local/capability-contracts/{stem}.schema.json`  
`title`: stem  
`type`: `object`  
`required`: `["exitCode", "namespace", "trust_tier"]`

**`result` por stem** (propiedades tipadas; no required internas salvo que Tekton endurezca):

| Stem | `result.properties` |
|------|---------------------|
| `memory.evolution_store` | `atom_id` (string), `revision_id` (string), `operation` (string) |
| `memory.pref_vector` | `preference_id` (string), `vector_ref` (string), `operation` (string) |
| `memory.thought_graph` | `node_id` (string), `edge_delta` (integer), `operation` (string) |

Plantilla canónica de `schema_json` (sin `x-sddia`; sustituir `STEM` / `RESULT_PROPS`):

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://sddia.local/capability-contracts/STEM.schema.json",
  "title": "STEM",
  "type": "object",
  "required": ["exitCode", "namespace", "trust_tier"],
  "properties": {
    "exitCode": { "type": "integer" },
    "namespace": { "type": "string", "minLength": 1 },
    "trust_tier": {
      "type": "string",
      "enum": ["core_sovereign", "user_verified", "external_capsule"]
    },
    "result": {
      "type": "object",
      "properties": { "/* RESULT_PROPS */": true },
      "additionalProperties": true
    },
    "error_log": { "type": "string" }
  },
  "additionalProperties": true
}
```

### 3.4 Invocación forja (**L-FORGE**)

Por cada stem:

```text
entity-manager / execute-process forge capability-contract
  lifecycle_operation: create
  entity_name: <stem>
  schema_version: "1.0.0"
  schema_json: <objeto §3.3 sin x-sddia>
```

Postcondición por stem: fichero en disco + fila `index.md` con `uuid`/`version`/`hash_signature` = `x-sddia`. **Prohibido** escribir a mano `x-sddia` o editar `hash_signature`.

## 4. Fail-closed aduana (**L-FAILCLOSED** / AC-2)

**Path:** `SddIA/tools/sddia-qa/src/verify_capability_contracts.rs` — bucle `load_taxonomy_catalog`.

### 4.1 Comportamiento actual (defectuoso)

```rust
match disk_versions.get(&stem) {
    Some(v) if v == ver => {}
    Some(v) => errors.push(/* mismatch SemVer */),
    None if index_rows.contains_key(&stem) => errors.push(/* ausente en disco */),
    None => {} // ← no-op: taxonomía sin disco ni índice
}
```

### 4.2 Comportamiento objetivo

```rust
match disk_versions.get(&stem) {
    Some(v) if v == ver => {}
    Some(v) => errors.push(format!(
        "{stem}: x-sddia.version ({v}) != capability-taxonomy ({ver})"
    )),
    None if index_rows.contains_key(&stem) => errors.push(format!(
        "contrato declarado en capability-taxonomy ausente en disco: {stem}.schema.json"
    )),
    None => errors.push(format!(
        "contrato declarado en capability-taxonomy ausente en disco e índice: {stem}.schema.json"
    )),
}
```

Semántica: cualquier contrato de taxonomía sin artefacto en disco falla; el mensaje distingue si la fila de índice ya existía (inconsistencia parcial) o si faltaba también el índice (hueco total — caso MEM-03 hoy).

### 4.3 Test mecánico

Añadir test en el módulo (tempdir o fixture aislada) que:

1. Simula catálogo con stem `X` ausente en disco e índice → `ok == false` y error con substring `ausente en disco e índice`.
2. Conserva `repo_capability_contracts_pass_qa_gate` verde **después** de materializar los tres schemas.

## 5. Proyección F5 `io_contracts` (**L-F5** / AC-3)

| Pieza | Detalle |
|-------|---------|
| Cápsula | `lancedb-memory-adapter` (`SddIA/tools/lancedb-memory-adapter/`) |
| Genoma | `SddIA/tools/lancedb-memory-adapter.md` — ya declara `provides[].contract` de los tres stems |
| Proyector | `fm_io_contracts` une lista legacy + `provides[].contract` |
| Oráculo | `sddia-qa capabilities-manifest --json` → ítem slug `lancedb-memory-adapter` con `io_contracts` **no vacío** conteniendo al menos los tres stems |

**Política Tekton:**

1. **Primario:** verificar proyección vía `provides` (sin editar genoma).
2. **Fallback** solo si el oráculo falla por genoma ilegible/ausente: añadir lista explícita `io_contracts:` con los tres stems y resellar `hash_signature` del genoma por vía gobernada — **sin** inventar subcomando QA ni ampliar `qa_io_contracts_ssot` (**L-NOCMD**).

## 6. Criterios de aceptación (trazabilidad)

| ID | Criterio | Verificación Tekton |
|----|----------|---------------------|
| **AC-1** | Tres stems en disco + `index.md` + taxonomía SemVer idéntico; `namespace` + `trust_tier` enum MEM-01 | Listado dir + filas índice + `verify-capability-contracts` + inspección schema |
| **AC-2** | Taxonomía sin disco e índice ⇒ FAIL (brazo `None => {}` cerrado) | Test unitario §4.3 + oráculo CLI |
| **AC-3** | F5 `io_contracts` no vacíos para `lancedb-memory-adapter` | `capabilities-manifest --json` |
| **AC-4** | `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; 0 DA-2 indebido | `verify-compiled-capsules --json`; sin mutar taxonomía / puerto / pref_* |

## 7. Touchpoints (mapa de forja)

| Path | Rol |
|------|-----|
| `SddIA/library/norms/capability-contracts/memory.evolution_store.schema.json` | Nuevo (forja) |
| `SddIA/library/norms/capability-contracts/memory.pref_vector.schema.json` | Nuevo (forja) |
| `SddIA/library/norms/capability-contracts/memory.thought_graph.schema.json` | Nuevo (forja) |
| `SddIA/library/norms/capability-contracts/index.md` | Sync automática forja |
| `SddIA/tools/sddia-qa/src/verify_capability_contracts.rs` | Fail-closed + test |
| `SddIA/tools/lancedb-memory-adapter.md` | Solo si fallback F5 |
| `docs/features/cognitive-memory-capability-contracts/{spec,plan,implementation,execution}.md` | Blueprint + forja |

**Fuera de touchpoints:** `ports/cognitive_memory/**`, `memory.pref_write.schema.json`, `memory.pref_query.schema.json`, `capability-taxonomy.md` (sin inventar ids), selector proveedor, poda símbolos, `memory-store-status`, `docs/todos/`.

## 8. Fuera de alcance

- Selector de proveedor / hardcodes runtime (**PBI-MEM-02** / AUT-300).
- Mutar puerto Shared Kernel (**AUT-298**).
- Poda ontológica (**PBI-MEM-04**).
- Subcomando QA `memory-store-status` / su `io_contracts` (**PBI-MEM-05**).
- Reescribir `memory.pref_write` / `memory.pref_query`.
- Inventar ids nuevos en taxonomía.
- Semillas Kaizen en `docs/todos/` desde Tekton/Argos.

## 9. Remisiones

| Ítem | Destino |
|------|---------|
| Clarificaciones | `clarify.md` (L-*) |
| Objetivos | `objectives.md` (O-MEM-03, O1–O4) |
| Semilla | **PBI-MEM-03** / refine `562e7f41-12a3-42ca-a7df-ff00748fc789` |
| Tracker | **AUT-299** → `.SddIA/state/tracker-outbound/AUT-299.jsonl` |
| Contrato familia | `capability-contracts-contract.md` |
| Puerto literales | `sddia-core/.../cognitive_memory/contract.rs` |
| Sucesores | MEM-02, MEM-04, MEM-05 |
