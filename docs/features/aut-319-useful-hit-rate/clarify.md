---
feature_name: aut-319-useful-hit-rate
created: "2026-12-21"
updated: "2026-12-21"
process: feature
purpose: Estabilización Mayeuta — separar injection_rate de useful_hit_rate real por cruce determinista de evidencia
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/aut-319-useful-hit-rate
persist_ref: docs/features/aut-319-useful-hit-rate
pbi_ref: AUT-319
execution_id: "e2adf332-a968-4713-a061-4b23ee6ec208"
refinement_execution_id: "0da3f824-0616-42fa-a687-4734e3412507"
norm_ref: features-documentation-pattern
mayeuta_verdict: ok
laudo: aut-319-useful-hit-rate-vs-injection-rate
open_decisions: 0
baseline_sha: b912b51b
depends_on: []
traces:
  - AUT-307
  - AUT-308
---

# Clarificación — aut-319-useful-hit-rate

Transcript Mayeuta (2026-12-21). Fase **Estabilización de Requisitos** del proceso `feature`.
Semilla refinada: Kaizen / tracker **AUT-319** (`refine-item` `0da3f824-0616-42fa-a687-4734e3412507`, verdict `refined`, `open_questions: []`).
Provider Linear: sin copia nueva bajo `docs/todos/`. Canal leído: `.SddIA/state/tracker-outbound/AUT-319.jsonl`.
Baseline DoR: `b912b51b` (workspace-init recreó rama `feat/aut-319-useful-hit-rate` desde `main`; anclaje reconfirmado en árbol vivo).
Trazas previas (no bloqueantes de forja): **AUT-307** (consulta acotada / productor de muestras) y **AUT-308** (bloque `memory_usage` en sobre de sesión) — ambas `validacion.md` global **APTO**.
Esta parada: `clarify.md` + `objectives.md`; diseño Dedalo después.

---

## D0 — Apertura formal

| Pregunta | Decisión |
|----------|----------|
| Proceso | `feature` |
| `feature_name` | `aut-319-useful-hit-rate` |
| Rama | `feat/aut-319-useful-hit-rate` |
| `persist_ref` | `docs/features/aut-319-useful-hit-rate` |
| Tracker | **AUT-319** (Linear; tipo Kaizen) |
| `execution_id` | `e2adf332-a968-4713-a061-4b23ee6ec208` |
| Refine previo | `0da3f824-0616-42fa-a687-4734e3412507` — DoR kaizen cerrado |
| `depends_on` | `[]` (semilla); trazas **AUT-307** / **AUT-308** ya APTO |
| Stop planning | esta parada: estabilización; Dedalo produce `spec.md` / `plan.md` |

**Toll:** un `persist_ref`, un PR.

---

## D1 — Estado actual (Filtro A, no narrativa)

| Hecho | Evidencia |
|-------|-----------|
| `SessionMemoryUsageDto` expone `useful_hit_rate: f64` junto a `query_attempts` / `inject_count` / abstenciones / `contract_version_health`; **no** existe campo `injection_rate` | `SddIA/engine/sddia-telemetry-rollup/src/types/memory_usage.rs` — struct `SessionMemoryUsageDto` |
| `aggregate_memory_samples` asigna `useful_hit_rate = inject_count / query_attempts` (o `0.0` si `query_attempts == 0`) sin cruce contra rutas/símbolos/artefactos de ejecución | mismo fichero — bloque de agregación tras el bucle de muestras |
| El test `aggregate_hit_rate_and_zeros` fija la semántica actual: 1 inject + 2 abstain → `useful_hit_rate ≈ 1/3` | `memory_usage.rs` — módulo `tests` |
| `MemoryQuerySampleDto` registra outcome (`inject`\|`abstain`), tokens, duración, handshake; **no** trae identificadores/paths de átomos inyectados ni anclas de evidencia de uso | `memory_usage.rs` — struct `MemoryQuerySampleDto` |
| Canal lateral FS: `telemetryRoot/memory-queries/<YYYY-MM-DD>/<sample_id>.json`; carga por ventana ISO | `adapters/memory_queries_fs.rs` |
| Cierre de sesión: `materialize_telemetry_session_rollup` carga muestras + `aggregate_memory_samples` y escribe `memory_usage` en el sobre diario | `execute-process/.../telemetry_reactive.rs` — `materialize_telemetry_session_rollup` |
| Productor de consulta acotada / muestras (ola previa) | **AUT-307** — `docs/features/bounded-agent-memory-query/validacion.md` global **APTO** |
| Sobre de sesión con bloque memoria (ola previa) | **AUT-308** — `docs/features/pbi-mem2-05-session-close-telemetry/validacion.md` global **APTO** |
| Fricción observada (ciclo `2026-12-Q`, 2026-12-21): `useful_hit_rate: 1.0` con `9/9` inyecciones y `0` abstenciones limpias — métrica de utilidad confundida con tasa bruta de inyección | Semilla `item.refined.md` (§ Laboratorio 8.1.1) |
| Canal tracker | `.SddIA/state/tracker-outbound/AUT-319.jsonl` (refine-item + lifecycle feature) |
| Semilla canónica | `.SddIA/workspaces/refine-item/0da3f824-0616-42fa-a687-4734e3412507/item.refined.md` |

