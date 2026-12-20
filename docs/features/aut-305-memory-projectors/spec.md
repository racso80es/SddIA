---
feature_name: aut-305-memory-projectors
created: "2026-12-20"
updated: "2026-12-20"
process: feature
base: main
scope: "Proyectores nativo (episodic_memory + capability_usage) y dominio software-engineering vía CognitiveMemoryPort 1.1.0; store_key relativa; --lib sin LanceDB"
branch_name: feat/aut-305-memory-projectors
persist_ref: docs/features/aut-305-memory-projectors
pbi_ref: AUT-305
document_id: PBI-MEM2-03
execution_id: "dee3b5b7-5dab-4f65-afb4-5c33df003cff"
refinement_execution_id: "d6df734e-97a5-4b77-9fb9-329e950a413b"
norm_ref: features-documentation-pattern
agent: dedalo
phase: diseno-blueprint
version_spec: "1.0.0"
status: blueprint-ready
mayeuta_verdict: ok
laudo: aut-305-memory-projectors-native-domain-atoms
depends_on:
  - AUT-303
tracker_channel: ".SddIA/state/tracker-outbound/AUT-305.jsonl"
---

# Especificación técnica — aut-305-memory-projectors

Entrada: `objectives.md` + `clarify.md` (laudos L-*) + semilla **PBI-MEM2-03** / canal **AUT-305** (refine `d6df734e-…`, verdict `refined`). Dependencia en árbol: **AUT-303** / **PBI-MEM2-01** (contrato `sddia.cognitive.memory` **1.1.0** APTO).

## 0. Evidencia anclaje (revalidada Dedalo)

| Artefacto | Estado vivo | Implicación forja |
|-----------|-------------|-------------------|
| `ports/cognitive_memory/{port,contract,memory_mock,memory_factory}.rs` | Contrato **1.1.0**; `upsert_atom` + lineage `superseded_by`; `InMemoryMemoryMock`; factory solo mock en tests | Consumir sin reabrir semántica (**L-DEP** / **L-PORT**) |
| `execute-process` engine | Solo `memory_provider_resolve` + `memory_evolution_ingest_core`; **0** superficie `CognitiveMemoryPort` / proyectores | Añadir módulo nativo + hook de cierre (**L-NATIVE** / **L-COACT**) |
| `AnomalyStorePort` + `AnomalyStatus` | `list_anomalies`; terminal histéresis = `Recovered` (`recovered`) + `recovered_at_utc` | “Convergida” ≡ `AnomalyStatus::Recovered` |
| `publish_vector_memory_indexed` | `payload.store_path` = `lancedb_uri(repo)` **absoluto** | Contraste: este corte exige **clave relativa** en payloads de proyector (**L-PATH** / AC-5); **no** reabrir VMI salvo touchpoint explícito fuera de alcance |
| `MemoryDiFactory` | Sin callers productivos fuera del módulo; satélite `atoms.*` abre adapter directo | Inyectar `Arc<dyn CognitiveMemoryPort>` en proyectores; prod vía adapter átomos / builder registrado; tests solo mock |
| Codex SE | Único crate `sw-cycle-persist`; `execute-process` ya depende de él | Nuevo hermano `sw-memory-projector` fuera de `sddia-core` (**L-DOMAIN** / **L-OPAQUE**) |
| Co-activación | **Sin** ledger dedicado de paths/contratos/cápsulas tocados | Snapshot pasivo desde artefactos ya materializados en cierre (`phase_reports` / receipts / `di_binding`) — **0** telemetría nueva |
| Baseline DoR | `003a55c3` (rama recreada desde `main`) | Ancla refine-item |

## 1. Contexto y decisión

Cerrar el hueco de la ola 2: al cierre de ejecución, proyectar anomalías **recovered** a átomos `episodic_memory` y la co-activación pasiva a `capability_usage`, más un primer proyector de dominio `software-engineering` opaco fuera del Shared Kernel.

