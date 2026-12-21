---
feature_name: aut-310-desacoplo-lancedb-core
created: "2026-12-21"
updated: "2026-12-21"
process: feature
base: main
scope: "Desacoplar lancedb-memory-adapter + lancedb_atoms_repo de sddia-core vía wire en sddia-core-memory; default-features=false host-local; profile.release si procede; métrica compile >50% vs 8ef775ac"
branch_name: feat/aut-310-desacoplo-lancedb-core
persist_ref: docs/features/aut-310-desacoplo-lancedb-core
pbi_ref: AUT-310
document_id: KAIZEN-AUT-310-LANCEDB-DECOUPLE
execution_id: "d375642d-5635-4ff1-9dbe-842a7b35813a"
refinement_execution_id: "f97e8d21-f40c-4b05-95a5-99e2eeb067f9"
norm_ref: features-documentation-pattern
agent: dedalo
phase: diseno-blueprint
version_spec: "1.0.0"
status: blueprint-ready
mayeuta_verdict: ok
laudo: aut-310-lancedb-decouple-core-trim-features
depends_on: []
baseline_sha: 8ef775ac
tracker_channel: ".SddIA/state/tracker-outbound/AUT-310.jsonl"
---

# Especificación técnica — aut-310-desacoplo-lancedb-core

Entrada: `objectives.md` + `clarify.md` (laudos L-*) + semilla Kaizen **AUT-310** (refine `f97e8d21-…`, verdict `refined`). Custodia consumible: **AUT-303** / contrato `sddia.cognitive.memory` **1.1.0** APTO (no reabrir semántica).

## 0. Evidencia anclaje (revalidada Dedalo)

| Artefacto | Estado vivo | Implicación forja |
|-----------|-------------|-------------------|
| `tools/lancedb-memory-adapter/Cargo.toml` | Dep directa `sddia-core` + atoms/evolution/thought/preferences + `sddia-core-memory` + `sddia-io` | Quitar **solo** arista `sddia-core` (**L-EDGE**) |
| `lancedb_atoms_repo/Cargo.toml` | Dep `sddia-core` + `sddia-core-memory` + `lancedb = "=0.37.1"` (sin `default-features = false`) | Quitar `sddia-core`; tipar wire desde `sddia-core-memory`; recortar features (**L-EDGE** / **L-FEATURES**) |
| `lancedb_{evolution,thought,preferences}_repo/Cargo.toml` | **Sin** `sddia-core`; ya solo `sddia-core-memory` / `user-preference-core`; `lancedb = "=0.37.1"` sin `default-features = false` | Espejo del corte features; **0** reintroducir core |
| `lancedb_atoms_repo/src/lib.rs` | Imports `sddia_core::ports::cognitive_memory::{contract,error,port,version_gate}` + `impl CognitiveMemoryPort`; tests usan `contract_suite` | Reapuntar a módulo wire en `sddia-core-memory` (**L-WIRE**) |
| `lancedb-memory-adapter/src/main.rs` | Ops `atoms.*` importan DTOs/`CognitiveMemoryPort` desde `sddia_core`; resto ya vía `sddia-core-memory` / `sddia-io` | Imports wire → `sddia-core-memory`; **0** `sddia-core` |
| `sddia-core/src/ports/cognitive_memory/*` | Contrato **1.1.0** + trait + error + version_gate + mock + factory + suite | **Relocalizar** superficie wire (DTOs/trait/error/gate/suite); mock/factory quedan en core reexportando (**L-SEMANTICS** / **L-WIRE**) |
| `sddia-core/Cargo.toml` | Deps: `sddia-io`, `semver`, `serde`, `serde_json`, `thiserror`; **0** `sddia-core-memory` hoy | Añadir dep path a `sddia-core-memory` para reexport/mock |
| `core/memory` (`sddia-core-memory`) | Evolution/thought ports + embedder; **0** superficie cognitiva 1.1.0 | **Hogar canónico del wire** cognitivo (**L-WIRE**) |
| `sddia-io` | Ya usado por satélite (`read_stdin_json`) | **No** alojar DTOs cognitivos; **0** diffs salvo necesidad demostrada (ninguna) |
| `SddIA/Cargo.toml` | Solo `[profile.dev]` / `[profile.dev.package."*"]`; **sin** `[profile.release]` | Evaluar knobs release medidos (**L-PROFILE**) |
| `lancedb` **0.37.1** | Feature `default = []` en el crate; object stores (`aws`/`gcs`/`azure`/`oss`/`remote`/…) son **opt-in** | Declarar `default-features = false` + **features = []** (o lista vacía explícita) en los cuatro repos = hardening host-local; **prohibido** habilitar cloud/remote (**L-FEATURES**) |
| Baseline DoR | `8ef775ac` | Ancla métrica AC-4 + rama feat recreada desde main |
| Custodia AUT-303 | `validacion.md` global **APTO** | Ancla no-regresión AC-5 |

