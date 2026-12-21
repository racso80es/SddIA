---
feature_name: aut-319-useful-hit-rate
created: "2026-12-21"
updated: "2026-12-21"
process: feature
base: main
scope: "Separar injection_rate de useful_hit_rate real por cruce determinista 0-LLM entre anclas de átomos inyectados y evidencia tocada/citada; SessionMemoryUsageDto + muestras + agregación; ProcessExecutionTelemetryDto 1.1.0 intacto"
branch_name: feat/aut-319-useful-hit-rate
persist_ref: docs/features/aut-319-useful-hit-rate
pbi_ref: AUT-319
refinement_execution_id: "0da3f824-0616-42fa-a687-4734e3412507"
norm_ref: features-documentation-pattern
agent: dedalo
phase: diseno-blueprint
version_spec: "1.0.0"
status: blueprint-ready
mayeuta_verdict: ok
laudo: aut-319-useful-hit-rate-vs-injection-rate
depends_on: []
traces:
  - AUT-307
  - AUT-308
tracker_channel: ".SddIA/state/tracker-outbound/AUT-319.jsonl"
execution_id: "e2adf332-a968-4713-a061-4b23ee6ec208"
baseline_sha: b912b51b
---
# Especificación técnica — aut-319-useful-hit-rate

Entrada: `objectives.md` + `clarify.md` (laudos L-*) + semilla Kaizen **AUT-319** (refine `0da3f824-…`, verdict `refined`). Trazas APTO: **AUT-307** / **AUT-308**.

## 0. Evidencia anclaje (revalidada Dedalo)

| Artefacto | Estado vivo | Implicación forja |
|-----------|-------------|-------------------|
| `SessionMemoryUsageDto` | Campos actuales **sin** `injection_rate`; `useful_hit_rate: f64` | Añadir `injection_rate` + redefinir utilidad (**L-INJECT** / **L-USEFUL**) |
| `aggregate_memory_samples` | `useful_hit_rate = inject_count / query_attempts` | Falso positivo Laboratorio §8.1.1; sustituir por cruce (**L-SPLIT** / **L-FAILCLOSED**) |
| `MemoryQuerySampleDto` | Outcome/tokens/handshake; **0** anclas de átomo | Extender con `injected_anchors` (**L-EVIDENCE**) |
| `bounded_agent_memory` | Emite muestra **sin** copiar `BoundedMemoryFragment` provenance | Al `Inject`, persistir anclas desde fragmentos (**L-SOURCE** vía canal existente) |
| `materialize_telemetry_session_rollup` | `load_memory_query_samples` → `aggregate_memory_samples` → `memory_usage` | Pasar índice de evidencia de sesión al agregador (**L-ENVELOPE**) |
| `ProcessExecutionTelemetryDto` | `deny_unknown_fields`, schema **1.1.0** | **No** tocar (**L-ENVELOPE** / AC fuera ledger) |
| Canal `memory-queries/` | Layout AUT-308 intacto | Solo enriquecer JSON de muestra; **0** árbol nuevo |
| Baseline DoR | `b912b51b` | Ancla refine-item |

## 1. Contexto y decisión

Tras AUT-307/AUT-308 el sobre de sesión agrega muestras, pero `useful_hit_rate` replica la tasa bruta de inyección. En el cierre `2026-12-Q` eso produjo `useful_hit_rate: 1.0` (9/9 inject). Este PBI separa **`injection_rate`** de una **`useful_hit_rate`** fail-closed que exige cruce positivo determinista (0-LLM) entre anclas de átomos inyectados y ficheros/artefactos tocados o citados en la ejecución.

| Vector | Laudo |
|--------|-------|
| Misión | **L-MISSION** — utilidad ≠ inyección |
| Tasa bruta | **L-INJECT** / **L-SPLIT** — campo `injection_rate` explícito |
| Utilidad | **L-USEFUL** — mismo denominador `query_attempts`; solo inject con cruce positivo |
| Wire | **L-F64** — `useful_hit_rate` permanece `f64`; sin `null` |
| Fail-closed | **L-FAILCLOSED** — sin cruce → `0.0`; prohibido `1.0` por sola inyección |
| Determinismo | **L-DET** — 0-LLM; oráculo `--lib` |
| Evidencia | **L-EVIDENCE** — anclas en muestra + join a evidencia ya persistida |
| Sobre | **L-ENVELOPE** — cambios en `SessionMemoryUsageDto` / muestras / agregación; ledger 1.1.0 intacto |
| Alcance | **L-SCOPE** — no reabrir AUT-307 query ni mover métricas al ledger |
| DA-2 | **L-DA2** — 0 abs host en anclas/evidencia |
| Cápsulas | **L-CAPSULE** — `binary_count == crate_count`; stale/missing 0; success true |
| Tracker | **L-TRACKER** — AUT-319; sin `docs/todos/` |
| Git | **L-GIT** — solo `skill:git-manager` |