| Vector | Laudo |
|--------|-------|
| Nativo episodios | **L-NATIVE** — `Recovered` → `episodic_memory` + `superseded_by` en reemisión |
| Co-activación | **L-COACT** — ficheros/contratos/cápsulas ya observados → `capability_usage` |
| Dominio SE | **L-DOMAIN** / **L-OPAQUE** — crate fuera de `sddia-core`; solo literales opacos |
| Puerto | **L-PORT** — escritura exclusiva `CognitiveMemoryPort::upsert_atom` |
| Mock | **L-MOCK** — `--lib` con `InMemoryMemoryMock`; 0 LanceDB |
| Paths | **L-PATH** — `store_key` relativa de cúmulo en payload |
| Cápsulas | **L-CAPSULE** — invariante igualdad; sin número mágico |
| Dependencia | **L-DEP** — consumir AUT-303; no mutar contrato 1.1.0 |
| Alcance | **L-SCOPE** — fuera M4, MEM-02…05, reabrir MEM2-01, mutar `AnomalyStorePort` más allá de lectura |
| Tracker | **L-TRACKER** — AUT-305; sin `docs/todos/` |
| Git | **L-GIT** — solo `skill:git-manager` |

## 2. Arquitectura objetivo

```mermaid
flowchart TB
  CLOSE["residual_runner / executor\npost aggregate_execution_terminal"] --> HOOK["memory_atom_project::run_close_projections"]
  HOOK --> ANO["AnomalyStorePort::list_anomalies\nfilter Recovered"]
  HOOK --> COA["PassiveCoactivationSnapshot\nphase_reports / receipts / di_binding"]
  HOOK --> SE["sw-memory-projector\nliterales opacos SE"]
  ANO --> PORT["CognitiveMemoryPort\nupsert_atom"]
  COA --> PORT
  SE --> PORT
  PORT --> MOCK["InMemoryMemoryMock\n--lib"]
  PORT --> ATOMS["LanceDbAtomsAdapter / atoms.*\nprod"]
  CORE["sddia-core 1.1.0 DOMAIN_BLIND"] -.->|sin tipos SE| SE
```

Reglas de capas:

1. **Kernel:** intacto salvo consumo de tipos ya existentes (`MemoryAtom`, `UpsertAtomRequest`, …). **`0` campos/tipos `software-engineering` en `sddia-core`**.
2. **Nativo (`execute-process`):** módulo de proyección + hook fail-soft en cierre; depende de `AnomalyStorePort` (ya vía `sddia-telemetry-rollup`) y `CognitiveMemoryPort`.
3. **Dominio (`sw-memory-projector`):** crate hermano de `sw-cycle-persist`; recibe `&dyn CognitiveMemoryPort` + literales `namespace`/`domain`/`collection` como `&str`/`String`.
4. **Tests `--lib`:** solo `InMemoryMemoryMock`; prohibido abrir LanceDB / tempfile de vector store en tests de proyectores.
5. **Prohibido:** bypasear a LanceDB desde el proyector; rutas absolutas de host en payload; telemetría/emitter nuevos para “inventar” co-activación; tipos de dominio en Shared Kernel; materializar `docs/todos/`.

## 3. Literales opacos canónicos

| Constante (crate dueño) | Valor | Uso |
|-------------------------|-------|-----|
| `NS_NATIVE` (execute-process) | `sddia.cognitive.native` | `MemoryAtom.namespace` nativo |
| `COLL_EPISODIC` | `episodic_memory` | `collection` anomalías recovered |
| `COLL_CAPABILITY` | `capability_usage` | `collection` co-activación |
| `DOMAIN_SE` (`sw-memory-projector`) | `software-engineering` | `domain` opaco SE |
| `NS_SE` (`sw-memory-projector`) | `sddia.cognitive.domain.software-engineering` | `namespace` SE |
| Trust nativo / SE soberano | `TrustTier::CoreSovereign` | átomos de cierre de ejecución |

El proyector SE **no** introduce enums/structs de dominio en `sddia-core`; solo pasa estos strings al construir `MemoryAtom`.

## 4. Semántica nativa — episodios (**AC-1** / **L-NATIVE**)