## 1. Contexto y decisión

Cortar el residual termodinámico: satélite + atoms aún arrastran el Shared Kernel; tocar `sddia-core` invalida fan-out seal/recycle y dispara rebuilds release ~20+ min. Evolution/thought/preferences ya están desacoplados. Este corte es **compilación/grafo**, no semántica de memoria.

| Vector | Laudo |
|--------|-------|
| Arista crate | **L-EDGE** — 0 dep `sddia-core` en satélite y `lancedb_atoms_repo` |
| Wire | **L-WIRE** — hogar = `sddia-core-memory::cognitive`; `sddia-io` solo envelope stdin |
| Semántica | **L-SEMANTICS** — contrato 1.1.0 intacto (move-only / reexport) |
| Features | **L-FEATURES** — `default-features = false`; sin object stores cloud |
| Perfil | **L-PROFILE** — `[profile.release]` solo si medición no degrada seguridad/contratos |
| Inverso | **L-INVERSE** — tocar core no marca satélite en seal/recycle |
| Métrica | **L-METRIC** — `>50%` vs baseline `8ef775ac` con evidencia |
| Cápsulas | **L-CAPSULE** — igualdad binarios/crates; sin número mágico |
| Alcance | **L-SCOPE** — fuera MEM2-01…05 semántica, MiniLM, Lance remoto, M4 |
| Tracker | **L-TRACKER** — AUT-310; sin `docs/todos/` |
| Git | **L-GIT** — solo `skill:git-manager` |
| Paths | **L-DA2** — 0 rutas absolutas host en evidencia |

## 2. Arquitectura objetivo

```mermaid
flowchart TB
  HOST["host / stdin JSON"] --> SAT["lancedb-memory-adapter"]
  SAT --> IO["sddia-io\nread_stdin_json"]
  SAT --> WIRE["sddia-core-memory::cognitive\nDTOs + CognitiveMemoryPort"]
  SAT --> ATOMS["lancedb_atoms_repo\nLanceDbAtomsAdapter"]
  ATOMS --> WIRE
  ATOMS --> LDB["lancedb =0.37.1\ndefault-features=false"]
  EVO["lancedb_evolution/thought/preferences"] --> LDB
  EVO --> MEM["sddia-core-memory\n(evolution/thought)"]
  CORE["sddia-core"] -->|reexport + mock/factory| WIRE
  CORE -.->|PROHIBIDO| SAT
  CORE -.->|PROHIBIDO| ATOMS
```

Reglas de capas:

1. **Wire (`sddia-core-memory::cognitive`):** dueño de `contract`, `error`, `port`, `version_gate`, `contract_suite`. Deps nuevas mínimas: `semver`, `thiserror` (además de `serde`/`serde_json` ya presentes). **0** `lancedb`/`arrow`/`tokio`.
2. **Kernel (`sddia-core`):** conserva `memory_mock` + `memory_factory`; `ports/cognitive_memory` reexporta tipos desde `sddia_core_memory::cognitive` (paths públicos `sddia_core::ports::cognitive_memory::*` **estables** para execute-process / sw-memory-projector / tests core). Añade dep path a `sddia-core-memory`.
3. **Infra atoms + satélite:** consumen **solo** `sddia-core-memory` (+ repos LanceDB / `sddia-io` en satélite). **PROHIBIDO** `sddia-core` en sus `Cargo.toml`.
4. **`sddia-io`:** sin DTOs cognitivos; sin diff en este corte.
5. **Semántica:** move/reexport bit-a-bit de firmas 1.1.0; **0** cambios de comportamiento handshake/upsert/query/delete.
6. **Prohibido:** reabrir MEM2-01; habilitar features cloud/remote de lancedb; MiniLM/ONNX; mutar `evolution.lance`; materializar `docs/todos/`.

## 3. Layout wire (**L-WIRE** / **L-EDGE**)

### 3.1 Módulo canónico