## 2. Arquitectura objetivo

```mermaid
flowchart TB
  INJ["bounded_agent_memory Inject\nBoundedMemoryFragment"] --> ANC["MemoryQuerySampleDto\n+ injected_anchors"]
  ANC --> MQ["telemetryRoot/memory-queries/<date>/"]
  WS[".SddIA/workspaces/<process>/<execution_id>/\ntextos de fase / handoff"] --> EVI["SessionEvidenceIndex\ntokens relativos"]
  CLOSE["materialize_telemetry_session_rollup"] --> EVI
  MQ --> AGG["aggregate_memory_samples_with_evidence"]
  EVI --> AGG
  AGG --> DTO["SessionMemoryUsageDto\ninjection_rate + useful_hit_rate"]
  DTO --> ENV["SessionRollupEnvelopeDto.memory_usage"]
  LED["ProcessExecutionTelemetryDto 1.1.0"] -.->|intactos| SKIP["sin campos memoria"]
```

Reglas de capas:

1. **`sddia-telemetry-rollup` types (puro):** DTO + índice de evidencia en memoria + cruce + agregación; **0** `std::fs`.
2. **`sddia-telemetry-rollup` adapters:** recolector FS de tokens desde workspaces (y solo paths relativos); canal `memory-queries/` sin cambio de layout.
3. **`execute-process`:** productor rellena `injected_anchors` en Inject; session-close construye índice + agrega.
4. **`sddia-io`:** ledger 1.1.0 **intacto**.
5. **Prohibido:** LLM scoring; `null` en `useful_hit_rate`; abs host; bump ledger; reabrir presupuesto/fases AUT-307; `docs/todos/`.

## 3. Contrato DTO (**AC-1** / **AC-2** / **L-INJECT** / **L-F64**)

### 3.1 `SessionMemoryUsageDto`

| Campo | Tipo | Semántica |
|-------|------|-----------|
| `injection_rate` | `f64` | `inject_count / query_attempts` si `query_attempts > 0`; else `0.0`. **Nuevo.** `#[serde(default)]` → rollups históricos sin el campo deserializan. |
| `useful_hit_rate` | `f64` | `useful_inject_count / query_attempts` si `query_attempts > 0`; else `0.0`. **Redefinido.** Sin cruce positivo → numerador 0 → `0.0`. **Nunca** `null`. |
| resto | sin cambio | tokens, duración, contadores, `contract_version_health` |

`SessionMemoryUsageDto::zeros()` inicializa **ambos** rates a `0.0`.

### 3.2 `InjectedAtomAnchorDto` (DOMAIN_BLIND)

```text
InjectedAtomAnchorDto {
  source_uri: String,              // obligatorio; relativo / memory:// / token opaco
  source_fingerprint: String,      // obligatorio; id opaco del átomo
  path_hint: Option<String>,       // omitir si no es path repo-relativo
}
```