---

## D2 — Fisuras / tentaciones (triadas)

| ID | Tentación | Clasificación | Resolución |
|----|-----------|---------------|------------|
| L-01 | Seguir llamando «útil» a `inject_count / query_attempts` | *Métrica falsa / Laboratorio §8.1.1* | **L-SPLIT** — ese cociente pasa a `injection_rate`; `useful_hit_rate` exige cruce positivo verificado. |
| L-02 | Introducir `null` en el wire de `useful_hit_rate` | *Rotura de contrato f64* | **L-F64** — `useful_hit_rate` permanece `f64`; sin evidencia de cruce positivo → `0.0` (no `null`). |
| L-03 | Asumir utilidad = 1.0 cuando todas las queries inyectan | *Sesgo de inyección* | **L-FAILCLOSED** — sin cruce positivo verificado, `useful_hit_rate = 0.0`. |
| L-04 | Calcular utilidad con LLM / scoring subjetivo | *No determinismo / termodinámica* | **L-DET** — cruce 0-LLM, determinista, reproducible en `--lib`. |
| L-05 | Ensanchar `ProcessExecutionTelemetryDto` 1.1.0 con campos de hit útil | *Romper AUT-308 / deny_unknown_fields* | **L-ENVELOPE** — cambios en `SessionMemoryUsageDto` / muestras / agregación del rollup; ledger de ejecuciones intacto. |
| L-06 | Omitir `injection_rate` y solo «arreglar» el nombre | *Pérdida de señal bruta* | **L-INJECT** — exponer `injection_rate` explícito; lectura antigua del rollup sigue deserializando (`serde` default). |
| L-07 | Fijar conteo mágico de binarios | *Oráculo frágil* | **L-CAPSULE** — `binary_count == crate_count`, stale/missing 0, `success: true`. |
| L-08 | Emitir rutas absolutas de host en muestras/payloads | *DA-2* | **L-DA2** — 0 abs host; relativos/tokens de cúmulo. |
| L-09 | Reabrir consulta acotada (AUT-307) o el sobre MEM2-05 más allá del cruce | *Acreción* | **L-SCOPE** — consumir canal de muestras + agregación; no reabrir presupuesto/fases ni mover métricas al ledger. |
| L-10 | Materializar PBI en `docs/todos/` | *Provider Linear* | **L-TRACKER** — `pbi_ref: AUT-319`; KM solo `agent:cumulo` / `Kaizen_Alert_Required`. |

---

## D3 — Decisiones estabilizadas

