---
feature_name: memory-provider-selector
created: "2026-12-19"
updated: "2026-12-19"
process: feature
base: main
scope: "Selector memory.provider / SDDIA_MEMORY_PROVIDER con precedencia MAN-36; retirar hardcode lancedb-memory-adapter en execute-process"
branch_name: feat/memory-provider-selector
persist_ref: docs/features/memory-provider-selector
pbi_ref: AUT-300
document_id: PBI-MEM-02
execution_id: "17eedbda-914f-4e89-9975-098d7a3d4ae9"
norm_ref: features-documentation-pattern
agent: dedalo
phase: diseno-blueprint
version_spec: "1.0.0"
status: blueprint-ready
mayeuta_verdict: ok
laudo: memory-provider-selector-man36-capability-di
tracker_channel: ".SddIA/state/tracker-outbound/AUT-300.jsonl"
depends_on:
  - AUT-298
---

# Especificación técnica — memory-provider-selector

Entrada: `objectives.md` + `clarify.md` (laudos L-*) + semilla **PBI-MEM-02** / canal **AUT-300**.
Dependencia cerrada: **AUT-298** / **PBI-MEM-01** (`CognitiveMemoryPort` en `main` como `pub mod`, sin reexport glob).

## 0. Evidencia anclaje (revalidada Dedalo)

| Artefacto | Estado vivo | Implicación forja |
|-----------|-------------|-------------------|
| `memory_evolution_ingest_core.rs` | `const LANCEDB_ADAPTER_TOOL = "lancedb-memory-adapter"` + `invoke_tool_capsule_json` | Retirar literal productivo (**AC-1** / **L-SURFACE**) |
| `handlers/user_preference.rs` | `const LANCEDB_ADAPTER_TOOL` + `invoke_lancedb_prefs` | Idem; mensajes de error sin literal fijo |
| `handlers/aiua_stimulus.rs` | `invoke_thought_graph(…, "lancedb-memory-adapter", …)` | Idem; tests `#[cfg(test)]` pueden nombrar el tool |
| `ports/mod.rs` | `pub mod cognitive_memory;` **sin** `pub use cognitive_memory::*` | Mantener (**L-MOD**) |
| `ports/cognitive_memory/*` | Contrato 1.0.0 + `MemoryDiFactory` + mock | Reutilizar; **no** cambiar ops DOMAIN_BLIND salvo wiring de resolución (**L-PORT**) |
| `capability-bindings.md` | `memory:evolution-store` / `memory:pref-vector` / `memory:thought-graph` → `tool:lancedb-memory-adapter` | SSOT del default (**AC-3** / **L-SSOT**) |
| `capability_di_resolver.rs` | `load_binding_rows` lee `capability_di.bindings` | Fallback global del selector |
| `core/env.rs` | Merge global→instancia; SO no se pisa salvo `VAULT_PRECEDENCE_KEYS` | **No** añadir `SDDIA_MEMORY_PROVIDER` a esa lista (**L-PREC**) |
| Espejo MAN-36 | `sddia-event-manager-host/src/config.rs` `resolve_var` SO≻instancia≻global | Patrón de resolución a clonar en execute-process |
| `sddia-io` | Fuera de superficie | Cero diff (**L-IO**) |
| AUT-298 | `validacion.md` global APTO | Prerequisito cumplido (**L-DEP**) |

## 1. Contexto y decisión

Tras MEM-01 el Shared Kernel expone el puerto ciego, pero los tres call-sites productivos de evolución / preferencias / Aiúa siguen invocando la cápsula LanceDB por literal. Este ciclo introduce el **selector de proveedor** con precedencia **MAN-36** y corta el hardcode, dejando el default documental solo en `capability-bindings.md`.

| Vector | Laudo |
|--------|-------|
| Misión | **L-MISSION** — resolver tool/proveedor sin literales hardcodeados |
| Claves | **L-KEYS** — `memory.provider` (bóveda) + `SDDIA_MEMORY_PROVIDER` (SO) |
| Precedencia | **L-PREC** — SO → instancia → global/binding |
| SSOT | **L-SSOT** — default `tool:lancedb-memory-adapter` solo en bindings |
| Superficie | **L-SURFACE** — cero literales en los 3 archivos fuera de tests |
| Puerto | **L-PORT** — reutilizar `cognitive_memory`; contrato ops intacto |
| Módulo | **L-MOD** — `pub mod` sin reexport glob |
| IO | **L-IO** — cero diff `sddia-io` |
| Cápsulas | **L-CAPSULE** / **AC-4** |
| Build | **L-BUILD** — `-p` sin workspace; reseal antes de `--lib` y suite DCC |
| Tracker / Git | **L-TRACKER** / **L-GIT** |

