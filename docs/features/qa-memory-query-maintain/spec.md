---
feature_name: qa-memory-query-maintain
created: "2026-12-20"
updated: "2026-12-20"
process: feature
purpose: Blueprint mecanizable — sddia-qa memory-query / memory-maintain vía memory.provider sin lancedb en QA (PBI-MEM2-02 / AUT-306)
base: main
scope: módulos memory_query + memory_maintain en sddia-qa; slugs F5 + qa_io_contracts_ssot; delegación invoke_tool_capsule_json al proveedor resuelto (atoms.query; evolution.compact_versions + evolution.import_legacy)
branch_name: feat/qa-memory-query-maintain
persist_ref: docs/features/qa-memory-query-maintain
pbi_ref: AUT-306
document_id: PBI-MEM2-02
execution_id: "8f09d2be-8fe6-407f-9019-f7619ad54a4f"
refinement_execution_id: "80936b48-fec9-4b2d-8969-2882cf8310a8"
norm_ref: features-documentation-pattern
agent: dedalo
phase: diseno-blueprint
version_spec: "1.0.0"
status: blueprint-ready
mayeuta_verdict: ok
laudo: qa-memory-query-maintain-di-delegate-no-lancedb
tracker_channel: ".SddIA/state/tracker-outbound/AUT-306.jsonl"
depends_on:
  - AUT-303
  - AUT-304
---

# Especificación técnica — qa-memory-query-maintain

Entrada: `objectives.md` + `clarify.md` (laudos L-*) + semilla **PBI-MEM2-02** / canal **AUT-306** (refine `80936b48-…`, verdict `refined`). Dependencias cerradas: **AUT-303** / **PBI-MEM2-01** y **AUT-304** / **PBI-MEM2-06** (`validacion.md` global APTO).

Esta spec fija contratos JSON Canal 1, forma de invoke satélite, touchpoints y oráculos; **no** reabre los laudos Mayeuta.

## 0. Evidencia anclaje (revalidada Dedalo)

| Artefacto | Estado vivo (2026-12-20) | Implicación forja |
|-----------|--------------------------|-------------------|
| `qa_command_slugs()` | Incluye `memory-store-status`; **no** `memory-query` ni `memory-maintain` | Añadir ambos slugs (**L-CMD** / AC-4) |
| `qa_io_contracts_ssot` | Brazo solo `memory-store-status` → `sddia.qa.memory-store-status.output/1.0.0`; resto `Vec::new()` | Brazos nuevos con ids §4 (**L-IO**) |
| `QA_CLI_FLAG_TABLE` | Fila `memory-store-status` + `F_JSON`; sin query/maintain | Filas + flags §3 (**L-JSON**) |
| `memory_store_status.rs` | RO + `resolve_memory_tool_id(CAP_EVOLUTION_STORE)`; **sin** spawn cápsula | Patrón frontera CLI; query/maintain **sí** invocan (**L-PATTERN**) |
| `sddia-qa/Cargo.toml` | Dep `execute-process`; **sin** `lancedb`/`arrow`/`tokio` | Mantener (**AC-3** / **L-DEPS**) |
| `resolve_memory_tool_id` | MAN-36: SO → instancia → global → binding | Misma resolución (**L-PROVIDER**) |
| `invoke_tool_capsule_json` | Usado en `memory_evolution_ingest_core` | Canal de delegación QA→satélite (**L-DELEGATE**) |
| Ops consulta (dep) | AUT-303 APTO — satélite `atoms.query` (+ familia `atoms.*`) | Query mapea a `atoms.query` (**L-QUERY**) |
| Ops maintain (dep) | AUT-304 APTO — `evolution.compact_versions` + `evolution.import_legacy` | Maintain orquesta esas dos ops (**L-MAINTAIN**) |
| Baseline DoR | `003a55c3` | Ancla refine-item |

## 1. Contexto y decisión

Exponer en Canal 1 **`sddia-qa memory-query --json`** y **`sddia-qa memory-maintain --json`** que delegan en el proveedor resuelto por `memory.provider`, con `io_contracts` poblados y **sin** contaminar `sddia-qa` con deps de store.

