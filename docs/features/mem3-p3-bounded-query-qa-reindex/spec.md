---
feature_name: mem3-p3-bounded-query-qa-reindex
created: "2026-12-26"
updated: "2026-12-26"
process: feature
base: main
scope: "trust_tier core_sovereign en bounded_agent_memory; Err de query ≠ abstención limpia; store-status con modelo/dim reales por tabla; memory-maintain reindex por delegación; Vector_Memory_Indexed con modelo y dim efectivos del satélite; 0 B sddia-io; P7; KA-TOR-01"
branch_name: feat/mem3-p3-bounded-query-qa-reindex
persist_ref: docs/features/mem3-p3-bounded-query-qa-reindex
pbi_ref: AUT-349
document_id: PBI-CORE-MEM3-P3-BOUNDED-QUERY-QA-REINDEX
refinement_execution_id: "016586a2-ae05-421b-89a7-f8aab0e5ee56"
norm_ref: features-documentation-pattern
agent: dedalo
phase: diseno-blueprint
version_spec: "1.0.0"
status: blueprint-ready
mayeuta_verdict: ok
laudo: mem3-p3-bounded-query-qa-reindex
depends_on:
  - AUT-348
baseline_sha: 11a8db4f
tracker_channel: "linear:AUT-349"
execution_id: "d63f0e08-b078-4085-95c2-cf982b9e3dc1"
---
# Especificación técnica — mem3-p3-bounded-query-qa-reindex

Entrada: `objectives.md` + `clarify.md` (laudos L-*) + semilla **PBI-CORE-MEM3-P3-BOUNDED-QUERY-QA-REINDEX** / canal **AUT-349** (refine `016586a2-…`, verdict `refined`, `open_questions: []`).

## 0. Evidencia anclaje (revalidada Dedalo)