### 4.1 Selección

- Fuente: `AnomalyStorePort::list_anomalies()`.
- Filtro: `record.status == AnomalyStatus::Recovered`.
- **No** mutar el store; solo lectura.

### 4.2 Mapeo a `MemoryAtom`

| Campo | Regla |
|-------|-------|
| `atom_id` | `fingerprint` (identidad lógica estable) |
| `id` | Nueva revisión por upsert (mock/adapter generan/conservan según contrato 1.1.0) |
| `namespace` | `NS_NATIVE` |
| `collection` | `Some(COLL_EPISODIC)` |
| `domain` | `None` (nativo; dominio solo en proyector SE) |
| `trust_tier` | `CoreSovereign` |
| `status` | `Some("active")` en la revisión emitida |
| `payload` | Objeto JSON con al menos: `fingerprint`, `code` (wire), `severity`, `origin`, `recovered_at_utc`, `store_key` (**relativa**), `execution_ids` (copia), `tracker_refs` (copia) |
| `updated_at_unix_s` | Reloj inyectable / `SystemClock` del contrato |

### 4.3 Reemisión / lineage

- Segunda proyección del mismo `fingerprint` con payload semánticamente distinto → upsert escribe `superseded_by` en la revisión anterior (**contrato 1.1.0** / mock ya APTO).
- Idempotencia: payload idéntico → sin nueva revisión (`previous_id: None`).

## 5. Semántica nativa — co-activación (**AC-2** / **L-COACT**)

### 5.1 Definición Dedalo (única)

**Co-activación pasiva** = observación ya materializada en el cierre de la ejecución, sin emitters nuevos:

| Kind | Señal ya existente | Identidad lógica (`atom_id` seed) |
|------|--------------------|-----------------------------------|
| `capsule` | `telemetry_receipts[].capsule_id` y/o handlers `capsule-*` en `phase_reports` | `capability:capsule:{capsule_id}` |
| `contract` | `di_binding` / contrato DI expuesto en salida de delegates / capability-di | `capability:contract:{binding_id}` |
| `file` | Paths relativos ya presentes en reportes/handlers de fase (p.ej. persist_ref tocado o path relativo en salida); **nunca** absolutas de host | `capability:file:{rel_path}` |

Si una señal no aporta identidad no vacía → se omite (fail-soft).

### 5.2 Snapshot

```text
PassiveCoactivationSnapshot {
  execution_id: String,
  items: Vec<{ kind, identity, source_hint }>
}
```

Construido en el hook a partir de estado en memoria / `execution_report` ya persistible — **sin** nuevo canal EDA ni ledger paralelo.

### 5.3 Mapeo a `MemoryAtom`

| Campo | Regla |
|-------|-------|
| `atom_id` | `capability:{kind}:{identity}` (estable por ejecución+identidad; reemisión cross-exec usa misma identidad de capability → lineage) |
| `namespace` | `NS_NATIVE` |
| `collection` | `Some(COLL_CAPABILITY)` |
| `domain` | `None` |
| `trust_tier` | `CoreSovereign` |
| `payload` | `kind`, `identity`, `execution_id`, `source_hint`, `store_key` (relativa) |

## 6. Proyector dominio `software-engineering` (**AC-3** / **L-DOMAIN**)

### 6.1 Crate

| Pieza | Valor |
|-------|-------|
| Path | `SddIA/library/codexes/codex-software-engineering/crates/sw-memory-projector` |
| Package | `sw-memory-projector` |
| Deps | `sddia-core` (puerto/contrato), `serde`/`serde_json`; **0** `lancedb`/`arrow`/`tokio` |
| Workspace | Miembro en `SddIA/Cargo.toml`; `execute-process` añade dep path (espejo `sw-cycle-persist`) |

### 6.2 API mínima

```text
pub fn project_software_engineering_atoms(
    port: &dyn CognitiveMemoryPort,
    inputs: &SeProjectionInput,
) -> Result<SeProjectionReport, SeProjectionError>
```

