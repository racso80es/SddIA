---
feature_name: memory-store-status
created: "2026-12-19"
updated: "2026-12-19"
process: feature
purpose: Blueprint mecanizable — sddia-qa memory-store-status --json RO M5 sin lancedb en QA (PBI-MEM-05 / AUT-302)
base: main
scope: módulo memory_store_status en sddia-qa (lib+bin) + qa_command_slugs + qa_io_contracts_ssot + sondeo FS RO + resolución DI tool id (sin linkear adaptador)
branch_name: feat/memory-store-status
persist_ref: docs/features/memory-store-status
pbi_ref: AUT-302
document_id: PBI-MEM-05
execution_id: "4dc13535-b4ee-429c-aebf-a6d2d05aa26d"
refinement_execution_id: "6673efbe-916a-4b5f-8dde-c87f78ddd12a"
norm_ref: features-documentation-pattern
agent: dedalo
phase: diseno-blueprint
version_spec: "1.0.0"
status: blueprint-ready
mayeuta_verdict: ok
laudo: memory-store-status-qa-ro-m5-no-lancedb
tracker_channel: ".SddIA/state/tracker-outbound/AUT-302.jsonl"
depends_on:
  - AUT-298
---

# Especificación técnica — memory-store-status

Entrada: `objectives.md` + `clarify.md` (laudos L-*) + semilla **PBI-MEM-05** / canal **AUT-302** (refine `6673efbe-…`, verdict `refined`). Dependencia cerrada: **AUT-298** / **PBI-MEM-01**.

Esta spec fija contrato JSON M5, touchpoints, oráculos y límites; **no** reabre los laudos Mayeuta.

## 0. Evidencia anclaje (revalidada Dedalo)

| Artefacto | Estado vivo (2026-12-19) | Implicación forja |
|-----------|--------------------------|-------------------|
| `qa_command_slugs` / `qa_io_contracts_ssot` / `QA_CLI_FLAG_TABLE` | Slug `memory-store-status` **presente**; IO `sddia.qa.memory-store-status.output/1.0.0`; flags `F_JSON` | Completar/verificar; no duplicar registro |
| `memory_store_status.rs` + `lib.rs` + `main.rs` | WIP en worktree (módulo + wiring) | Tekton cierra AC + sellado; no reescribir desde cero si el contrato cuadra |
| `sddia-qa/Cargo.toml` | Sin `lancedb` / `arrow` / `tokio` | Mantener (**AC-2** / **L-DEPS**) |
| `tool:lancedb-memory-adapter` | Ops de negocio (evolution/preferences/thought); **sin** op `status`/`health` | Salud = metadatos FS + DI tool id (**L-HEALTH** Dedalo) |
| `CognitiveMemoryPort` | Sin método status; DOMAIN_BLIND | **No** ensanchar trait (**L-HEALTH** / AUT-298) |
| `capability-bindings.md` | `memory:evolution-store` / `pref-vector` / `thought-graph` → `tool:lancedb-memory-adapter` | No cambiar default documental (**L-SSOT**) |
| Clarify D1 | Decía slug ausente (baseline `5083cb60`) | **Obsoleto** frente al árbol vivo; ancla Dedalo = evidencia §0 |

## 1. Contexto y decisión

Exponer la primitiva Canal 1 **`sddia-qa memory-store-status --json`** de **solo lectura** que reporte el estado del memory store (campos M5) **sin** importar el store en el binario QA.