- Derivado 1:1 de `BoundedMemoryFragment` en el productor (`source_uri`, `source_fingerprint`).
- `path_hint`: si `source_uri` normalizado (trim) coincide con prefijos `docs/`, `SddIA/`, `.SddIA/` **y** no es abs host → copiar como hint; si no → `None`.
- Rechazar / omitir anclas con abs host (`/`, `~/`, `X:\`) — **L-DA2**.

### 3.3 `MemoryQuerySampleDto` — extensión

```text
injected_anchors: Vec<InjectedAtomAnchorDto>  // #[serde(default)] → [] en históricos
```

- Solo rellenar en outcome `inject` (puede ser vacío si fragmentos sin provenance válida → fail-closed).
- `abstain` / error: vector vacío.
- Muestras históricas sin campo → `[]` → inject **no** cuenta como útil (**L-FAILCLOSED** / AC-4).

## 4. Cruce determinista (**L-DET** / **L-USEFUL** / **L-FAILCLOSED**)

### 4.1 `SessionEvidenceIndex` (puro)

```text
SessionEvidenceIndex {
  tokens: BTreeSet<String>,  // paths relativos, fingerprints, substrings citados
}
```

- Construcción FS (**adapter**, no types): para cada `execution_id` distinto presente en las muestras de la ventana, leer ficheros de texto bajo `.SddIA/workspaces/*/<execution_id>/` con extensiones `.md`, `.json`, `.ndjson`, `.txt` (skip binarios / dirs enormes: cap de bytes por fichero p.ej. 256 KiB).
- Extraer tokens con reglas fijas (0-LLM):
  1. Paths repo-relativos que matchean `^(docs|SddIA|\.SddIA)/[A-Za-z0-9._/-]+` (y variantes con backticks/comillas alrededor).
  2. Literales `atom-id:…` / fingerprints alfanuméricos con prefijo conocido si aparecen verbatim.
  3. Normalizar: trim; para paths, colapsar `./` inicial; **descartar** abs host.
- Si no hay `execution_id` en la muestra: esa muestra **no** recibe evidencia específica → cruce negativo (fail-closed) salvo que el índice global de la sesión (unión de todos los execution_id de la ventana) ya contenga el token — Dedalo fija: **usar unión de evidencias de todos los execution_id de las muestras de la ventana** como índice de sesión (un solo índice por `materialize`), de modo que tests puedan seedear un workspace concreto.

### 4.2 Predicado `anchor_crosses(anchor, evidence) -> bool`

Positivo **iff** (tras rechazar abs host en ambos lados):

1. `source_fingerprint` no vacío **y** (`evidence.tokens` contiene igualdad exacta **o** algún token contiene el fingerprint como substring con `fingerprint.len() >= 8`), **o**
2. `path_hint` (si `Some`) o `source_uri` path-like está en `evidence.tokens` por igualdad de path normalizado, **o** algún token path es prefijo/igual al hint (match path segment-aware: igualdad o `token == hint` o `token.starts_with(hint + "/")` o `hint.starts_with(token + "/")` solo si ambos son path-like).

Sin match → `false`.

### 4.3 Agregación

```text
useful_inject_count = #{ samples | outcome=="inject" && ∃ anchor ∈ injected_anchors: anchor_crosses(anchor, evidence) }
injection_rate      = inject_count / query_attempts   (0 si query_attempts==0)
useful_hit_rate     = useful_inject_count / query_attempts   (0 si query_attempts==0)
```

API:

```rust
pub fn aggregate_memory_samples_with_evidence(
    samples: &[MemoryQuerySampleDto],
    evidence: &SessionEvidenceIndex,
) -> SessionMemoryUsageDto;

/// Compat tests / empty evidence → fail-closed en utilidad.
pub fn aggregate_memory_samples(samples: &[MemoryQuerySampleDto]) -> SessionMemoryUsageDto {
    aggregate_memory_samples_with_evidence(samples, &SessionEvidenceIndex::empty())
}
```

Con evidencia vacía: todo inject sin cruce → `useful_hit_rate = 0.0` aunque `injection_rate = 1.0` (**AC-4**).

Actualizar test legado `aggregate_hit_rate_and_zeros`: con evidencia vacía, 1 inject + 2 abstain → `injection_rate ≈ 1/3`, `useful_hit_rate == 0.0` (rompía semántica anterior a propósito).

## 5. Productor y session-close

### 5.1 `bounded_agent_memory` (**L-EVIDENCE** / **L-DA2**)

En `record_bounded_query_and_sample` rama `Inject`:

- Mapear cada `BoundedMemoryFragment` → `InjectedAtomAnchorDto` (omitir si abs host).
- Rellenar `injected_anchors` en la muestra antes de `persist_query_sample`.
- Abstenciones: `injected_anchors: vec![]`.
- Tekton skip: sin muestra (sin cambio AUT-307).

### 5.2 `materialize_telemetry_session_rollup` (**L-ENVELOPE**)

1. Cargar muestras ventana (igual).
2. Construir `SessionEvidenceIndex` vía adapter FS (unión por execution_ids de muestras).
3. `aggregate_memory_samples_with_evidence(&samples, &evidence)`.
4. Asignar `memory_usage` (siempre `Some`, ceros si vacío).
5. Ledger / `report` sin cambio.

## 6. Criterios de aceptación (trazabilidad)

| ID | Criterio | Verificación Tekton |
|----|----------|---------------------|
| **AC-1** | `injection_rate = inject_count / query_attempts` (0 si no hay intentos); rollup histórico sin campo deserializa | `--lib` serde + fixture JSON sin `injection_rate` |
| **AC-2** | `useful_hit_rate` solo con cruce positivo; sin cruce → `0.0` (`f64`, sin `null`) | Oráculo agregador con evidencia seed |
| **AC-3** | Tests `--lib`: útil / ruido / abstención limpia distinguen las dos tasas | Tres fixtures en `memory_usage` tests |
| **AC-4** | Ningún rollup de prueba/oráculo con `useful_hit_rate: 1.0` sin cruce positivo | Caso 9/9 inject + evidencia vacía → useful `0.0`, injection `1.0`; session-close oráculo |
| **AC-5** | 0 abs host; `binary_count == crate_count`, stale/missing 0, `success: true` | Assert DA-2 en samples; `verify-compiled-capsules --json` |

### 6.1 Oráculos mecánicos `--lib` (mínimo)

| Caso | Muestras | Evidencia | Expect |
|------|----------|-----------|--------|
| Útil | 1 inject con anchor path `docs/features/aut-319-useful-hit-rate/spec.md` | token ese path | `injection_rate=1`, `useful_hit_rate=1` |
| Ruido | 1 inject con anchor path distinto | tokens de otro path / vacío | `injection_rate=1`, `useful_hit_rate=0` |
| Abstención limpia | 1 abstain | cualquiera | ambos rates `0`; `clean_abstention_count=1` |
| Histórico | JSON sin `injection_rate` ni `injected_anchors` | — | deserializa; agregación fail-closed |
| Wire | serialize useful | — | JSON number, **no** `null` |

### 6.2 Invariantes de cierre

- **KA-TOR-01** / **L-CAPSULE**.
- `execution.md` sin literales prohibidos de `clarify.md`.
- `validacion.md` mapa plano `AC-n: APTO`.
- 0 secretos; 0 ficheros nuevos `docs/todos/`; 0 abs host.

## 7. Touchpoints (mapa de forja)

| Path | Rol |
|------|-----|
| `SddIA/engine/sddia-telemetry-rollup/src/types/memory_usage.rs` | `injection_rate`; `InjectedAtomAnchorDto`; `SessionEvidenceIndex`; cruce; agregación; tests AC-1…4 |
| `SddIA/engine/sddia-telemetry-rollup/src/lib.rs` | Re-export nuevos símbolos públicos |
| `SddIA/engine/sddia-telemetry-rollup/src/adapters/session_evidence_fs.rs` (**nuevo**) + `mod.rs` | Colector FS de tokens de workspace |
| `SddIA/engine/execute-process/src/engine/bounded_agent_memory.rs` | Rellenar `injected_anchors` en Inject |
| `SddIA/engine/execute-process/src/engine/telemetry_reactive.rs` | Evidence + `aggregate_memory_samples_with_evidence`; actualizar oráculo `ac_session_memory_usage_block_present` |
| `SddIA/engine/sddia-telemetry-rollup/src/adapters/memory_queries_fs.rs` | Tests de muestra con anclas; **layout intacto** |
| `docs/features/aut-319-useful-hit-rate/{spec,plan,implementation,execution,validacion}.md` | Blueprint + forja + validación |

**Fuera:** bump `ProcessExecutionTelemetryDto` 1.1.0; reopen query/presupuesto AUT-307; MEM-02…04; slugs AUT-306; `docs/todos/`.

## 8. Fuera de alcance

- `null` en `useful_hit_rate` o romper contrato `f64`.
- Ensanchar/versionar ledger de ejecuciones más allá de 1.1.0.
- Reabrir diseño de consulta acotada (AUT-307) o mover métricas al ledger.
- Scoring LLM de utilidad.
- Selector genómico / schemas Sustrato B / poda; slugs QA AUT-306.
- Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos.

## 9. Remisiones

| Ítem | Destino |
|------|---------|
| Clarificaciones | `clarify.md` (L-*) |
| Objetivos | `objectives.md` (O-AUT-319, O1–O5, AC-1…5) |
| Semilla | refine `0da3f824-0616-42fa-a687-4734e3412507` / tracker **AUT-319** |
| Canal tracker | `.SddIA/state/tracker-outbound/AUT-319.jsonl` |
| Trazas | `docs/features/bounded-agent-memory-query/` (**AUT-307**); `docs/features/pbi-mem2-05-session-close-telemetry/` (**AUT-308**) |
| Norma | `features-documentation-pattern` |