- `SeProjectionInput` vive **en el crate SE** (no en `sddia-core`).
- Construye `MemoryAtom` con `domain = Some(DOMAIN_SE)`, `namespace = NS_SE`, `collection` opaca aportada por el input (string).
- Escritura solo `port.upsert_atom`.

### 6.3 Oráculo AC-3

Verificación estática / test de guarda: `rg`/assert de que `SddIA/sddia-core/**` **no** gana símbolos `software_engineering` / `SoftwareEngineering` / literales de tipo de dominio SE nuevos. El string `"software-engineering"` solo aparece en el crate SE (y docs del feature).

## 7. Hook de cierre (**L-NATIVE** / **L-COACT**)

### 7.1 Punto de inserción

Ancla primaria: **`residual_runner::run_generic`** — inmediatamente **después** de `phase_terminal::aggregate_execution_terminal` y **antes** de `thermodynamic::run` (y espejo en el cierre del `executor` / runners que ya persisten `execution_report`).

`delivery_close::run` y `phase_terminal` puro **no** son el dueño del I/O de proyección.

### 7.2 Orquestación `run_close_projections`

1. Resolver `store_key` relativa (§8).
2. Abrir / inyectar `AnomalyStorePort` (p.ej. `FsAnomalyStore::from_repo_cumulo` en prod; mock en tests).
3. Proyectar recovered → episodic.
4. Construir `PassiveCoactivationSnapshot` → capability_usage.
5. Si el perfil de dominio del proceso es SE (`domain_profile` / `codex_slug` software-engineering), invocar `sw-memory-projector`.
6. **Fail-soft:** errores de proyección se registran en el reporte de proyección / log de fase; **no** voltean el veredicto terminal ya agregado.

### 7.3 Inyección del puerto cognitivo

| Ambiente | Binding |
|----------|---------|
| `--lib` / unit | `InMemoryMemoryMock` / `MemoryDiFactory::with_test_role_defaults` |
| Productivo | `Arc<dyn CognitiveMemoryPort>` → `LanceDbAtomsAdapter` (infra AUT-303) o builder registrado; **prohibido** que el módulo de proyección importe APIs LanceDB directamente |

## 8. `store_key` relativa (**AC-5** / **L-PATH**)

### 8.1 Helper

```text
fn relative_lancedb_store_key(repo: &Path) -> String
```

1. Leer `cumulo.paths.json` → `/paths/lancedbStore` (trim, strip `./`).
2. Si ausente → default canónico `.SddIA/vector_store/lancedb` (o `.SddIA/vector_store/lancedb/` — **una** forma fija en forja; sin `repo.join` en el string emitido).
3. Assert de guarda: el string **no** empieza por `/`, `~/`, ni drive Windows.

### 8.2 Contraste VMI

`publish_vector_memory_indexed` hoy emite `store_path` absoluto. **Fuera de alcance** de este PBI corregir VMI (**L-SCOPE**). AC-5 se verifica sobre payloads de **átomos proyectados** (y reporte de proyección), no sobre el evento VMI legado.

## 9. Mock y suite (**AC-4** / **L-MOCK**)

| Suite | Crate | Casos mínimos |
|-------|-------|---------------|
| Nativo episodios | `execute-process --lib` | `Recovered` → upsert `episodic_memory`; reemisión → `superseded_by`; no-Recovered no proyecta |
| Nativo co-activación | `execute-process --lib` | snapshot con capsule/contract/file → `capability_usage`; identidad vacía omitida |
| Dominio SE | `sw-memory-projector --lib` | upsert con `domain=software-engineering`; 0 tipos en core |
| Paths | ambos | payload `store_key` relativa; rechazo/guarda si se intenta absoluta |

**Prohibido** en estas suites: abrir LanceDB, `std::fs` sobre vector store real, I/O de red.

Límite `ecryptfs`: nombres de fixtures `file_name.len() <= 128` B.

## 10. Criterios de aceptación (trazabilidad)