| Vector | Laudo |
|--------|-------|
| Misión | **L-MISSION** — primitiva Canal 1 query + maintain |
| Query | **L-QUERY** — delega consulta MEM2-01 (`atoms.query`) |
| Maintain | **L-MAINTAIN** — delega compactación + migración MEM2-06 |
| Proveedor | **L-PROVIDER** — `resolve_memory_tool_id` + `memory.provider` |
| CLI | **L-CMD** / **L-JSON** — slugs + `--json` obligatorio |
| Deps | **L-DEPS** — 0 `lancedb`/`arrow`/`tokio` en Cargo QA |
| IO / F5 | **L-IO** / **L-F5** — ids §4; `io_contracts` no vacíos |
| DA-2 | **L-DA2** — 0 abs host en JSON emitido |
| Cápsulas | **L-CAPSULE** — invariante sin número mágico |
| Patrón | **L-PATTERN** — frontera delgada + DI; no reimplementar Lance |
| Alcance | **L-SCOPE** — fuera MEM-02…04; no mutar `memory-store-status` |
| Tracker | **L-TRACKER** — AUT-306; sin `docs/todos/` |
| Git | **L-GIT** — solo `skill:git-manager` |

### 1.1 Decisiones Dedalo (huecos D5 Mayeuta)

| Hueco | Decisión fija |
|-------|---------------|
| Forma invoke | `invoke_tool_capsule_json(repo, &tool_id, &envelope, false)` tras `resolve_memory_tool_id(repo, CAP_EVOLUTION_STORE)` — mismo fallback binding que `memory-store-status` / ingest; override `memory.provider` / `SDDIA_MEMORY_PROVIDER` aplica (**L-PROVIDER**). |
| Op query | Única op satélite: **`atoms.query`**. QA **no** reexpone `atoms.upsert`/`get`/`delete` en este PBI. |
| Ops maintain | Orquestación de **`evolution.compact_versions`** y **`evolution.import_legacy`** (ops ya forjadas AUT-304). QA no compacta por FS ni reimplementa import. |
| Ids `io_contract` | `sddia.qa.memory-query.output/1.0.0` y `sddia.qa.memory-maintain.output/1.0.0` (**L-IO**). |
| Capability fallback | `CAP_EVOLUTION_STORE` (`memory:evolution-store`) — el tool default (`lancedb-memory-adapter`) ya despacha `atoms.*` y `evolution.*`; no se inventa capability nueva ni selector genómico. |
| `repository_path` en request cápsula | Token relativo al cúmulo: literal `"."` (cwd = raíz repo vía `find_repo_root()`). **Prohibido** embeber `repo.display()` absoluto en el envelope si el satélite lo refleja en result; salida Canal 1 siempre pasa por `sanitize_value` + gate DA-2. |

## 2. Arquitectura objetivo

```mermaid
flowchart LR
  QCLI["sddia-qa memory-query --json"] --> QMOD["memory_query::run"]
  MCLI["sddia-qa memory-maintain --json"] --> MMOD["memory_maintain::run"]
  QMOD --> DI["resolve_memory_tool_id\nCAP_EVOLUTION_STORE"]
  MMOD --> DI
  DI --> INV["invoke_tool_capsule_json"]
  QMOD -->|atoms.query| INV
  MMOD -->|evolution.compact_versions\nevolution.import_legacy| INV
  INV --> CAP["tool id resuelto\n(default lancedb-memory-adapter)"]
  QMOD --> DA2["sanitize_value +\njson_has_absolute_host_paths"]
  MMOD --> DA2
  CAP -.->|sin link en Cargo QA| STORE["LanceDB / satélite"]
  STATUS["memory-store-status\nRO intacto"] -.->|no mutar| QMOD
```

Reglas de capas:

1. **CLI QA** → parse flags + request JSON; resolución DI; invoke; proyección de respuesta Canal 1; DA-2 en emit.
2. **Proveedor** → cápsula satélite ya existente; QA **no** abre tablas Lance.
3. **Prohibido** → deps store en Cargo QA; reimplementar KNN/compact/import; hardcode tool id; mutar `memory-store-status`; absorber MEM-02/03/04.

## 3. Superficie CLI (**L-CMD** / **L-JSON**)

### 3.1 Invocaciones canónicas

```text
SDDIA_ALLOW_STALE_RUNTIME=0 <sddia_qa_release> memory-query --json [--request-file <REL>]
SDDIA_ALLOW_STALE_RUNTIME=0 <sddia_qa_release> memory-maintain --json [--request-file <REL>]
```