| Artefacto | Estado vivo | Implicación forja |
|-----------|-------------|-------------------|
| `bounded_agent_memory.rs` `bounded_agent_memory_budget()` | `top_k: Some(4)`, `max_tokens: Some(800)`, `max_results: 4`, `namespace: sddia.cognitive.native`, `status: active`, **`trust_tier: None`** | Inyectar `Some(TrustTier::CoreSovereign)` (**L-TIER**) |
| `query_bounded_atoms` | `port.query_atoms` `Err(_)` → `BoundedMemoryOutcome::Abstain`; `record_bounded_query_and_sample` persiste esa abstención con `memory_query_error: false` | Distinguir `QueryError` (**L-ERR**) |
| `enrich_agent_phase_bounded_memory` | Fallo al **resolver** el puerto sí marca `memory_query_error: true` (`write_error_abstention_sample`); el hueco es el `Err` de `query_atoms` | El sample de consulta fallida usa el mismo flag (**L-ERR**) |
| `BoundedQueryCapsulePort::query_atoms` | `exit_code != 0` → `InjectedFault("atoms.query capsule failed")` sin propagar `error`/`message` del cuerpo; **no** trata `success: false` | Conservar `Err` observable; el sample no depende del tipo Lance (**L-GUARD**) |
| `hard_filter_sql(&budget, true)` | `trust_tier` ausente → `InvalidRequest("trust_tier required for satellite hybrid query")`; test `hybrid_requires_trust_tier` | Con `core_sovereign` el filtro híbrido deja de rechazar por tier (**L-HYBRID**) |
| `memory_atom_project.rs` | Proyectores nativos usan `TrustTier::CoreSovereign` en `sddia.cognitive.native` | Fixtures bounded de hit nativo se alinean a `CoreSovereign` (**L-TEST**) |
| `InMemoryMemoryMock::matches_filters` | Si `budget.trust_tier` es `Some`, filtra `atom.trust_tier != tier` | Tests AUT-307 con `UserVerified` dejan de inyectar si no se alinean (**L-TIER** / **L-TEST**) |
| Tests `sample_atom` / `ac3_fragment_has_provenance_fields` | `TrustTier::UserVerified`; assert `trust_tier == "user_verified"` | Actualizar a `CoreSovereign` / `core_sovereign` |
| `EmbeddingError` | `ModelMismatch`, `DimensionMismatch`, `EmptyInput`, `ProviderUnavailable`, `InvalidResponse`. **No existe** `EmbeddingModelMismatch` | Consumir el `Err` del puerto/cápsula (**L-GUARD**) |
| `execute-process/Cargo.toml` | 26 deps de manifiesto; **0** `lancedb`/`arrow`/`tokio` | P7: 0 deps nuevas (**L-P7** / **L-PORT**) |
| `handlers/mod.rs` | 32 `pub mod` vivos (ancla Filtro A; no congelar el número mágico de handlers como Done) | 0 handlers nuevos; 0 ramas `match process_name` (**L-P7**) |
| `memory_store_status.rs` | Constantes `EMBEDDING_MODEL = "sddia-local-hashing-v1"` y `EMBEDDING_DIM = 384` estampadas en cada tabla; sondeo FS `filesystem_metadata` | Fuente real por tabla (**L-META** / **L-QA-DEPS**) |
| CLI vivo `sddia-qa memory-store-status --json` | 3 tablas (`evolution`, `memory_atoms`, `thought_graph_collection`) todas con hashing / 384; `store_rel` relativo; `success: true` | El informe miente el modelo tras cutover semántico |
| `sddia-qa/Cargo.toml` | **0** `lancedb`/`arrow`/`tokio`; tests `cargo_toml_has_no_store_deps` | Conservar (**L-QA-DEPS**) |
| `memory_maintain.rs` `normalize_actions` | Solo `compact_versions` \| `import_legacy`; `reindex` → acción desconocida | Admitir `reindex` + `dry_run` (**L-REINDEX-QA**) |
| `validate_table` maintain | `evolution\|memory_atoms\|thought_graph_collection\|all`; omitido → `all`; `user_preferences` fail-closed | Conservar (**L-TABLE**) |
| Satélite `resolve_reindex_table` / `op_reindex` | `table` obligatorio; `all` recorre evolution, memory_atoms, thought_graph_collection, user_preferences; ausente → `skipped: true` | QA propaga `all` si omite `table` (**L-TABLE**) |
| Satélite `evolution_ingest_telemetry` | Resultado vivo: `record_id`, `store_backend`, `table` (y `skipped` si `already_indexed`). **0** `embedding_model` / `embedding_dim` | El satélite reporta descriptor activo (**L-VMI**) |
| `publish_vector_memory_indexed` | `embedding_dim: sddia_core_memory::EMBEDDING_DIM`; omite `embedding_model`; **no** recibe el `result` del ingest | Payload desde el resultado satélite (**L-VMI**) |
| `vector-memory-indexed.md` v1.1.0 | REQUIRED `record_id`/`store_path`/`record_class`; OPTIONAL `embedding_dim`; **sin** `embedding_model` | Añadir OPTIONAL `embedding_model`; bump 1.2.0 (**L-EVENT**) |
| `capabilities_manifest.rs` | Slugs `memory-maintain` / `memory-store-status` e IO `*.output/1.0.0` ya presentes; flags `F_MEMORY_IO` / `F_JSON` | Sincronizar solo si el contrato IO nombra acciones; **0** slugs nuevos (**L-MANIFEST**) |
| `lancedb-memory-adapter.md` | Documenta compact/import; **no** documenta `reindex` ni status de embeddings | Actualizar la misma cápsula (sin tool nueva) |
| AUT-348 `validacion.md` | global APTO; `reindex` y guardia vivos | Dependencia cerrada (**L-DEP**) |
| KA-TOR-01 vivo | `binary_count == crate_count == 42`, `stale_count: 0`, `missing_count: 0`, `success: true` | Done = invariante, no conteo mágico (**L-CAPSULE**) |
| Git | Rama `feat/mem3-p3-bounded-query-qa-reindex`; HEAD `11a8db4f`; porcelain `docs/audits/AUT-349.md` + `docs/features/mem3-p3-bounded-query-qa-reindex/` | Persistencia documental de esta fase |

## 1. Contexto y decisión