| ID | Criterio | Verificación Tekton |
|----|----------|---------------------|
| **AC-1** | Anomalía `Recovered` → átomo `episodic_memory` con `superseded_by` en reemisión | `--lib` nativo + mock |
| **AC-2** | Co-activación pasiva ficheros/contratos/cápsulas → `capability_usage` | `--lib` nativo + mock |
| **AC-3** | Proyector SE sin tipos de dominio en `sddia-core` | `--lib` SE + guarda estática core |
| **AC-4** | Tests `--lib` ambos proyectores sin I/O LanceDB | `cargo test -p … --lib` |
| **AC-5** | Payload con `store_key` relativa (0 absolutas host) | asserts en suites + inspección payload |
| **AC-6** | `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; sin número mágico de binarios | `verify-compiled-capsules --json` post-seal |

### 10.1 Invariantes de cierre

- **KA-TOR-01:** igualdad binarios/crates; stale/missing 0; success true.
- **`execution.md`:** no citar literales prohibidos/descartados de `clarify.md` (`apto_coherence`).
- **`validacion.md`:** mapa plano `AC-n: APTO`.
- **Aislamiento:** 0 secretos; 0 ficheros nuevos `docs/todos/`; 0 rutas absolutas host en artefactos sellados de proyección.

## 11. Touchpoints (mapa de forja)

| Path | Rol |
|------|-----|
| `SddIA/engine/execute-process/src/engine/memory_atom_project.rs` | **Nuevo** — proyectores nativos + `run_close_projections` + `relative_lancedb_store_key` |
| `SddIA/engine/execute-process/src/engine/mod.rs` | Export módulo |
| `SddIA/engine/execute-process/src/engine/residual_runner.rs` | Hook post-`aggregate_execution_terminal` |
| `SddIA/engine/execute-process/src/engine/executor.rs` (y espejos de cierre si aplican) | Misma llamada fail-soft |
| `SddIA/engine/execute-process/Cargo.toml` | Dep `sw-memory-projector` |
| `SddIA/library/codexes/codex-software-engineering/crates/sw-memory-projector/**` | **Nuevo** crate dominio |
| `SddIA/Cargo.toml` | Miembro workspace |
| `SddIA/sddia-core/src/ports/cognitive_memory/**` | **Solo consumo**; 0 tipos SE |
| `SddIA/engine/sddia-telemetry-rollup/src/ports/anomaly_store.rs` | Lectura vía trait existente |
| `docs/features/aut-305-memory-projectors/{spec,plan,implementation,execution,validacion}.md` | Blueprint + forja + validación |

**Fuera de touchpoints:** mutar contrato 1.1.0 / `evolution.lance` / M4; selector MEM-02; schemas MEM-03; poda MEM-04; `memory-store-status` MEM-05; “arreglar” `store_path` de VMI; tipos dominio en `sddia-core`; `docs/todos/`.

## 12. Fuera de alcance

- Reabrir / reimplementar contrato átomo MEM2-01 más allá de consumirlo.
- Compactación/migración M4 sobre `evolution.lance`.
- MEM-02…05 (selector, schemas Sustrato B, poda, status).
- Tipos de dominio en Shared Kernel.
- Telemetría nueva para co-activación.
- Corregir `Vector_Memory_Indexed.store_path` absoluto (contraste documentado).
- Semillas Kaizen en `docs/todos/` desde Tekton/Argos.

## 13. Remisiones

| Ítem | Destino |
|------|---------|
| Clarificaciones | `clarify.md` (L-*) |
| Objetivos | `objectives.md` (O-MEM2-03, O1–O6, AC-1…6) |
| Semilla | **PBI-MEM2-03** / refine `d6df734e-97a5-4b77-9fb9-329e950a413b` |
| Tracker | **AUT-305** → `.SddIA/state/tracker-outbound/AUT-305.jsonl` |
| Prerequisito | `docs/features/cognitive-memory-atom-contracts/` (**AUT-303**, contrato 1.1.0) |
| Anomalías | `AnomalyStorePort`, `AnomalyStatus::Recovered` |
| Sucesores | MEM-02…05; posible remediación VMI paths |
