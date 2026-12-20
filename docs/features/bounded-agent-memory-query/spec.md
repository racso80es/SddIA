---
feature_name: bounded-agent-memory-query
created: "2026-12-20"
updated: "2026-12-20"
process: feature
base: main
scope: "Consulta acotada CognitiveMemoryPort (top_k=4, max_tokens=800) en Mayeuta/Dédalo/Argos del proceso feature; abstención limpia; Tekton sin query_atoms; provenance trust_tier+source_uri+source_fingerprint"
branch_name: feat/bounded-agent-memory-query
persist_ref: docs/features/bounded-agent-memory-query
pbi_ref: AUT-307
document_id: PBI-MEM2-04
execution_id: "39930f74-d618-4cef-a4ba-a8ea6499901b"
refinement_execution_id: "6bc50e9d-14df-4479-a0b0-57445c1d687b"
norm_ref: features-documentation-pattern
agent: dedalo
phase: diseno-blueprint
version_spec: "1.0.0"
status: blueprint-ready
mayeuta_verdict: ok
laudo: bounded-agent-memory-query-mayeuta-dedalo-argos-tekton-isolated
depends_on:
  - AUT-303
  - AUT-305
tracker_channel: ".SddIA/state/tracker-outbound/AUT-307.jsonl"
---

# Especificación técnica — bounded-agent-memory-query

Entrada: `objectives.md` + `clarify.md` (laudos L-*) + semilla **PBI-MEM2-04** / canal **AUT-307** (refine `6bc50e9d-…`, verdict `refined`). Dependencias en árbol: **AUT-303** / **PBI-MEM2-01** (contrato `sddia.cognitive.memory` **1.1.0** APTO) y **AUT-305** / **PBI-MEM2-03** (átomos proyectados recuperables APTO).

## 0. Evidencia anclaje (revalidada Dedalo)

| Artefacto | Estado vivo | Implicación forja |
|-----------|-------------|-------------------|
| `ports/cognitive_memory/{contract,port,memory_mock}.rs` | Contrato **1.1.0**; `QueryBudget.top_k` / `max_tokens`; `query_atoms`; `MemoryAtom.trust_tier`; anclas provenance **en payload** | Consumir sin reabrir DTO (**L-PORT** / **L-DEP**) |
| `QueryAtomsResult` | Solo `atoms: Vec<MemoryAtom>` — **sin** `score`/`distance` | Umbral de relevancia = gate post-query Dedalo (§5), no campo nuevo en contrato |
| `memory_atom_project.rs` `CapsuleCognitiveMemoryPort` | `query_atoms` → `InvalidRequest("…not used in close projections")` | **No** reutilizar para consulta de fase; camino lectura distinto (**L-PORT**) |
| Proyectores AUT-305 payloads | Episódicos: `fingerprint`, `store_key`, …; capability: `kind`/`identity`/`source_hint`/`store_key` — **sin** claves literales `source_uri`/`source_fingerprint` | Normalizar anclas en el formateador de fragmentos (§6) sin mutar proyectores (**L-SCOPE**) |
| `process/feature.md` | Fases `stabilization`→Mayeuta, `design`→Dédalo, `execution`→Tekton, `verification`→Argos | Consulta solo estabilización/diseño/verificación (**L-PHASES** / **L-TEKTON**) |
| `kalma2-agent-runtime-cursor.py` | `run_agent_phase` → Evidence Bridge Argos → `build_prompt`; `is_tekton_execution_phase`; **0** bloque memoria cognitiva | Hook principal pre-`build_prompt` (**L-HOOK**) |
| `agent_runtime.rs` | Payload `AGENT_PHASE` + `inject_runtime_evidence_from_state` | Espejo opcional de flags/contexto; la prótesis formatea el bloque |
| Satélite `atoms.query` | `lancedb-memory-adapter` acepta `operation: atoms.query` + `budget` + `query_text` | Camino productivo de lectura vía cápsula/tool JSON (**L-PORT**) |
| Baseline DoR | `003a55c3` | Ancla refine-item |