AUT-348 dejó el espacio semántico, la guardia fail-closed y `reindex` en el satélite. El presupuesto bounded sigue con `trust_tier: None`, así que la consulta híbrida nativa es rechazada; un `Err` de `query_atoms` se registra como abstención limpia; QA informa hashing constante; `memory-maintain` no admite `reindex`; VMI hardcodea solo `EMBEDDING_DIM`.

Este corte desbloquea la consulta, hace observables los errores, expone metadatos reales y habilita `reindex` por delegación.

| Vector | Laudo |
|--------|-------|
| Misión | **L-MISSION** |
| Tier canónico | **L-TIER** / **L-HYBRID** |
| Error ≠ abstención limpia | **L-ERR** / **L-GUARD** |
| Puerto / P7 | **L-PORT** / **L-P7** |
| Metadatos reales | **L-META** / **L-QA-DEPS** |
| Reindex QA | **L-REINDEX-QA** / **L-TABLE** |
| VMI / evento | **L-VMI** / **L-EVENT** |
| Tests / Tekton | **L-TEST** / **L-TEKTON** |
| IO / cápsulas / DA-2 | **L-IO** / **L-CAPSULE** / **L-DA2** |
| Tracker / Git / alcance | **L-TRACKER** / **L-GIT** / **L-SCOPE** |

**Decisiones Dedalo que Mayeuta dejó abiertas (D5):**

1. **Lectura de metadatos reales (**L-META** / **L-QA-DEPS**):** se adopta **delegación RO al satélite**. Se descarta el metadato ligero sidecar: las tablas vivas aún no lo tienen y un fichero auxiliar quedaría stale. El sondeo FS de bytes/versiones/ANN de AUT-302 se conserva. QA **no** abre Lance.
2. **Op satélite nueva (misma cápsula):** `store.embedding_status`. Request: `operation`, `repository_path: "."`. Resultado: `tables[]` con `{table, present, row_count, embedding_model, embedding_dim, embedding_homogeneous}`. Lectura de columnas de sello; **0** KNN; **0** mutación. Tabla ausente → `present: false`. Tabla vacía → `row_count: 0`, `embedding_model`/`embedding_dim` `null`. Tabla homogénea → el par de sello. Tabla mixta → sello de la primera fila escaneada **y** `embedding_homogeneous: false`.
3. **Overlay QA:** `collect_report` sigue el scan FS. Si `store.present`, invoca `store.embedding_status` vía `resolve_memory_tool_id` + `invoke_tool_capsule_json`. Cruza por nombre lógico (`evolution` ↔ `evolution.lance`). Si el satélite falla: `embedding_model`/`embedding_dim` de cada tabla = `null` + `embedding_status_error`; **prohibido** fallback a constantes hashing. Tests `--lib` inyectan el overlay (trait/closure); **no** exigen binario satélite ni Lance.
4. **Descriptor para VMI:** `evolution.ingest_telemetry` (alta nueva **y** `already_indexed`) añade `embedding_model` = `embedder.descriptor().model` y `embedding_dim` = `embedder.descriptor().dim`. `publish_vector_memory_indexed` recibe el `result` del ingest. **Prohibido** usar en exclusiva `sddia_core_memory::EMBEDDING_DIM`. Si faltan modelo o dim tras indexación nueva: ingest sigue `ok`, **no** se emite VMI hardcodeado; se sella `vmi_missing_descriptor` en el retorno interno.
5. **Mapeo del `Err` de cápsula:** `BoundedQueryCapsulePort` trata `exit_code != 0` **o** `body.success == false` como `Err`. El mensaje usa `error`/`message` del cuerpo si existen; si no, el literal actual. `query_bounded_atoms` deja de tragar el `Err`. No se parsean variantes `EmbeddingError` en execute-process.
6. **Outcome interno:** `BoundedMemoryOutcome` gana variante `QueryError`. Sample: `outcome: "abstain"`, `memory_query_error: true`. Payload `bounded_cognitive_memory`: `{ "outcome": "abstain", "memory_query_error": true }`. Abstención Ok sin fragmentos: `memory_query_error: false` y payload sin flag de error. Fail-soft: la fase **no** aborta.
7. **Envelope `reindex` + `dry_run`:** QA admite action `reindex`. `dry_run` bool opcional, default `false`; no-bool → fail-closed. Envelope: `operation: "reindex"`, `repository_path: "."`, `table` validada (omitida → `all`), `dry_run`. Orden de actions: se conserva la regla vigente import-antes-de-compact cuando ambas aparecen; `reindex` permanece en el orden de primera aparición respecto al resto. Default de `actions` omitido sigue siendo solo `compact_versions`.
8. **Evento:** `embedding_model` entra en OPTIONAL de `Vector_Memory_Indexed`; versión `1.2.0` (aditivo). Actualización de catálogo por `action:execute-process` → proceso `entity-manager` (genoma); Dedalo no edita el `.md` de evento en esta fase.
9. **Fixtures:** `sample_atom` y asserts de fragmento pasan a `TrustTier::CoreSovereign` / `core_sovereign`. Oráculo híbrido `--lib` de execute-process: puerto spy que, con `query_text: Some` y `trust_tier: None`, devuelve el mismo `InvalidRequest` que `hard_filter_sql`. El crate execute-process **no** enlaza `LanceDbAtomsAdapter`.
10. **Radio KA-TOR-01:** la semilla declara execute-process + sddia-qa. Dedalo **toca el satélite** (ingest + `store.embedding_status`). Se resealan execute-process, sddia-qa **y** `lancedb-memory-adapter`. Done = `binary_count == crate_count`, no el literal «2 binarios» de la semilla (**L-CAPSULE** / laudo Mayeuta).