| Vector | Laudo |
|--------|-------|
| Misión | **L-MISSION** — primitiva RO Canal 1 |
| CLI | **L-CMD** — slug + `match` paridad `*-status` |
| Contrato M5 | **L-M5** — proveedor, tablas `.lance`, versiones sin compactar, bytes, modelo/dim, ANN |
| Empty-safe | **L-EMPTY** — ausente/vacío → `success: true` |
| Solo lectura | **L-RO** — 0 mutaciones / 0 compactación |
| Deps QA | **L-DEPS** — sin `lancedb`/`arrow`/`tokio` |
| Salud | **L-HEALTH** — sin linkear adaptador; sin M5 en trait kernel |
| SSOT store | **L-SSOT** — bindings `memory:*` intactos |
| IO F5 | **L-IO** / **L-F5** — `io_contracts` no vacío |
| DA-2 | **L-DA2** — 0 abs host |
| Cápsulas | **L-CAPSULE** — invariante post-forja |
| Alcance | **L-SCOPE** — fuera MEM-02/03/04 |
| Tracker | **L-TRACKER** — AUT-302; sin `docs/todos/` |
| Git | **L-GIT** — solo `skill:git-manager` |

### 1.1 Decisión Dedalo — adquisición de salud (**L-HEALTH**)

| Opción | Veredicto |
|--------|-----------|
| Extender `CognitiveMemoryPort` con status Lance | **Rechazada** — viola DOMAIN_BLIND / forma Lance |
| Invoke satélite `status`/`health` | **No disponible** — la cápsula no expone esa op |
| Sondeo FS de dirs `.lance` + resolución DI del tool id (MAN-36 / `resolve_memory_tool_id`) | **Adoptada** — metadatos sin linkear `lancedb` en QA; `probe: "filesystem_metadata"` |

Modelo/dimensión M5: constantes documentadas `sddia-local-hashing-v1` / `384` (paridad hashing local del ecosistema) hasta que MEM-02/03 publiquen schema de capacidad; **no** leer Arrow/Lance desde QA.

## 2. Arquitectura objetivo

```mermaid
flowchart LR
  CLI["sddia-qa memory-store-status --json"] --> MOD["memory_store_status::run"]
  MOD --> DI["resolve_memory_tool_id\nCAP_EVOLUTION_STORE"]
  MOD --> PATHS["cumulo.paths.json\nlancedbStore | vectorStore/lancedb"]
  MOD --> FS["FS RO: tablas, _versions, bytes, _indices"]
  MOD --> DA2["sanitize_value + json_has_absolute_host_paths"]
  DI --> BIND["capability-bindings.md\ntool:lancedb-memory-adapter"]
  FS -.->|sin link| ADAPT["lancedb-memory-adapter\n(fuera del binario QA)"]
  PORT["CognitiveMemoryPort\nAUT-298"] -.->|no M5| MOD
```

Reglas de capas:

1. **CLI QA** → solo módulo RO + helpers DA-2 peers (`sanitize_value`, `json_has_absolute_host_paths`).
2. **Proveedor activo** → resolución DI documental (tool id), no spawn del adaptador.
3. **Tablas / bytes / versiones / ANN** → metadatos de filesystem bajo store_rel.
4. **Prohibido**: deps store en Cargo QA; mutar store; ensanchar puerto kernel; absorber MEM-02/03/04.

## 3. Superficie CLI (**L-CMD** / **L-RO**)

### 3.1 Invocación canónica

```text
SDDIA_ALLOW_STALE_RUNTIME=0 <sddia_qa_release> memory-store-status --json
```

- Subcomando: `memory-store-status`.
- Flag obligatorio: `--json` (sin `--json` → stderr breve + exit `1`).
- `cwd` efectivo = raíz de repo vía `find_repo_root()`.
- **0** mutaciones del store, índice Git, o `.SddIA/state/`.

### 3.2 Registro

| Touch | Cambio |
|-------|--------|
| `lib.rs` | `pub mod memory_store_status;` |
| `main.rs` `usage()` | `memory-store-status --json` |
| `main.rs` `match cmd` | `"memory-store-status" => sddia_qa::memory_store_status::run(&repo, rest)` |
| `capabilities_manifest.rs` | slug en `qa_command_slugs`; brazo `qa_io_contracts_ssot`; fila `QA_CLI_FLAG_TABLE` con `F_JSON` |

## 4. Contrato JSON M5 (**L-M5** / **L-EMPTY** / **L-DA2** / **L-IO**)

### 4.1 Identidad de contrato