## 1. Contexto y decisión

Inyectar una **consulta acotada** a `CognitiveMemoryPort` en las fases de estabilización (`agent:mayeuta`), diseño (`agent:dedalo`) y verificación (`agent:argos`) del proceso `feature`, con **abstención limpia** cuando no hay fragmentos inyectables, y **sin** `query_atoms` en la fase de ejecución de `agent:tekton`.

| Vector | Laudo |
|--------|-------|
| Misión | **L-MISSION** — consulta acotada Mayeuta/Dédalo/Argos; Tekton aislado |
| Fases | **L-PHASES** — solo `stabilization` / `design` / `verification` |
| Presupuesto | **L-BUDGET** — duro único `top_k=4`, `max_tokens=800` |
| Abstención | **L-ABSTAIN** — sin bloque vacío / placeholder |
| Provenance | **L-PROVENANCE** — cada fragmento: `trust_tier` + `source_uri` + `source_fingerprint` |
| Tekton | **L-TEKTON** — fase `execution` / `agent:tekton` no llama `query_atoms` |
| Puerto | **L-PORT** — solo `CognitiveMemoryPort` / satélite `atoms.query`; 0 LanceDB directo en orquestador |
| Hook | **L-HOOK** — pre-`build_prompt` en runtime Cursor; skip Tekton |
| Umbral | **L-THRESHOLD** — gate post-query sin score de contrato (§5) |
| Cápsulas | **L-CAPSULE** — `binary_count == crate_count`; stale/missing 0; success true |
| DA-2 | **L-DA2** — 0 rutas absolutas de host en fragmentos |
| Dependencias | **L-DEP** — consumir AUT-303 + AUT-305 |
| Alcance | **L-SCOPE** — fuera Tekton-query, reabrir MEM2-01/03, AUT-306 QA slugs, MEM-02…04 |
| Tracker | **L-TRACKER** — AUT-307; sin `docs/todos/` |
| Git | **L-GIT** — solo `skill:git-manager` |

## 2. Arquitectura objetivo

```mermaid
flowchart TB
  EP["execute-process\nagent_runtime::invoke_agent_phase"] --> PAY["payload AGENT_PHASE"]
  PAY --> RT["kalma2-agent-runtime-cursor.py\nrun_agent_phase"]
  RT --> GATE{"¿fase memory-eligible?\nMayeuta/Dédalo/Argos"}
  GATE -->|no Tekton| SKIP["sin query_atoms"]
  GATE -->|sí| Q["bounded_agent_memory::query\nCognitiveMemoryPort / atoms.query"]
  Q --> PORT["CognitiveMemoryPort 1.1.0"]
  PORT --> MOCK["InMemoryMemoryMock --lib"]
  PORT --> SAT["atoms.query satélite / LanceDbAtomsAdapter"]
  Q --> TH["L-THRESHOLD + provenance gate"]
  TH -->|0 inyectables| ABS["abstención limpia\nsin bloque"]
  TH -->|N≥1| BLK["bloque Bounded Cognitive Memory\nen build_prompt"]
  ABS --> BP["build_prompt"]
  BLK --> BP
  SKIP --> BP
  CLOSE["memory_atom_project close projections"] -.->|prohibido query| Q
```

Reglas de capas:

1. **Kernel (`sddia-core` cognitive_memory):** **intactos** DTOs 1.1.0; **0** campos nuevos de score/provenance top-level (**L-DEP** / **L-SCOPE**).
2. **Motor (`execute-process`):** módulo nuevo `bounded_agent_memory` (presupuesto fijo, normalización provenance, oráculos `--lib` con mock); **no** usar `CapsuleCognitiveMemoryPort` de proyección.
3. **Prótesis (`kalma2-agent-runtime-cursor.py`):** decide elegibilidad de fase, invoca consulta (o consume resultado ya en payload), formatea bloque opcional en `build_prompt`; espejo del Evidence Bridge Argos.
4. **Lectura productiva:** `CognitiveMemoryPort::query_atoms` vía DI / cápsula `atoms.query` (mismo envelope que upsert AUT-305); **prohibido** abrir LanceDB desde el runtime Python o el módulo de proyección.
5. **Prohibido:** `query_atoms` en camino Tekton; placeholders de memoria; rutas absolutas host; slugs QA `memory-query`/`memory-maintain`; reabrir proyectores salvo consumo de átomos ya escritos.