## 2. Arquitectura objetivo

```mermaid
flowchart TB
  PH["fase Mayeuta/Dedalo/Argos"] --> ENR["enrich_agent_phase_bounded_memory"]
  ENR --> BUD["budget trust_tier core_sovereign\ntop_k 4 / max_tokens 800"]
  BUD --> PORT["BoundedQueryCapsulePort\natoms.query memory.provider"]
  PORT --> SAT["lancedb-memory-adapter"]
  SAT --> HF["hard_filter_sql hybrid\nexige trust_tier"]
  PORT -->|Ok vacío| ABS["abstain memory_query_error false"]
  PORT -->|Err incl. mismatch| QE["abstain memory_query_error true"]
  PORT -->|Ok con fragmentos| INJ["inject"]
  QA1["sddia-qa memory-store-status"] --> FS["sondeo FS AUT-302"]
  QA1 --> ST["store.embedding_status RO"]
  ST --> SAT
  QA2["sddia-qa memory-maintain reindex"] --> RX["op reindex + dry_run + table all"]
  RX --> SAT
  ING["memory-evolution-ingest"] --> TEL["ingest_telemetry + descriptor"]
  TEL --> SAT
  TEL --> VMI["Vector_Memory_Indexed\nmodelo + dim efectivos"]
```

Reglas de capas:

1. **execute-process** consulta por cápsula; **0** `LanceDbAtomsAdapter`; **0** deps store.
2. **sddia-qa** delega; **0** Lance; overlay de stamps inyectable en `--lib`.
3. **Satélite** es la única pieza que lee sellos Lance y ejecuta `reindex`.
4. **Prohibido:** relajar `hard_filter_sql`; crear `EmbeddingModelMismatch`; constantes hashing como única fuente; abrir Lance desde QA; diff `sddia-io`; handlers P7; `docs/todos/`; consulta Tekton.

## 3. Consulta bounded (**L-TIER** / **L-HYBRID** / **L-ERR** / **L-GUARD** / **L-PORT**)

### 3.1 Presupuesto

```rust
pub fn bounded_agent_memory_budget() -> QueryBudget {
    QueryBudget {
        max_results: 4,
        max_scan: None,
        namespace: Some(NS_NATIVE.into()),
        trust_tier: Some(TrustTier::CoreSovereign),
        top_k: Some(4),
        max_tokens: Some(800),
        domain: None,
        collection: None,
        status: Some(STATUS_ACTIVE.into()),
    }
}
```

El envelope de cápsula serializa `trust_tier: "core_sovereign"`. `query_text` sigue siendo la semilla ≤512 chars cuando existe.

### 3.2 Outcome y sample