| Regla | Detalle |
|-------|---------|
| `--json` | **Obligatorio** en ambos; sin flag → stderr breve + exit `1` |
| Request | Envelope JSON por stdin **o** `--request-file` (ruta relativa al repo; rechazo si absoluta) |
| `cwd` efectivo | Raíz de repo vía `find_repo_root()` |
| Flags tabla F5 | `F_JSON` + flag opcional `--request-file` (`takes_value`, no required, hint `PATH`) — nueva constante `F_MEMORY_IO` compartida por ambos slugs |

### 3.2 Registro

| Touch | Cambio |
|-------|--------|
| `lib.rs` | `pub mod memory_query;` + `pub mod memory_maintain;` |
| `main.rs` `usage()` | líneas `memory-query --json` / `memory-maintain --json` |
| `main.rs` `match cmd` | brazos → `sddia_qa::memory_query::run` / `memory_maintain::run` |
| `capabilities_manifest.rs` | slugs en `qa_command_slugs` (orden alfabético estable del array actual); brazos `qa_io_contracts_ssot`; filas `QA_CLI_FLAG_TABLE` con `F_MEMORY_IO` |

**Invariante F5:** `QA_CLI_FLAG_TABLE` permanece 1:1 con `qa_command_slugs()` (test `aut272_cli_flags_parity_with_slugs` debe seguir verde). **Prohibido** fijar conteo numérico de `qa_commands` en ACs/docs.

## 4. Contratos JSON Canal 1 (**L-IO** / **L-F5** / **L-DA2**)

### 4.1 Identidades

| Slug | `output_schema.$id` / SSOT | `schema_version` |
|------|----------------------------|------------------|
| `memory-query` | `sddia.qa.memory-query.output/1.0.0` | `1.0.0` |
| `memory-maintain` | `sddia.qa.memory-maintain.output/1.0.0` | `1.0.0` |

Paridad peers: constantes Rust en cada módulo + brazo `qa_io_contracts_ssot`; **sin** exigir `.schema.json` físico en este PBI.

### 4.2 Request — `memory-query`

Cuerpo (stdin / file) — campos del satélite `atoms.query` (MEM2-01), sin envolver ops ajenas:

```json
{
  "budget": {
    "max_results": 8,
    "trust_tier": "core_sovereign",
    "namespace": "optional",
    "domain": null,
    "collection": null,
    "status": null,
    "top_k": null,
    "max_tokens": null,
    "max_scan": null
  },
  "query_text": "optional",
  "query_embedding": null
}
```

Validación QA (fail-closed, exit `1`):

- `budget` objeto presente; `max_results` > 0.
- Camino satélite híbrido exige `trust_tier` (**L-HYBRID** MEM2-01): si ausente → error tipado sin invoke.
- No aceptar campos de maintain en este slug.

Envelope hacia cápsula:

```json
{
  "request": {
    "operation": "atoms.query",
    "repository_path": ".",
    "budget": { },
    "query_text": null,
    "query_embedding": null
  }
}
```

### 4.3 Request — `memory-maintain`

```json
{
  "actions": ["compact_versions", "import_legacy"],
  "legacy_json_rel": null
}
```

| Campo | Regla |
|-------|-------|
| `actions` | Array no vacío; solo literales `compact_versions` \| `import_legacy`; dedupe preservando orden de primera aparición |
| Default si omitido | `actions: ["compact_versions", "import_legacy"]` |
| `legacy_json_rel` | Opcional; solo aplica a `import_legacy`; relativo; absoluto → rechazo **antes** de invoke |

Por cada action, un invoke independiente:

| Action | `operation` satélite |
|--------|----------------------|
| `compact_versions` | `evolution.compact_versions` |
| `import_legacy` | `evolution.import_legacy` (+ `legacy_json_rel` si set) |

### 4.4 Response — `memory-query` (stdout, una línea)

```json
{
  "schema_version": "1.0.0",
  "success": true,
  "output_schema": { "$id": "sddia.qa.memory-query.output/1.0.0" },
  "active_provider": "lancedb-memory-adapter",
  "operation": "atoms.query",
  "result": { }
}
```

| Campo | Regla |
|-------|-------|
| `success` | `true` si resolve+invoke OK y cápsula `success != false` / `exit_code == 0`; else `false` + `error` tipado (mensaje sin abs host) |
| `active_provider` | Tool id normalizado (sin prefijo `tool:`); si resolve falla → `null` + `provider_resolution_error` |
| `result` | Cuerpo `result` (o body) de la cápsula, **sanitizado**; nunca reemitir paths absolutos |