## 3. Elegibilidad de fase (**L-PHASES** / **L-TEKTON** / AC-1 / AC-4)

| Condición | ¿Consulta? |
|-----------|------------|
| `process` = `feature` **y** agente ∈ {`mayeuta`,`dedalo`,`argos`} (o fase `stabilization`/`design`/`verification`) | **Sí** |
| `is_tekton_execution_phase(doc)` = true / agente `tekton` / fase `execution` | **No** — ni llamada al puerto ni bloque |
| Otros procesos / agentes | **No** en este PBI (fuera de alcance) |

Oráculo AC-4: test estático o runtime que el camino Tekton **no** invoque `query_atoms` / helper de bounded memory (assert de ausencia de call / flag `memory_query_skipped: tekton`).

## 4. Presupuesto de consulta (**L-BUDGET** / AC-1)

Constante única (Mayeuta = Dédalo = Argos):

```text
BOUNDED_AGENT_MEMORY_BUDGET = QueryBudget {
  max_results: 4,
  top_k: Some(4),
  max_tokens: Some(800),
  status: Some("active"),   // defecto efectivo active si se omite
  trust_tier: None,         // mock/filtro-only; satélite híbrida puede exigir tier — ver §4.1
  namespace / domain / collection: según semilla de query (§4.2)
}
```

### 4.1 Camino satélite vs mock

- **`--lib` / unit:** `InMemoryMemoryMock` — filtro-only + presupuestos; `trust_tier` opcional en budget (compat contrato).
- **Productivo híbrido (`atoms.query` con `query_text`):** si el satélite exige `trust_tier` (**L-HYBRID** AUT-303), el hook fija un filtro permitido sin ampliar presupuesto: preferir omitir tier en filtro-only cuando no hay embedding path; si la invocación usa `query_text`, enviar `trust_tier` mínimo viable documentado en forja **sin** cambiar `top_k`/`max_tokens` (p.ej. consultar sin restringir a un solo tier vía dos passes **prohibido** — una sola query). Dedalo fija: en productivo con `query_text`, usar budget **sin** `trust_tier` solo si el adapter lo acepta; si el adapter vigente rechaza `None`, usar filtro-only (`query_text` ausente) + `max_results`/`top_k`/`max_tokens` sobre átomos `active` del namespace nativo/SE — **una** estrategia elegida en T0 y cubierta por test. Preferencia Dedalo: **filtro-only acotado** primero (namespace nativo + SE domain opcional, `status=active`, `top_k=4`, `max_tokens=800`) para no pelear con obligatoriedad de tier híbrida; `query_text` opcional solo si el binding productivo lo soporta con tier explícito sin romper AC-1.

### 4.2 Semilla de query (`query_text` / filtros)

| Campo | Regla |
|-------|-------|
| `query_text` | Opcional; si se usa: extracto corto del input de fase (`refined_requirements` / cuerpo objectives / bug_summary / evidence digest) truncado a ≤512 chars; 0 secretos |
| `namespace` | Preferir `sddia.cognitive.native` y/o `sddia.cognitive.domain.software-engineering` según disponibilidad del binding (una query; si el puerto no admite OR, priorizar nativo) |
| `domain` / `collection` | Opcionales; no reabrir literales AUT-305 |
| `repository_path` | Relativo de cúmulo (`.`) — **L-DA2** |