| ID | Decisión |
|----|----------|
| **L-MISSION** | Separar la tasa bruta de inyección de la tasa de utilidad real en el bloque `memory_usage` del rollup de sesión, midiendo utilidad solo cuando un cruce determinista verifica uso de evidencia de átomos inyectados. |
| **L-INJECT** | Añadir `injection_rate: f64` a `SessionMemoryUsageDto` = `inject_count / query_attempts` (0.0 si no hay intentos). Retrocompat de lectura: campo nuevo con default seguro al deserializar rollups históricos. |
| **L-USEFUL** | Redefinir `useful_hit_rate` como cociente sobre el **mismo denominador** `query_attempts`, contando solo intentos `inject` con **cruce positivo verificado** frente a ficheros/artefactos tocados o citados en la ejecución; si no hay cruce positivo → `0.0`. |
| **L-F64** | `useful_hit_rate` permanece `f64` en el wire; prohibido `null`. |
| **L-FAILCLOSED** | Prohibido reportar `useful_hit_rate: 1.0` (u otro valor > 0) sin cruce positivo verificado. |
| **L-DET** | Cruce 0-LLM, determinista; oráculo `--lib` distingue inyección útil / inyección no usada (ruido) / abstención limpia. |
| **L-EVIDENCE** | El agregador necesita anclas de átomos inyectados (ids/paths relativos u otras claves opacas) y evidencia de ejecución/citación; hoy `MemoryQuerySampleDto` no las trae — Dedalo elige extensión de muestra y/o join a evidencia ya persistida, sin inventar telemetría fuera del PBI. |
| **L-ENVELOPE** | Superficie: `memory_usage.rs` (+ tests), canal `memory-queries` / productor de muestras si hace falta enriquecer, y consumidores del sobre de sesión; **no** mutar `ProcessExecutionTelemetryDto` 1.1.0. |
| **L-SCOPE** | Fuera: reabrir presupuesto/fases AUT-307; mover métricas al ledger; selector/schemas/poda MEM-02…04; slugs QA AUT-306. |
| **L-CAPSULE** | Post-forja: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. |
| **L-DA2** | 0 rutas absolutas de host en muestras, payloads y evidencia de cruce. |
| **L-TRACKER** | Canal **AUT-319**; sin fichero nuevo en `docs/todos/`. |
| **L-GIT** | Git solo vía `skill:git-manager`. |
| **L-STOP** | Esta invocación cierra estabilización; handoff a Dedalo (`spec` / `plan`). |

---

## D4 — Criterios de aceptación (contrato de Done)

| ID | Criterio |
|----|----------|
| **AC-1** | `SessionMemoryUsageDto` expone `injection_rate` = `inject_count / query_attempts` (0.0 si `query_attempts == 0`) y un rollup histórico sin el campo sigue deserializando. |
| **AC-2** | `useful_hit_rate` solo cuenta inyecciones con cruce positivo verificado (mismo denominador `query_attempts`); sin cruce positivo → `0.0` (tipo `f64`, sin `null`). |
| **AC-3** | Tests `--lib` de `aggregate_memory_samples` (u oráculo equivalente) cubren: inyección útil, inyección no utilizada (ruido) y abstención limpia, distinguiendo empíricamente `injection_rate` de `useful_hit_rate`. |
| **AC-4** | Ningún rollup diario de prueba/oráculo reporta `useful_hit_rate: 1.0` sin cruce positivo verificado contra evidencia de ejecución. |
| **AC-5** | 0 rutas absolutas de host (DA-2); cierre de cápsulas: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` (sin conteo numérico fijo de binarios). |

Oráculos mecánicos (para Dedalo/plan, no implementación aquí): tests `--lib` del agregador + fixtures de cruce; assert de ausencia de `null` en wire `useful_hit_rate`; `verify-compiled-capsules` / KA-TOR-01; suite DCC cuando aplique.

---

## D5 — Preguntas abiertas

Ninguna. DoR kaizen ya cerrado en refine-item (`open_questions: []`); Filtro A confirma anclaje (fórmula actual = tasa de inyección; DTO sin `injection_rate`; muestras sin anclas de átomo; sobre de sesión agrega muestras). Forma exacta del schema de anclas en `MemoryQuerySampleDto`, fuente de evidencia de «tocado/citado» y algoritmo de matching los fija Dedalo respetando **L-USEFUL** / **L-DET** / **L-FAILCLOSED** / **L-EVIDENCE** / **L-ENVELOPE** / **L-DA2**.

---

## D6 — Handoff a Dedalo

Entradas: semilla `item.refined.md` (AUT-319), este `clarify.md`, `objectives.md`, `memory_usage.rs`, `memory_queries_fs.rs`, `telemetry_reactive.rs` (`materialize_telemetry_session_rollup`), productor de muestras AUT-307 (`bounded_agent_memory` / canal lateral), custodia AUT-308.

Restricciones no relajables: `injection_rate` explícito; `useful_hit_rate` solo con cruce positivo verificado; `f64` sin `null`; fail-closed a `0.0`; cruce 0-LLM; no ensanchar ledger de ejecuciones; 0 abs host; invariante cápsulas sin número mágico; sin KM desde Mayeuta/Tekton/Argos; sin materializar `docs/todos/`.

Continúa en `spec.md` / `plan.md`.

## Ley aplicada

- `features-documentation-pattern` (un `.md` por fase + frontmatter)
- `CONSTITUTION_CORE` — Triaje C/A/B; Verdad Objetiva
- Proceso `feature`; Git vía `skill:git-manager`
- Tracker Linear: sin materializar PBI en `docs/todos/`