| Pieza | Path objetivo |
|-------|---------------|
| Package | `sddia-core-memory` |
| Módulo | `SddIA/core/memory/src/cognitive/` |
| Archivos | `mod.rs`, `contract.rs`, `error.rs`, `port.rs`, `version_gate.rs`, `contract_suite.rs` |
| Export | `pub mod cognitive;` en `core/memory/src/lib.rs` |

Contenido: traslado **literal** (o equivalente compilable idéntico) desde `SddIA/sddia-core/src/ports/cognitive_memory/{contract,error,port,version_gate,contract_suite}.rs`. `CONTRACT_ID` / `CONTRACT_VERSION = "1.1.0"` / range `^1.0.0` **sin cambio**.

### 3.2 Reexport kernel

`SddIA/sddia-core/src/ports/cognitive_memory/mod.rs`:

- `pub use sddia_core_memory::cognitive::{contract, error, port, version_gate, contract_suite};` (o módulos thin que `pub use` ítems nominales — **0** `pub use *` glob nuevos).
- Conservar `pub mod memory_mock;` / `pub mod memory_factory;` locales, actualizando sus `use` internos al wire relocalizado (vía reexport local o `sddia_core_memory::cognitive`).
- `pub use contract_suite::run_cognitive_memory_contract_suite;` permanece como API estable del core.

### 3.3 Consumidores del corte

| Crate | Imports post-corte |
|-------|--------------------|
| `sddia-infrastructure-lancedb-atoms` | `sddia_core_memory::cognitive::{contract, error, port, version_gate}` (+ `contract_suite` en tests) |
| `lancedb-memory-adapter` | mismos DTOs/trait desde `sddia_core_memory::cognitive`; **eliminar** `use sddia_core::…` |
| `execute-process` / `sw-memory-projector` / tests `sddia-core` | **Sin obligación de migrar** en este PBI (siguen vía reexport core) |

### 3.4 Oráculo AC-1

```text
cargo tree --manifest-path SddIA/Cargo.toml -p lancedb-memory-adapter -i sddia-core
cargo tree --manifest-path SddIA/Cargo.toml -p sddia-infrastructure-lancedb-atoms -i sddia-core
```

Éxito = **sin** arista (paquete no aparece como dependencia, directa ni transitiva vía atoms).

Equivalente documental: `Cargo.toml` de ambos **no** listan `sddia-core`.

## 4. Features LanceDB host-local (**L-FEATURES** / **AC-3**)

### 4.1 Declaración canónica (cuatro repos)

En `lancedb_atoms_repo`, `lancedb_evolution_repo`, `lancedb_thought_repo`, `lancedb_preferences_repo`:

```toml
lancedb = { version = "=0.37.1", default-features = false }
```

- **No** activar: `aws`, `gcs`, `azure`, `oss`, `cos`, `goosefs`, `huggingface`, `dynamodb`, `remote`, `openai`, `bedrock`, `sentence-transformers`, `polars`, etc.
- En 0.37.1 `default = []` ya; la declaración es **hardening explícito** + garantía de que un bump futuro no reintroduzca cloud en default.
- Si un test/compilación host-local exige una feature no-cloud no prevista, documentar evidencia y añadir **solo** esa feature mínima (sin object stores). Default Dedalo: **ninguna** feature extra.

### 4.2 Verificación

- Diff de los cuatro `Cargo.toml`.
- `cargo tree -p <repo> -f "{p} {f}"` (o inspección metadata) confirma ausencia de features cloud habilitadas desde esos crates.
- Suites `--lib` atoms + satélite siguen verdes (AC-5).

## 5. Perfil release (**L-PROFILE**)

### 5.1 Política

Evaluar knobs en `SddIA/Cargo.toml` **después** del corte de arista + features, con medición A/B vs baseline.

| Knob permitido (si acelera compile sin romper contratos) | Knob prohibido |
|----------------------------------------------------------|----------------|
| `lto = false` (o ausente; no forzar fat/thin LTO) | `panic = "abort"` si el ecosistema asume unwind |
| `codegen-units` ≥ 8 (p.ej. 16) para velocidad de build | Desactivar `overflow-checks` de forma que altere semántica de contratos |
| `debug = 0` / `strip = "none"` o strip symbols no necesarios | Knobs que invaliden sellado/cápsulas o reproducibilidad exigida por QA |
| Perfil nombrado `release` workspace-level documentado | Optimizar “a ciegas” sin evidencia de tiempo |