## 5. Umbral de relevancia / abstención (**L-THRESHOLD** / **L-ABSTAIN** / AC-2)

El contrato **1.1.0** no expone score. Definición canónica Dedalo (única):

```text
injectable = []
for atom in query_atoms(...).atoms:  # ya truncados por top_k / max_tokens del puerto
    frag = try_format_fragment(atom)  # §6 — exige provenance completo + 0 abs host
    if frag.is_some():
        injectable.append(frag)

if injectable.is_empty():
    → ABSTAIN: build_prompt SIN sección/bloque de memoria (ni título vacío ni stub)
else:
    → INJECT: bloque con ≤4 fragmentos (respetando orden del puerto)
```

Interpretación de «bajo umbral» (AC-2 / L-ABSTAIN):

1. Resultado vacío del puerto tras presupuesto, **o**
2. Todos los átomos fallan el gate de provenance / DA-2.

**Prohibido:** inyectar bloque con cero ítems; texto tipo “sin memoria”; conteos mágicos en el prompt.

Fallos de I/O / puerto: **fail-soft** → abstención limpia (log/flag `memory_query_error` en evidencia interna si existe canal; **no** tumbar la fase).

## 6. Provenance y formato de fragmento (**L-PROVENANCE** / **L-DA2** / AC-3)

### 6.1 Resolución de anclas (sin mutar AUT-305)

| Campo fragmento | Fuente |
|-----------------|--------|
| `trust_tier` | `MemoryAtom.trust_tier` (literal snake_case del enum) — **obligatorio** |
| `source_fingerprint` | `payload.source_fingerprint` **o**, si ausente, `payload.fingerprint` (episódicos AUT-305) **o** hash estable de `atom_id`/`id` solo como último recurso documentado; vacío → átomo **no inyectable** |
| `source_uri` | `payload.source_uri` si presente y relativa/token; si ausente: derivar token relativo canónico — p.ej. `memory://{namespace}/{collection}/{logical_atom_id}` o `payload.store_key` / `payload.source_hint` si ya relativos; si solo hay path absoluto → **descartar** átomo (**L-DA2**) |

### 6.2 Schema mínimo del bloque en prompt

```text
## Bounded Cognitive Memory
- trust_tier: <literal>
  source_uri: <rel-or-token>
  source_fingerprint: <non-empty>
  excerpt: <payload digest ≤N chars, sin secretos>
```

Reglas:

- Cada ítem declara los **tres** campos de provenance (AC-3).
- `excerpt`: resumen opaco del payload (JSON compacto truncado o campos allowlist); **0** secretos; **0** abs host.
- Orden = orden de `QueryAtomsResult.atoms` tras gate.

## 7. Hook de runtime (**L-HOOK**)

### 7.1 Punto de inserción primario

`SddIA/scripts/tools/kalma2-agent-runtime-cursor.py` — `run_agent_phase`:

1. (Existente) Evidence Bridge si `is_evidence_gate`.
2. (**Nuevo**) Si memory-eligible y **no** Tekton → `query_bounded_agent_memory(doc)` → `memory_fragments | None`.
3. `build_prompt(doc, evidence=…, memory_fragments=…)` — si `None`/vacío, omitir sección.

### 7.2 Complemento motor (tests `--lib`)

`SddIA/engine/execute-process/src/engine/bounded_agent_memory.rs` (nuevo):

- Constantes de presupuesto.
- `fn is_memory_query_phase(agent|phase) -> bool`.
- `fn query_bounded_atoms(port, seed) -> BoundedMemoryOutcome { Inject(Vec<Fragment>) | Abstain }`.
- Normalización §6 + tests con `InMemoryMemoryMock` (AC-1…3).
- Helper opcional para enriquecer payload `AGENT_PHASE` (espejo Evidence) **sin** obligar a Python a reimplementar la semántica.

La prótesis Python puede: (a) llamar cápsula `atoms.query` con el budget fijo, o (b) consumir fragmentos ya materializados en el payload si el motor los inyectó. Semántica de abstención/provenance **única** en el módulo Rust cuando exista; Python solo formatea o delega.