### 4.5 Response — `memory-maintain`

```json
{
  "schema_version": "1.0.0",
  "success": true,
  "output_schema": { "$id": "sddia.qa.memory-maintain.output/1.0.0" },
  "active_provider": "lancedb-memory-adapter",
  "actions": [
    {
      "action": "compact_versions",
      "operation": "evolution.compact_versions",
      "success": true,
      "result": { "table": "evolution", "compacted": true }
    },
    {
      "action": "import_legacy",
      "operation": "evolution.import_legacy",
      "success": true,
      "result": {
        "table": "evolution",
        "legacy_json_rel": ".SddIA/vector_store/evolution",
        "imported_count": 0,
        "source_retained": true
      }
    }
  ]
}
```

| Campo | Regla |
|-------|-------|
| `success` | `true` iff **todas** las actions invocadas OK; fallo parcial → `success: false` + detalle por action |
| Orden | Mismo orden que `actions` normalizado |
| Stop-on-error | **No** — intentar remaining actions; reportar cada una (oráculos independientes AUT-304) |

### 4.6 Invariantes DA-2

- Emit vía `sanitize_value(repo, body)` + gate `json_has_absolute_host_paths`; violación → stderr + exit `1`.
- **0** rutas absolutas de host en **ningún** valor JSON de salida.
- Paths solo relativos al repo, basename, o tokens de cúmulo.

## 5. Módulos y API (**L-DELEGATE** / **L-PATTERN**)

### 5.1 Touch list

| Path | Rol |
|------|-----|
| `SddIA/tools/sddia-qa/src/memory_query.rs` | `run`, parse request, resolve, invoke `atoms.query`, emit DA-2, vacunas `--lib` |
| `SddIA/tools/sddia-qa/src/memory_maintain.rs` | `run`, parse actions, resolve once, invoke compact/import, emit DA-2, vacunas |
| `SddIA/tools/sddia-qa/src/lib.rs` | `pub mod` ambos |
| `SddIA/tools/sddia-qa/src/main.rs` | usage + match |
| `SddIA/tools/sddia-qa/src/capabilities_manifest.rs` | slugs + IO SSOT + `F_MEMORY_IO` |
| `SddIA/tools/sddia-qa/Cargo.toml` | **Sin** deps store (**AC-3**); `execute-process` ya aporta invoke/resolve |
| `docs/features/qa-memory-query-maintain/{spec,plan,implementation,execution}.md` | Blueprint + forja |

**Fuera de touchpoints:** `memory_store_status.rs` (comportamiento); `CognitiveMemoryPort` / trait kernel; schemas Genoma `memory.*`; selector genómico MEM-02; `lancedb-memory-adapter` (ops nuevas); `docs/todos/`; deps `lancedb`/`arrow`/`tokio` en QA.

### 5.2 API pública mínima

```rust
// memory_query.rs
pub fn run(repo: &Path, args: &[String]) -> i32;
pub fn build_atoms_query_envelope(request: &Value) -> Result<Value, String>;

// memory_maintain.rs
pub fn run(repo: &Path, args: &[String]) -> i32;
pub fn normalize_actions(request: &Value) -> Result<Vec<&'static str>, String>;
```

Helpers internos: lectura request (stdin / `--request-file`), `resolve_memory_tool_id`, `invoke_tool_capsule_json`, proyección respuesta, `emit` DA-2 (espejo `memory_store_status::emit`).

### 5.3 Semántica de delegación (oráculo AC-1 / AC-2)

| AC | Prueba de delegación |
|----|----------------------|
| AC-1 | Envelope emitido contiene `"operation":"atoms.query"`; tool id = resultado de `resolve_memory_tool_id`; **0** imports `lancedb` en módulo |
| AC-2 | Por cada action, envelope con `evolution.compact_versions` / `evolution.import_legacy`; misma resolución DI; **0** lógica de compact/import local |

Vacunas unitarias pueden stubbear el port de invoke (trait local / inyección de closure) **o** assert estático del envelope + test de ausencia de deps; no exigir Lance en CI de `sddia-qa --lib`.

## 6. Criterios de aceptación (trazabilidad)