| Resultado de `query_atoms` | `BoundedMemoryOutcome` | Sample | Payload fase |
|----------------------------|------------------------|--------|--------------|
| `Ok` + ≥1 fragmento inyectable | `Inject` | `inject`, `memory_query_error: false` | `{outcome: inject, fragments}` |
| `Ok` + 0 inyectables | `Abstain` | `abstain`, `memory_query_error: false` | `{outcome: abstain}` |
| `Err` (cápsula, storage, mismatch) | `QueryError` | `abstain`, `memory_query_error: true` | `{outcome: abstain, memory_query_error: true}` |

Resolución de puerto fallida conserva `write_error_abstention_sample`.

### 3.3 Oráculo híbrido sin Lance en el orquestador

Spy `CognitiveMemoryPort`:

- Si `req.query_text.is_some()` y `req.budget.trust_tier.is_none()` → `Err(InvalidRequest("trust_tier required for satellite hybrid query"))`.
- Tras el corte, `query_bounded_atoms(&spy, Some("semilla"))` **no** produce ese `Err`.
- El spy registra `last_budget.trust_tier == Some(CoreSovereign)`.

Test auxiliar fuera de AC-5 (no sustituye): satélite/`lancedb_atoms_repo` `hard_filter_sql` con el presupuesto bounded y `require_trust_tier = true` → `Ok`.

## 4. Store-status (**L-META** / **L-QA-DEPS** / **L-DA2** / AC-2)

### 4.1 Contrato satélite `store.embedding_status`

```json
{
  "request": {
    "operation": "store.embedding_status",
    "repository_path": "."
  }
}
```

Resultado mínimo por tabla física presente bajo `lancedbStore` (incluye `user_preferences` si existe; QA solo overlayea las tablas que ya lista el scan `.lance`):

| Campo | Regla |
|-------|-------|
| `table` | Nombre lógico sin sufijo `.lance` |
| `present` | bool |
| `row_count` | u64 |
| `embedding_model` | string \| null |
| `embedding_dim` | u32 \| null |
| `embedding_homogeneous` | bool; `true` si 0 filas o un único par de sello |

0 rutas absolutas. Store ausente → `tables: []`, `success` de cápsula true.

### 4.2 Informe QA

Cada ítem de `tables[]` conserva `name`, `table_rel`, `uncompacted_versions`, `logical_bytes`, `ann_indices` y sustituye modelo/dim por el overlay. Campos nuevos opcionales: `embedding_homogeneous`, `embedding_row_count`. `store.probe` permanece `filesystem_metadata` para bytes; el overlay se declara `embedding_probe: "satellite_row_stamp"`.

Store ausente: no exige invoke; `tables: []`; `success: true` (**empty-safe** AUT-302).

Eliminar las constantes `EMBEDDING_MODEL` / `EMBEDDING_DIM` como fuente del informe. Un test `include_str` del módulo productivo (fuera de `cfg(test)`) no debe contener esas constantes como única fuente.

## 5. Maintain `reindex` (**L-REINDEX-QA** / **L-TABLE** / AC-3)

Request Canal 1:

```json
{
  "actions": ["reindex"],
  "table": "all",
  "dry_run": true
}
```

| Campo | Regla |
|-------|-------|
| `actions` | Admite `reindex` además de las dos previas; desconocida → fail-closed |
| `table` | Igual que hoy; omitida → `all`; `preferences` / `user_preferences` → fail-closed en QA |
| `dry_run` | Solo se propaga en el envelope `reindex`; default `false` |

Envelope satélite:

```json
{
  "request": {
    "operation": "reindex",
    "repository_path": ".",
    "table": "all",
    "dry_run": false
  }
}
```

QA propaga `result` del satélite (incluye `tables[]` en modo `all`). 0 lógica Lance en el módulo (conservar `module_has_no_lancedb_import_marker`). Compact/import intactos.

## 6. Vector_Memory_Indexed (**L-VMI** / **L-EVENT** / AC-4)

`publish_vector_memory_indexed(..., ingest_result)`:

- `embedding_dim` ← `ingest_result.embedding_dim`
- `embedding_model` ← `ingest_result.embedding_model`
- Resto del payload REQUIRED/OPTIONAL vigente se conserva.