## 8. Criterios de aceptación (trazabilidad)

| ID | Criterio | Verificación Tekton |
|----|----------|---------------------|
| **AC-1** | Mayeuta, Dédalo y Argos consultan con `top_k=4` y `max_tokens=800` | Tests `--lib` budget + smoke runtime elegible |
| **AC-2** | Bajo umbral → prompt sin bloque de memoria | Test abstención (lista vacía / provenance fail) |
| **AC-3** | Cada fragmento inyectado lleva `trust_tier`, `source_uri`, `source_fingerprint` | Assert formateador + fixture átomo |
| **AC-4** | Tekton / execution no llama `query_atoms` | Oráculo estático/runtime skip |
| **AC-5** | `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; sin número mágico de binarios | `verify-compiled-capsules --json` post-seal |

### 8.1 Invariantes de cierre documental

- **KA-TOR-01:** igualdad binarios/crates; stale/missing 0; success true.
- **`execution.md`:** no citar literales prohibidos/descartados de `clarify.md` (`apto_coherence`).
- **`validacion.md`:** mapa plano `AC-n: APTO`.
- **Aislamiento:** 0 secretos; 0 ficheros nuevos `docs/todos/`; 0 rutas absolutas host en fragmentos/evidencia de consulta.

## 9. Touchpoints (mapa de forja)

| Path | Rol |
|------|-----|
| `SddIA/engine/execute-process/src/engine/bounded_agent_memory.rs` | **Nuevo** — presupuesto, gate, provenance, outcome Inject/Abstain |
| `SddIA/engine/execute-process/src/engine/mod.rs` | Export módulo |
| `SddIA/engine/execute-process/src/engine/agent_runtime.rs` | (Opc.) enriquecer `AGENT_PHASE` / flags; **no** habilitar query en Tekton |
| `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py` | Hook pre-`build_prompt` + bloque opcional; skip Tekton |
| `SddIA/engine/execute-process/src/engine/memory_atom_project.rs` | **No** abrir `query_atoms` del stub; contraste documentación |
| `SddIA/sddia-core/src/ports/cognitive_memory/**` | **Solo consumo** 1.1.0 |
| `docs/features/bounded-agent-memory-query/{spec,plan,implementation,execution,validacion}.md` | Blueprint + forja + validación |

**Fuera de touchpoints:** mutar contrato 1.1.0; reescribir proyectores AUT-305; slugs QA AUT-306; selector MEM-02; schemas/poda MEM-03/04; `docs/todos/`.

## 10. Fuera de alcance

- Invocar memoria cognitiva durante la forja Tekton.
- Reabrir diseño del puerto/adaptador átomo (MEM2-01) o proyectores (MEM2-03) más allá de consumirlos / normalizar anclas en el formateador.
- Exponer/alterar slugs Canal 1 `memory-query` / `memory-maintain` (AUT-306).
- Selector genómico, schemas Sustrato B o poda (MEM-02…04).
- Añadir `score` al contrato 1.1.0.
- Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos.

## 11. Remisiones

| Ítem | Destino |
|------|---------|
| Clarificaciones | `clarify.md` (L-*) |
| Objetivos | `objectives.md` (O-MEM2-04, O1–O5, AC-1…5) |
| Semilla | **PBI-MEM2-04** / refine `6bc50e9d-14df-4479-a0b0-57445c1d687b` |
| Tracker | **AUT-307** → `.SddIA/state/tracker-outbound/AUT-307.jsonl` |
| Prerequisitos | `docs/features/cognitive-memory-atom-contracts/` (**AUT-303**); `docs/features/aut-305-memory-projectors/` (**AUT-305**) |
| Proceso | `SddIA/library/codexes/codex-software-engineering/process/feature.md` |
| Sucesores | posibles: unificar provenance en proyectores; score opcional en contrato menor futuro |