Si tras corte+features la métrica AC-4 **ya** cumple `>50%`, **no** es obligatorio tocar perfil (Mayeuta: *si procede*). Si no cumple, aplicar el menor conjunto de knobs anteriores y re-medir.

### 5.2 Seguridad / contratos

- No cambiar comportamiento runtime del puerto cognitivo.
- No relajar gates de cápsulas ni `verify-compiled-capsules`.
- Evidencia de knobs elegidos + timings en `execution.md` / custodia.

## 6. Inverso seal / recycle (**L-INVERSE** / **AC-2**)

### 6.1 Definición de hecho

Tras el corte, una modificación que invalide el crate `sddia-core` **no** debe listar `lancedb-memory-adapter` como dependiente inverso en las salidas de `capsule_seal` / `runtime_recycle` (probe del motor / execute-process ya usado en el ecosistema).

### 6.2 Oráculo

1. Con grafo post-corte: `cargo tree -p lancedb-memory-adapter -i sddia-core` vacío.
2. Probe seal/recycle (comando canónico del host / `execute-process` según genoma vigente) sobre un toque sintético a `sddia-core` (o simulación de invalidación de ese crate): el satélite **no** aparece en el conjunto de reciclado inverso.
3. Registrar evidencia bajo `persist_ref` (log relativo; **0** paths absolutos host).

## 7. Protocolo AC-4 post-laudo (**L-METRIC** / laudo **1-A** + **2-B**)

### 7.1 Objetivo (sustituye umbral >50% cold build)

Tras el desacople, **no** debe existir obligación de rebuild `--release -p lancedb-memory-adapter` cuando solo cambia `sddia-core`. El win operativo principal es fan-out cortado (coherente con **AC-2**).

### 7.2 Evidencia obligatoria

1. `cargo tree -p lancedb-memory-adapter` y `-p sddia-infrastructure-lancedb-atoms`: sin nodo `sddia-core` (solo `sddia-core-memory::cognitive` si aplica).
2. Probe inverso `capsule_seal` / `runtime_recycle` (`compute_recycle_targets` / `expand_seal_targets_with_inverse_path_deps`) sobre paths bajo `SddIA/sddia-core/`: `lancedb-memory-adapter` **ausente** del conjunto.
3. Hardening T3: cuatro `lancedb_*_repo` con `default-features = false`; inspección `SddIA/Cargo.lock` sin crates `aws-*` / `gcp` / `azure`.
4. **No** ejecutar cold baseline en `8ef775ac`; **no** añadir ni modificar `[profile.release]` en `SddIA/Cargo.toml` (release por defecto del workspace y knobs empíricos documentados en custodia si aplica).

### 7.3 Build selectivo (trazabilidad, no gate >50%)

Registrar wall-clock de `cargo build --release -p <stale…>` post-corte en `implementation.md` como dato, sin falsear APTO si no hay comparación baseline.

## 8. Semántica cognitiva (**L-SEMANTICS** / **AC-5**)

| Invariante | Verificación |
|------------|--------------|
| Contrato 1.1.0 bit-compatible | Mismos campos/helpers; suite `run_cognitive_memory_contract_suite` sobre `LanceDbAtomsAdapter` |
| Ops satélite `atoms.*` | handshake / upsert / get / query / delete sin cambio de envelope JSON |
| Embeddings | `LocalHashingEmbedder` intacto; **0** MiniLM/ONNX |
| Tabla | `memory_atoms` sin tocar `evolution` |

Suites mínimas:

- `cargo test --manifest-path SddIA/Cargo.toml -p sddia-infrastructure-lancedb-atoms --lib`
- `cargo test --manifest-path SddIA/Cargo.toml -p lancedb-memory-adapter --lib`
- `cargo test --manifest-path SddIA/Cargo.toml -p sddia-core --lib` (mock/factory + suite vía reexport)
- `cargo test --manifest-path SddIA/Cargo.toml -p sddia-core-memory --lib`

Límite `ecryptfs`: `file_name.len() <= 128` B en fixtures.

## 9. Cápsulas (**L-CAPSULE** / **AC-6**)

Post-forja / post-seal:

- `binary_count == crate_count`
- `stale_count: 0`
- `missing_count: 0`
- `success: true`

Prohibido fijar un conteo numérico mágico de binarios en docs/ACs.