**Decisión Dedalo (API de resolución):** helper de resolución en **execute-process** (espejo `resolve_var` MAN-36) + fallback `load_binding_rows`; **no** sustituir aún las ops de cápsula por `CognitiveMemoryPort` (eso sería adaptador/schemas MEM-03+). El puerto MEM-01 se reutiliza como frontera DI ya publicada; este PBI cablea **qué proveedor invocar**, no reimplementa el store.

## 2. Arquitectura objetivo

```mermaid
flowchart TB
  SO["SDDIA_MEMORY_PROVIDER\n(env SO)"] --> RES["resolve_memory_tool_id\n(execute-process)"]
  INST[".SddIA/.dev/.env\nmemory.provider"] --> RES
  GLOB[".dev/.env\nmemory.provider"] --> RES
  BIND["capability-bindings.md\nmemory:* → tool:…"] --> RES
  RES -->|tool id normalizado| CALL["invoke_tool_capsule_json"]
  CALL --> CAP["cápsula tool resuelta\n(default LanceDB)"]
  PORT["CognitiveMemoryPort\nMEM-01 (sin cambio ops)"] -.->|frontera DI publicada| RES
```

Reglas de capas:

1. **Call-site** → pide tool id vía `resolve_memory_tool_id(repo, capability_id)`; cero literales del adapter.
2. **Selector** → precedencia MAN-36; default solo desde fila binding.
3. **SSOT** → `capability-bindings.md` permanece dueño del default canónico.
4. **Prohibido** → hardcode en runtime; default en código Rust; glob reexport; diff `sddia-io`; DA-2.

## 3. Contrato de configuración (**L-KEYS** / **L-PREC**)

### 3.1 Claves

| Clave | Ámbito | Semántica |
|-------|--------|-----------|
| `SDDIA_MEMORY_PROVIDER` | Entorno SO (y opcionalmente bóveda) | Override soberano del tool/proveedor |
| `memory.provider` | Bóveda instancia/global (`.env`) | Config de instancia/clone |

Valores aceptados (trim): `tool:<name>` **o** `<name>` (sin prefijo). Normalización para `invoke_tool_capsule_json`: **sin** prefijo `tool:`.

### 3.2 Precedencia (AC-2)

1. `std::env::var("SDDIA_MEMORY_PROVIDER")` no vacío → gana.
2. Else clave `memory.provider` (fallback `SDDIA_MEMORY_PROVIDER`) en `.SddIA/.dev/.env`.
3. Else misma clave en `.dev/.env`.
4. Else fila `capability_id` en `capability-bindings.md` (`provider`).
5. Si binding ausente → error tipado de resolución (fail-closed); **prohibido** default hardcodeado en Rust (**AC-3**).

**Invariante:** no añadir `SDDIA_MEMORY_PROVIDER` a `VAULT_PRECEDENCE_KEYS` de `core/env.rs` (esa lista hace que la bóveda pise el SO).

### 3.3 Mapa capability → call-site

| Call-site | `capability_id` | Contrato SSOT |
|-----------|-----------------|---------------|
| `memory_evolution_ingest_core.rs` | `memory:evolution-store` | `memory.evolution_store` |
| `handlers/user_preference.rs` | `memory:pref-vector` | `memory.pref_vector` |
| `handlers/aiua_stimulus.rs` (`invoke_thought_graph`) | `memory:thought-graph` | `memory.thought_graph` |

Un override `SDDIA_MEMORY_PROVIDER` / `memory.provider` aplica a **los tres** call-sites (mismo proveedor de memoria). El fallback por capability permite divergencia futura vía bindings sin hardcode.

### 3.4 Plantilla

Documentar en `.dev/.env.example` el bloque `SDDIA_MEMORY_PROVIDER` / `memory.provider` + nota de precedencia (sin secretos).

## 4. API de resolución (forja)

Módulo nuevo sugerido:

```
SddIA/engine/execute-process/src/engine/memory_provider_resolve.rs
```

API mínima:

```rust
pub const ENV_MEMORY_PROVIDER: &str = "SDDIA_MEMORY_PROVIDER";
pub const VAULT_MEMORY_PROVIDER: &str = "memory.provider";

pub const CAP_EVOLUTION_STORE: &str = "memory:evolution-store";
pub const CAP_PREF_VECTOR: &str = "memory:pref-vector";
pub const CAP_THOUGHT_GRAPH: &str = "memory:thought-graph";

/// Precedencia MAN-36 → tool id listo para invoke (sin prefijo `tool:`).
pub fn resolve_memory_tool_id(
    repo: &Path,
    capability_id: &str,
) -> Result<String, String>;

pub fn normalize_memory_provider(raw: &str) -> Result<String, String>;
```

Implementación:

- Lectura de bóveda: parse dotenv local (espejo MAN-36 / `parse_dotenv_file`); **no** mutar `std::env`.
- Fallback: `capability_di_resolver::load_binding_rows(repo)` → `rows[capability_id].provider`.
- Mensajes de error genéricos (`memory provider unresolved`, `memory adapter failed`) — **sin** embeber el literal `lancedb-memory-adapter` en strings productivos.