| Campo | Valor |
|-------|-------|
| `output_schema.$id` / SSOT | `sddia.qa.memory-store-status.output/1.0.0` |
| `schema_version` | `1.0.0` |
| Paridad peers | Constantes Rust + `qa_io_contracts_ssot` (como `execution-status` / `sanitized-config`); **sin** exigir `.schema.json` físico en este PBI |

### 4.2 Shape fijo (stdout, una línea JSON objeto)

Store ausente / vacío (empty-safe):

```json
{
  "schema_version": "1.0.0",
  "success": true,
  "output_schema": { "$id": "sddia.qa.memory-store-status.output/1.0.0" },
  "active_provider": "lancedb-memory-adapter",
  "store": {
    "present": false,
    "store_rel": ".SddIA/vector_store/lancedb",
    "probe": "filesystem_metadata"
  },
  "tables": [],
  "aggregate": {
    "table_count": 0,
    "total_logical_bytes": 0,
    "total_uncompacted_versions": 0
  }
}
```

Con tablas presentes, cada ítem de `tables[]`:

| Campo | Tipo | Regla M5 |
|-------|------|----------|
| `name` | string | Nombre lógico `*.lance` |
| `table_rel` | string | Relativo al repo (nunca abs host) |
| `uncompacted_versions` | u32 | Conteo de ficheros bajo `_versions/` (0 si ausente) |
| `logical_bytes` | u64 | Suma RO de tamaños de ficheros bajo la tabla |
| `embedding_model` | string | Constante `sddia-local-hashing-v1` (v1) |
| `embedding_dim` | u32 | Constante `384` (v1) |
| `ann_indices` | array\<string\> | Derivado de `_indices/` (p.ej. `lance_indices_dir`, `index:<name>`); `[]` si no hay |

Campos de cabecera / higiene:

| Campo | Tipo | Regla |
|-------|------|-------|
| `success` | bool | `true` si el sondeo RO completó sin panic; store ausente **no** fuerza `false` (**L-EMPTY**) |
| `active_provider` | string \| null | Tool id resuelto (p.ej. `lancedb-memory-adapter`); `null` + `provider_resolution_error` si DI falla — igual `success: true` |
| `store.present` | bool | `store_dir.is_dir()` |
| `store.store_rel` | string | Relativo al repo |
| `store.probe` | string | Literal `filesystem_metadata` |
| `aggregate.*` | números | Sumas/conteos coherentes con `tables` |

### 4.3 Resolución de `store_dir`

1. `paths.lancedbStore` en `cumulo.paths.json` si no vacío → `repo.join(rel)`.
2. Else `paths.vectorStore` (default `.SddIA/vector_store`) + subdir `lancedb`.
3. Fallo de config → `success: true`, `store.present: false`, `tables: []`, opcional `store.config_error` (mensaje sin abs host).

### 4.4 Invariantes DA-2

- Emitir vía `sanitize_value(repo, body)` + gate `json_has_absolute_host_paths`; violación → stderr + exit `1`.
- **0** rutas absolutas de host en **ningún** valor JSON.
- Paths solo relativos al repo o basename.

## 5. Módulo y API (**L-MOD**)

### 5.1 Touch list

| Path | Rol |
|------|-----|
| `SddIA/tools/sddia-qa/src/memory_store_status.rs` | `run`, `collect_report`, resolve store dir, scan tablas, tests TempDir |
| `SddIA/tools/sddia-qa/src/lib.rs` | `pub mod memory_store_status;` |
| `SddIA/tools/sddia-qa/src/main.rs` | usage + match |
| `SddIA/tools/sddia-qa/src/capabilities_manifest.rs` | slug + IO SSOT + flags |
| `SddIA/tools/sddia-qa/Cargo.toml` | **Sin** deps store (**AC-2**) |
| `docs/features/memory-store-status/{spec,plan,implementation,execution}.md` | Blueprint + forja |