| ID | Criterio | Verificación Tekton / Argos |
|----|----------|-----------------------------|
| **AC-1** | `memory-query --json` delega consulta en proveedor `memory.provider` | Vacuna envelope `atoms.query` + resolve; CLI release con stub/cápsula si lab | 
| **AC-2** | `memory-maintain --json` delega compactación y migración | Vacuna envelopes ambas ops; actions parciales |
| **AC-3** | Cargo QA sin `lancedb`/`arrow`/`tokio` | Grep líneas productivas `Cargo.toml` + test espejo `cargo_toml_has_no_store_deps` |
| **AC-4** | F5 lista ambos slugs con `io_contracts` no vacíos | `qa_io_contracts_ssot` + `capabilities-manifest --json` |
| **AC-5** | JSON sin rutas absolutas de host | `sanitize_value` + `!json_has_absolute_host_paths` |
| **AC-6** | `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; sin número mágico de binarios | `verify-compiled-capsules --json` post-seal (KA-TOR-01) |

### 6.1 Invariantes de cierre

- **Cápsulas:** solo predicados de igualdad; prohibido fijar conteo numérico en ACs/docs (**L-CAPSULE**).
- **`execution.md`:** no citar literales prohibidos/descartados de `clarify.md` (`apto_coherence`).
- **`validacion.md`:** `checks` mapa plano `AC-n: APTO` (`AC-1`…`AC-6`).
- **KM:** 0 ficheros nuevos bajo `docs/todos/` desde Tekton/Argos/Dedalo.
- **ecryptfs:** fixtures/tests con `file_name.len() <= 128` B.

## 7. Oráculos mecánicos

Vacunas `--lib` (`cargo test -p sddia-qa --lib` vía Cerbero / `run-cargo-test`):

| ID | Caso | Expectativa |
|----|------|-------------|
| AC-1a | `build_atoms_query_envelope` | `operation == atoms.query`, `repository_path == "."` |
| AC-1b | sin `--json` | exit `1` |
| AC-2a | `normalize_actions` default | ambas actions en orden |
| AC-2b | action desconocida / absoluto `legacy_json_rel` | `Err` sin invoke |
| AC-3a | `Cargo.toml` | 0 deps store |
| AC-4a | SSOT | `qa_io_contracts_ssot("memory-query"\|"memory-maintain")` no vacío; slugs en `qa_command_slugs` |
| AC-5a | JSON serializado fixture | `!json_has_absolute_host_paths` tras `sanitize_value` |

**Ola 0 (rojo documentado):** baseline sin slugs → `oracle-red.log` si se corre CLI limpia pre-forja; no inventar verde.

## 8. Documentación de fase

Ya materializados: `clarify.md`, `objectives.md`. Esta `spec.md` + `plan.md` completan **Diseño de Blueprint**. Sin `*.json` paralelos de fase bajo `persist_ref`. El runtime gestiona `_agent_handoff.md` — no editarlo.

## 9. Fuera de alcance (reafirmado)

- Reimplementar consulta híbrida / upsert `superseded_by` (MEM2-01) dentro de QA.
- Reimplementar compactación / import legado (MEM2-06) dentro de QA.
- Añadir `lancedb`/`arrow`/`tokio` a `sddia-qa`.
- Mutar comportamiento de `memory-store-status`.
- Selector genómico / hardcodes MEM-02; schemas MEM-03; poda MEM-04.
- Exponer en Canal 1 otras ops `atoms.*` distintos de `query`.
- Semillas Kaizen en `docs/todos/` desde Tekton/Argos/Dedalo.
- Reabrir laudos Mayeuta L-*.

## 10. Remisiones

| Ítem | Destino |
|------|---------|
| Clarificaciones | `clarify.md` (L-*) |
| Objetivos | `objectives.md` (O-MEM2-02, O1–O6, AC-1…6) |
| Semilla | **PBI-MEM2-02** / refine `80936b48-fec9-4b2d-8969-2882cf8310a8` |
| Tracker | **AUT-306** → `.SddIA/state/tracker-outbound/AUT-306.jsonl` |
| Dep consulta | `docs/features/cognitive-memory-atom-contracts/` (**AUT-303**) |
| Dep maintain | `docs/features/evolution-lance-compaction-legacy-migration/` (**AUT-304**) |
| Patrón frontera | `docs/features/memory-store-status/` + `memory_store_status.rs` |
| Selector DI | `memory_provider_resolve.rs` / `docs/features/memory-provider-selector/` |
| Invoke | `capsules::invoke_tool_capsule_json` / `memory_evolution_ingest_core.rs` |