Mock `EvolutionIngestPort` en `--lib` de execute-process devuelve modelo/dim sintéticos distintos de cualquier constante residual; el test afirma esos valores en el payload publicado (o en el constructor puro del payload si el publish EDA se aísla).

Catálogo: OPTIONAL `embedding_model`; versión 1.2.0. Emisor autorizado sigue siendo solo `memory-evolution-ingest`.

## 7. Criterios de aceptación y oráculos mecánicos

Ningún AC se verifica **solo** con grep manual al cierre. Cada oráculo es test o subcomando `sddia-qa`.

| ID | Criterio | Oráculo mecánico ejecutable |
|----|----------|-----------------------------|
| **AC-1** | Presupuesto con `trust_tier` canónico `core_sovereign`; híbrido con `query_text: Some` no es rechazado por tier ausente; `Err` → sample `abstain` + `memory_query_error: true`; Ok sin fragmentos → `memory_query_error: false` | Tests `--lib` execute-process: assert presupuesto; spy híbrido §3.3; puerto que devuelve `Err(InjectedFault("model mismatch: …"))` → sample error; mock vacío → abstención limpia; fixtures `CoreSovereign` |
| **AC-2** | `memory-store-status --json` reporta modelo/dim reales por tabla; 0 abs host; `cargo_toml_has_no_store_deps` verde | Tests `--lib` sddia-qa: overlay inyectado con modelo ≠ `sddia-local-hashing-v1` aparece en el informe; constantes hashing ausentes como única fuente; DA-2; Cargo.toml |
| **AC-3** | `memory-maintain --json` acepta `reindex` y `dry_run`; fail-closed; propaga satélite; 0 Lance en QA | Tests `--lib`: `normalize_actions` admite `reindex`; envelope `operation/table/dry_run`; `preferences` y action desconocida → `Err`; omitir `table` → `all`; marker sin `use lancedb` |
| **AC-4** | Payload VMI con `embedding_dim` y `embedding_model` efectivos del satélite; deja de usarse en exclusiva `EMBEDDING_DIM` | Test `--lib` execute-process con ingest mock; test satélite `--lib` (auxiliar) de ingest reporta descriptor |
| **AC-5** | Comando `--lib` exacto de la semilla verde; diff `sddia-io` 0 B; `verify-compiled-capsules` invariante | `RUSTFLAGS="-Dwarnings" cargo test --manifest-path SddIA/Cargo.toml -p execute-process -p sddia-qa --lib`; diff git-manager `SddIA/sddia-io/` vs `origin/main` vacío; `sddia-qa verify-compiled-capsules --json` → `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. **Sin** número mágico |

Oráculos auxiliares (no sustituyen AC-5): `cargo test -p lancedb-memory-adapter --lib` (ingest descriptor + `store.embedding_status` + `reindex` intacto); `hard_filter_sql` con presupuesto bounded.

### 7.1 Ola 0 — oráculo primero (`KZ-PRM-01`)

El comando AC-5 en baseline **puede** estar verde (tests viejos). Eso **no** autoriza Ola 1. T0 añade **solo** los tests nuevos nombrados de §7; la captura `docs/features/mem3-p3-bounded-query-qa-reindex/oracle-red.log` debe quedar en rojo (assert fallido o símbolo aún ausente). Sin `oracle-red.log` **no** se autoriza código productivo.

Baseline hermético (porcelain, raíz sin `.events`/`orchestration`/`telemetry`/`_lab`, `systemctl --user`, tests con entorno limpio) se registra en `execution.md` al inicio de forja.

### 7.2 Invariantes de cierre

- **KA-TOR-01** / **L-CAPSULE**: invariante; radio = execute-process + sddia-qa + satélite (por metadatos).
- `execution.md` sin literales prohibidos de cierre documental.
- `validacion.md` mapa plano `AC-n: APTO`.
- 0 ficheros nuevos en `docs/todos/`.
- Git solo `skill:git-manager`.
- Tekton sin `query_atoms`.

## 8. Touchpoints (mapa de forja)

| Path | Rol |
|------|-----|
| `SddIA/engine/execute-process/src/engine/bounded_agent_memory.rs` | Tier, `QueryError`, sample, fixtures, oráculos AC-1 |
| `SddIA/engine/execute-process/src/engine/memory_evolution_ingest_core.rs` | VMI desde resultado satélite |
| `SddIA/tools/sddia-qa/src/memory_store_status.rs` | Overlay stamps; 0 constantes como fuente |
| `SddIA/tools/sddia-qa/src/memory_maintain.rs` | Action `reindex` + `dry_run` |
| `SddIA/tools/sddia-qa/src/capabilities_manifest.rs` | Solo si el brazo IO debe nombrar `reindex`; 0 slugs nuevos |
| `SddIA/tools/lancedb-memory-adapter/src/lib.rs` | Ingest descriptor; op `store.embedding_status`; tests |
| `SddIA/tools/lancedb-memory-adapter.md` | Documentar `reindex` y `store.embedding_status` |
| `SddIA/events/domain/vector-memory-indexed.md` | OPTIONAL `embedding_model`; v1.2.0 vía entity-manager |
| `docs/features/mem3-p3-bounded-query-qa-reindex/{spec,plan,implementation,execution,validacion,oracle-red.log,oracle-green.log}` | Blueprint + forja + oráculos |

**Fuera de touchpoints:** `SddIA/sddia-io/**`, relajar `hard_filter_sql`, crear `EmbeddingModelMismatch`, `LanceDbAtomsAdapter` en execute-process, deps store en QA o execute-process, consulta Tekton, `docs/todos/`, reabrir cutover de embeddings.

`hard_filter_sql` y el adapter Lance se **consumen**, no se reabren.

## 9. Blast radius de cápsulas

Recompilar con `-p` (sin `--workspace`), `CARGO_TARGET_DIR=SddIA/target`:

- Obligatorio: `execute-process`, `sddia-qa`, `lancedb-memory-adapter`.
- Cualquier otra cápsula cuyo digest de fuente (path-deps) cambie. Si el oráculo marca stale, rebuild `-p` de ese nombre. El Done es el invariante AC-5.

Resellar `release` y `profile: "debug"`.

Si se muta el evento de catálogo: `sddia-qa audit-eda-coverage --scan --json` con `orphan_count == 0` o backfill canónico.

## 10. Fuera de alcance

- Reabrir AUT-347/AUT-348, cutover de embeddings o consulta Tekton.
- Relajar `hard_filter_sql` o dejar `trust_tier: None`.
- Crear `EmbeddingModelMismatch` o meter `LanceDbAtomsAdapter` en execute-process.
- Añadir `lancedb`/`arrow`/`tokio` a `sddia-qa` o a `execute-process`.
- Implementar `reindex` Lance dentro de QA.
- Mutar `sddia-io` o añadir handlers P7.
- Semillas Kaizen en `docs/todos/`.
- Sidecar de metadatos como fuente primaria.
- Tratar el literal «2 binarios» de la semilla como oráculo de Done.

## 11. Remisiones

| Ítem | Destino |
|------|---------|
| Clarificaciones | `clarify.md` (L-*) |
| Objetivos | `objectives.md` (O-MEM3-P3, O1–O5, AC-1…AC-5) |
| Semilla | **PBI-CORE-MEM3-P3-BOUNDED-QUERY-QA-REINDEX** / refine `016586a2-ae05-421b-89a7-f8aab0e5ee56` |
| Tracker | **AUT-349** (Linear) / `.SddIA/state/tracker-outbound/AUT-349.jsonl` |
| Dependencia | **AUT-348** / `docs/features/mem3-p2-semantic-adapter-reindex/` APTO |
| Consulta acotada | **AUT-307** / `docs/features/bounded-agent-memory-query/` |
| QA status / maintain | **AUT-302** / **AUT-306** |
| Proceso | `SddIA/library/codexes/codex-software-engineering/process/feature.md` |
| Patrón | `[PATTERN-b6a9ed14-3a0d-4f5b-8444-d1b867335daf]` ssot-paths-resolution |
| Sucesor | Ola 3 cierra MEM3; no hay P4 en este PBI |