**Fuera de touchpoints:** `CognitiveMemoryPort` / trait kernel; `lancedb-memory-adapter` (ops nuevas); `capability-bindings.md` default; `sddia-io` schemas Genoma; `docs/todos/`; compactación/mutación store.

### 5.2 API pública mínima

```rust
pub fn run(repo: &Path, args: &[String]) -> i32;
pub fn collect_report(repo: &Path) -> serde_json::Value;
pub fn resolve_lancedb_store_dir(repo: &Path) -> Result<PathBuf, String>;
```

## 6. Criterios de aceptación (trazabilidad)

| ID | Criterio | Verificación Tekton / Argos |
|----|----------|-----------------------------|
| **AC-1** | Comando + JSON M5; empty/ausente → `success: true` + campos M5 | CLI release `--json`; vacunas `--lib` TempDir |
| **AC-2** | Cargo QA sin `lancedb`/`arrow`/`tokio` | Grep/`cargo tree -p sddia-qa` |
| **AC-3** | F5 slug + `io_contracts` no vacío | `capabilities-manifest --json` / assert SSOT |
| **AC-4** | 0 abs host; cápsulas `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; 0 DA-2 | Gate DA-2 en emit; `verify-compiled-capsules --json`; sin entity-manager |

## 7. Oráculos mecánicos

Vacunas `--lib` (`cargo test -p sddia-qa --lib` vía Cerbero / `run-cargo-test`) sobre `tempfile::TempDir`:

| ID | Caso | Expectativa |
|----|------|-------------|
| AC-1a | Store ausente | `success: true`, `store.present: false`, `tables: []`, `active_provider` resuelto |
| AC-1b | Tabla `.lance` + `_versions` | `tables[0].name`, `uncompacted_versions`, `embedding_dim`, `logical_bytes` |
| AC-2a | Estática Cargo | 0 deps store |
| AC-3a | SSOT | `qa_io_contracts_ssot("memory-store-status")` no vacío |
| AC-4a | JSON serializado | `!json_has_absolute_host_paths` |

**Ola 0 (rojo documentado)** → `oracle-red.log` si el baseline de rama limpia aún carece del subcomando; si el WIP ya lo aporta, registrar baseline verde parcial y **no** inventar rojo falso.

Nombres de test ancla (existentes / a preservar):

- `absent_store_is_success_with_empty_tables`
- `scans_lance_table_metadata`

## 8. Documentación de fase

Ya materializados: `clarify.md`, `objectives.md`. Esta `spec.md` + `plan.md` completan **Diseño de Blueprint**. Sin `*.json` paralelos de fase bajo `persist_ref`. El runtime gestiona `_agent_handoff.md` — no editarlo.

## 9. Fuera de alcance (reafirmado)

- Compactar o mutar el memory store.
- Selector de proveedor (**PBI-MEM-02** / AUT-300).
- Publicar schemas `memory.*` (**PBI-MEM-03** / AUT-299).
- Poda ontológica (**PBI-MEM-04** / AUT-301).
- Añadir `lancedb`/`arrow`/`tokio` a `sddia-qa`.
- Ensanchar `CognitiveMemoryPort` con forma Lance / método status.
- Semillas Kaizen en `docs/todos/` desde Tekton/Argos/Dedalo.
- Reabrir laudos Mayeuta L-*.

## 10. Remisiones

| Ítem | Destino |
|------|---------|
| Clarificaciones | `clarify.md` (L-*) |
| Objetivos | `objectives.md` (O-MEM-05, O1–O4) |
| Semilla | **PBI-MEM-05** / refine `6673efbe-916a-4b5f-8dde-c87f78ddd12a` |
| Tracker | **AUT-302** → `.SddIA/state/tracker-outbound/AUT-302.jsonl` |
| Dependencia | **AUT-298** / `docs/features/cognitive-memory-port/` |
| Peers CLI | `execution_status.rs`, `runtime_concurrency_status.rs`, `repo_baseline_status.rs` |
| SSOT store | `SddIA/core/capability-bindings.md` |