**Puerto MEM-01:** mantener import/uso de `sddia_core::ports::cognitive_memory` solo si hace falta wiring de tipos/factory en tests de DI; **prohibido** `pub use cognitive_memory::*` en `ports/mod.rs`. No ampliar ops del trait.

## 5. Cambios por call-site (**L-SURFACE** / AC-1)

| Archivo | Antes | Después |
|---------|-------|---------|
| `memory_evolution_ingest_core.rs` | `const LANCEDB_ADAPTER_TOOL` | `resolve_memory_tool_id(repo, CAP_EVOLUTION_STORE)?` en `CapsuleEvolutionIngestPort` |
| `user_preference.rs` | `const LANCEDB_ADAPTER_TOOL` en `invoke_lancedb_prefs` | Resolver con `CAP_PREF_VECTOR`; renombrar helper a genérico si aplica (`invoke_memory_prefs`) |
| `aiua_stimulus.rs` | literal en `invoke_thought_graph` | Resolver con `CAP_THOUGHT_GRAPH` |

Tests de binding/lab en `aiua_stimulus.rs` (`workspace_debug_bin("lancedb-memory-adapter")`, stubs) **permitidos** bajo AC-1.

Oráculo mecánico: grep/assert de ausencia del literal `lancedb-memory-adapter` en los tres archivos **fuera** de bloques `#[cfg(test)]`.

## 6. Criterios de aceptación (trazabilidad)

| ID | Criterio | Verificación Tekton |
|----|----------|---------------------|
| **AC-1** | Cero literales `lancedb-memory-adapter` en los 3 archivos fuera de tests de binding | Grep acotado + `cargo test -p execute-process --lib` |
| **AC-2** | `SDDIA_MEMORY_PROVIDER` pisa instancia y binding global | Tests unitarios de precedencia SO≻instancia≻global/binding |
| **AC-3** | Default `tool:lancedb-memory-adapter` solo en `capability-bindings.md` | Sin const default en Rust; fila SSOT intacta |
| **AC-4** | `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; 0 DA-2 | Seal + `verify-compiled-capsules` + suite DCC; sin entity-manager |

## 7. Touchpoints (mapa de forja)

| Path | Rol |
|------|-----|
| `…/engine/memory_provider_resolve.rs` | **Nuevo** — selector MAN-36 + fallback bindings |
| `…/engine/mod.rs` | Declarar módulo |
| `…/engine/memory_evolution_ingest_core.rs` | Retirar hardcode; usar resolver |
| `…/engine/handlers/user_preference.rs` | Idem |
| `…/engine/handlers/aiua_stimulus.rs` | Idem (tests pueden conservar literal) |
| `.dev/.env.example` | Documentar claves + precedencia |
| `docs/features/memory-provider-selector/{spec,plan,implementation,execution}.md` | Blueprint + forja |

**Fuera de touchpoints:** `SddIA/sddia-io/**`, reexport glob de `cognitive_memory`, mutación de filas default en bindings (salvo docs), genoma/DA-2, `docs/todos/`, schemas MEM-03…05.

## 8. Protocolo build / cápsulas (**L-BUILD** / AC-4)

Si `execute-process` cambia (esperado):

1. `cargo build --release -p execute-process` (**sin** bandera `--workspace`).
2. Si `sddia-qa` o `sw-cycle-persist-capsule` quedan stale: `execute-process --seal-capsules --inputs '<JSON>'` (**antes** de `cargo test … --lib` y **antes** de `run-dcc-pre-pr-validation-suite.sh`).
3. `SDDIA_ALLOW_STALE_RUNTIME=0 sddia-qa verify-compiled-capsules --json` → invariante AC-4.
4. Suite DCC; evidencia en log del feature.

## 9. Fuera de alcance

- Schemas `memory.*` de publicación (**PBI-MEM-03**).
- Poda de símbolos muertos (**PBI-MEM-04**).
- Primitiva `memory-store-status` (**PBI-MEM-05**).
- Convertir `sddia-core-memory` en adaptador LanceDB.
- Sustituir invocación de cápsula por ops `CognitiveMemoryPort` productivas.
- Diff en `sddia-io`.
- Reexport glob de `cognitive_memory`.
- Mutación Genoma / DA-2.
- Semillas Kaizen en `docs/todos/` desde Tekton/Argos.

## 10. Remisiones

| Ítem | Destino |
|------|---------|
| Clarificaciones | `clarify.md` (L-*) |
| Objetivos | `objectives.md` (O-MEM-02, O1–O4) |
| Semilla | **PBI-MEM-02** / tracker **AUT-300** |
| Dependencia | `docs/features/cognitive-memory-port/` (**AUT-298**) |
| Precedencia | MAN-36 / `sddia-event-manager-host/src/config.rs` |
| SSOT | `SddIA/core/capability-bindings.md` |
| Sucesores | MEM-03…05 |