Secuencia: congelar → `--lib` → release **selectivo** `-p` (PROHIBIDO `--workspace`) → seal JSON inline → `verify-compiled-capsules --json` → DCC cuando aplique.

## 10. Criterios de aceptación (trazabilidad)

| ID | Criterio | Verificación Tekton |
|----|----------|---------------------|
| **AC-1** | Satélite + atoms sin dep crate `sddia-core` | `Cargo.toml` + `cargo tree -i sddia-core` |
| **AC-2** | Tocar `sddia-core` no marca satélite en seal/recycle | Probe inverso + tree |
| **AC-3** | Cuatro `lancedb_*_repo` con `default-features = false` host-local | Diff Cargo.toml + tree features |
| **AC-4** | Sin rebuild satélite al tocar `sddia-core`; tree + probe inverso + lock cloud-free; sin `[profile.release]` | §7 |
| **AC-5** | Contrato cognitivo equivalente | Suites `--lib` atoms/satélite/core/memory |
| **AC-6** | Invariante cápsulas sin número mágico | `verify-compiled-capsules --json` |

### 10.1 Invariantes de cierre

- **KA-TOR-01:** igualdad binarios/crates; stale/missing 0; success true.
- **`execution.md`:** sin literales prohibidos/descartados de `clarify.md` (`apto_coherence`).
- **`validacion.md`:** mapa plano `AC-n: APTO`.
- **Aislamiento:** 0 secretos; 0 ficheros nuevos `docs/todos/`; 0 rutas absolutas host en artefactos sellados.

## 11. Touchpoints (mapa de forja)

| Path | Rol |
|------|-----|
| `SddIA/core/memory/src/cognitive/**` | **Nuevo** — wire 1.1.0 (contract/error/port/version_gate/contract_suite) |
| `SddIA/core/memory/src/lib.rs` | `pub mod cognitive` |
| `SddIA/core/memory/Cargo.toml` | Deps `semver`, `thiserror` |
| `SddIA/sddia-core/src/ports/cognitive_memory/**` | Reexport wire; mock/factory locales |
| `SddIA/sddia-core/Cargo.toml` | Dep `sddia-core-memory` |
| `SddIA/infrastructure/adapters/lancedb_atoms_repo/{Cargo.toml,src/lib.rs}` | Quitar core; imports wire; features lancedb |
| `SddIA/infrastructure/adapters/lancedb_{evolution,thought,preferences}_repo/Cargo.toml` | `default-features = false` |
| `SddIA/tools/lancedb-memory-adapter/{Cargo.toml,src/main.rs}` | Quitar core; imports wire |
| `SddIA/Cargo.toml` | `[profile.release]` **si** procede tras medición |
| `docs/features/aut-310-desacoplo-lancedb-core/{spec,plan,implementation,execution,validacion}.md` | Blueprint + forja + validación |

**Fuera de touchpoints:** mutar semántica 1.1.0; `sddia-io` (salvo force majeure documentada — default **0** diff); proyectores MEM2-03; query MEM2-04; selector/status MEM-02/05; M4 `evolution.lance`; MiniLM/ONNX; `docs/todos/`; habilitar object stores cloud.

## 12. Fuera de alcance

- Reabrir diseño semántico del puerto/adaptador átomo (MEM2-01) más allá de relocalizar wire.
- Proyectores nativo/dominio (MEM2-03) o consulta acotada (MEM2-04).
- Object stores cloud, LanceDB remoto, MiniLM/ONNX, regenerar embeddings.
- Compactación/migración M4 sobre `evolution.lance`.
- Semillas Kaizen en `docs/todos/` desde Tekton/Argos.

## 13. Remisiones

| Ítem | Destino |
|------|---------|
| Clarificaciones | `clarify.md` (L-*) |
| Objetivos | `objectives.md` (O-AUT-310, O1–O6, AC-1…6) |
| Semilla | Kaizen refine `f97e8d21-f40c-4b05-95a5-99e2eeb067f9` |
| Tracker | **AUT-310** → `.SddIA/state/tracker-outbound/AUT-310.jsonl` |
| Prerequisito consumible | `docs/features/cognitive-memory-atom-contracts/` (**AUT-303**, 1.1.0 APTO) |
| BCM / ola memoria | `docs/features/bounded-agent-memory-query`, `docs/features/aut-305-memory-projectors` (consumo; no este corte) |
| Sucesores | Ninguno bloqueante; métrica AC-4 puede forzar knobs perfil |
