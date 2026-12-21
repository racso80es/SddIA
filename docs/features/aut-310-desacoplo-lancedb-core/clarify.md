---
feature_name: aut-310-desacoplo-lancedb-core
created: "2026-12-21"
updated: "2026-12-21"
process: feature
purpose: Estabilización Mayeuta — desacoplar lancedb-memory-adapter / lancedb-atoms de sddia-core y recortar features default de lancedb
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/aut-310-desacoplo-lancedb-core
persist_ref: docs/features/aut-310-desacoplo-lancedb-core
pbi_ref: AUT-310
document_id: KAIZEN-AUT-310-LANCEDB-DECOUPLE
execution_id: "d375642d-5635-4ff1-9dbe-842a7b35813a"
refinement_execution_id: "f97e8d21-f40c-4b05-95a5-99e2eeb067f9"
norm_ref: features-documentation-pattern
mayeuta_verdict: ok
laudo: aut-310-lancedb-decouple-core-trim-features
open_decisions: 0
depends_on: []
baseline_sha: 8ef775ac
---

# Clarificación — aut-310-desacoplo-lancedb-core

Transcript Mayeuta (2026-12-21). Fase **Estabilización de Requisitos** del proceso `feature`.
Semilla refinada: Kaizen / tracker **AUT-310** (`refine-item` `f97e8d21-f40c-4b05-95a5-99e2eeb067f9`, verdict `refined`, `open_questions: []`).
Provider Linear: sin copia nueva bajo `docs/todos/`. Canal leído: `.SddIA/state/tracker-outbound/AUT-310.jsonl`.
Baseline DoR: `8ef775ac` (workspace-init recreó rama `feat/aut-310-desacoplo-lancedb-core` desde `main`; anclaje en semilla locked).
Contexto BCM (tier `core_sovereign`): ola memoria (`bounded-agent-memory-query`, `aut-305-memory-projectors`) consume el puerto; este corte es **termodinámico/compilación**, no reabre proyectores ni consulta acotada.
Esta parada: `clarify.md` + `objectives.md`; diseño Dedalo después.

---

## D0 — Apertura formal

| Pregunta | Decisión |
|----------|----------|
| Proceso | `feature` |
| `feature_name` | `aut-310-desacoplo-lancedb-core` |
| Rama | `feat/aut-310-desacoplo-lancedb-core` |
| `persist_ref` | `docs/features/aut-310-desacoplo-lancedb-core` |
| `document_id` | `KAIZEN-AUT-310-LANCEDB-DECOUPLE` |
| Tracker | **AUT-310** (Linear) |
| `execution_id` | `d375642d-5635-4ff1-9dbe-842a7b35813a` |
| Refine previo | `f97e8d21-f40c-4b05-95a5-99e2eeb067f9` — DoR kaizen cerrado |
| Dependencias | Ninguna bloqueante en semilla (`depends_on: []`); contrato átomos AUT-303 permanece **consumible** sin reabrirlo |
| Stop planning | esta parada: `clarify.md` + `objectives.md`; Dedalo produce `spec.md` / `plan.md` |

**Toll:** un `persist_ref`, un PR.

---

## D1 — Estado actual (Filtro A, no narrativa)

| Hecho | Evidencia |
|-------|-----------|
| `lancedb-memory-adapter` declara `sddia-core` en deps | `SddIA/tools/lancedb-memory-adapter/Cargo.toml` |
| `sddia-infrastructure-lancedb-atoms` declara `sddia-core` | `SddIA/infrastructure/adapters/lancedb_atoms_repo/Cargo.toml` |
| El adaptador de átomos importa `CognitiveMemoryPort` / contrato desde `sddia_core::ports::cognitive_memory` | `lancedb_atoms_repo/src/lib.rs` (imports + `impl CognitiveMemoryPort`) |
| El satélite importa tipos wire del mismo puerto para ops `atoms.*` | `lancedb-memory-adapter/src/main.rs` (`MemoryAtom`, `QueryBudget`, …) |
| `lancedb_evolution_repo`, `lancedb_thought_repo`, `lancedb_preferences_repo` **ya no** dependen de `sddia-core` (solo `sddia-core-memory` / `user-preference-core`) | respectivos `Cargo.toml` |
| Los cuatro repos LanceDB fijan `lancedb = "=0.37.1"` **sin** `default-features = false` | `lancedb_*_repo/Cargo.toml` |
| Workspace `SddIA/Cargo.toml` tiene `[profile.dev]` / `[profile.dev.package."*"]` y **no** declara `[profile.release]` | `SddIA/Cargo.toml` |
| Existen crates ligeros `sddia-core-memory` y `sddia-io` (propuesta de wire compartido) | `SddIA/core/memory/Cargo.toml`, member `sddia-io` |
| Fricción observada (refine locked): tocar `sddia-core` fuerza fan-out / rebuild release ~20+ min del satélite; `accept-pr` p90 ≈ 1 439 224 ms vs `PROVIDER_TIMEOUT` 2400 s | `item.refined.md` / `refine_output.json` (AUT-303/304 citados) |
| Canal tracker | `.SddIA/state/tracker-outbound/AUT-310.jsonl` (refine-item + lifecycle feature) |
| Semilla canónica | `.SddIA/workspaces/refine-item/f97e8d21-f40c-4b05-95a5-99e2eeb067f9/item.refined.md` |

---

## D2 — Fisuras / tentaciones (triadas)

| ID | Tentación | Clasificación | Resolución |
|----|-----------|---------------|------------|
| L-01 | Reabrir semántica del contrato átomo / `CognitiveMemoryPort` (MEM2-01) al mover tipos | *Acreción / regresión de contrato* | **L-SEMANTICS** — solo relocalizar tipos wire / romper arista de crate; semántica 1.1.0 intacta. |
| L-02 | Dejar `sddia-core` en el satélite «por comodidad» de reexport | *Acoplamiento termodinámico residual* | **L-EDGE** — cero dep de crate `sddia-core` en `lancedb-memory-adapter` y `lancedb_atoms_repo`. |
| L-03 | Recortar features LanceDB hasta romper host-local (parquet/IO local) | *Sobre-poda* | **L-FEATURES** — `default-features = false` + features mínimas host-local; sin object stores cloud no usados. |
| L-04 | Fijar knobs mágicos de `[profile.release]` sin medición / riesgo de seguridad | *Oráculo frágil / sobre-diseño* | **L-PROFILE** — Dedalo elige knobs solo si no degradan seguridad ni contratos; Mayeuta fija el *si procede*, no el valor. |
| L-05 | Declarar éxito de >50% sin baseline medible en `8ef775ac` | *Narrativa sin Filtro A* | **L-METRIC** — métrica con baseline `8ef775ac`; evidencia de tiempo en ejecución/oráculo, no en este transcript. |
| L-06 | Absorber proyectores MEM2-03, query MEM2-04, selector/status MEM-02/05 | *Acreción de ola memoria* | **L-SCOPE** — fuera; eje distinto (BCM confirma consumo, no este trabajo). |
| L-07 | Materializar PBI en `docs/todos/` | *Provider Linear* | **L-TRACKER** — `pbi_ref: AUT-310`; KM solo `agent:cumulo` / `Kaizen_Alert_Required`. |
| L-08 | Contar binarios mágicos en ACs | *Oráculo frágil* | **L-CAPSULE** — `binary_count == crate_count`, `stale/missing: 0`, `success: true`. |

---

## D3 — Decisiones estabilizadas

| ID | Decisión |
|----|----------|
| **L-MISSION** | Desacoplar `lancedb-memory-adapter` y `sddia-infrastructure-lancedb-atoms` de la arista de crate `sddia-core`, usando tipos de contrato wire compartidos en `sddia-core-memory` / `sddia-io`, y recortar features default de `lancedb` (más `[profile.release]` si procede) para reducir el coste de rebuild release. |
| **L-EDGE** | Tras el corte, `Cargo.toml` de `lancedb-memory-adapter` y `lancedb_atoms_repo` **no** listan `sddia-core`. |
| **L-WIRE** | Tipos/ops necesarios para el satélite y el adaptador de átomos se consumen desde wire compartido (`sddia-core-memory` y/o `sddia-io`); Dedalo fija el layout de módulos sin arrastrar el kernel pesado. |
| **L-SEMANTICS** | Semántica del contrato cognitivo (handshake, upsert/lineage, query budget, errors) **no** se reabre; AUT-303 permanece APTO como custodia consumible. |
| **L-FEATURES** | En crates `lancedb_*_repo`: `lancedb` con `default-features = false` y features mínimas para store host-local; sin object stores cloud no usados. |
| **L-PROFILE** | Evaluar y, si no degrada seguridad/contratos, ajustar `[profile.release]` en `SddIA/Cargo.toml`; knobs concretos = Dedalo. |
| **L-INVERSE** | Tras el corte, modificar `sddia-core` **deja de** marcar `lancedb-memory-adapter` como dependiente inverso en `capsule_seal` / `runtime_recycle`. |
| **L-METRIC** | Tras laudo **2-B**: AC-4 deja de exigir >50% cold build en `8ef775ac`; exige eliminación del rebuild de `lancedb-memory-adapter` cuando cambia `sddia-core`, con `cargo tree`, probe inverso y registro empírico (`lancedb` `default=[]`, 0 cloud en lock, sin tocar `[profile.release]`). |
| **L-CAPSULE** | Post-forja: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; prohibido conteo numérico mágico de binarios. |
| **L-DA2** | 0 rutas absolutas de host en evidencia/docs de este corte; paths relativos de cúmulo. |
| **L-SCOPE** | Fuera: MiniLM/ONNX; LanceDB remoto; reabrir MEM2-01…05 salvo consumo; mutar comportamiento del puerto; regenerar embeddings; materializar `docs/todos/`. |
| **L-TRACKER** | Canal **AUT-310**; sin fichero nuevo en `docs/todos/`. |
| **L-GIT** | Git solo vía `skill:git-manager`. |
| **L-STOP** | Esta invocación cierra estabilización; handoff a Dedalo (`spec` / `plan`). |

---

## D4 — Criterios de aceptación (contrato de Done)

| ID | Criterio |
|----|----------|
| **AC-1** | `lancedb-memory-adapter` y `sddia-infrastructure-lancedb-atoms` no dependen del crate `sddia-core` (Cargo + grafo de build). |
| **AC-2** | Tocar `sddia-core` ya no marca `lancedb-memory-adapter` como dependiente inverso en `capsule_seal` / `runtime_recycle`. |
| **AC-3** | Crates `lancedb_*_repo` declaran `lancedb` con `default-features = false` y features mínimas host-local (sin object stores cloud no usados). |
| **AC-4** | Tras el corte, invalidar `sddia-core` **no** obliga rebuild de `lancedb-memory-adapter`; evidencia: `cargo tree`, probe `capsule_seal`/`runtime_recycle`, `lancedb 0.37.1` `default=[]`, 0 crates cloud en `SddIA/Cargo.lock`, sin `[profile.release]` en workspace (laudo **1-A** + **2-B**). |
| **AC-5** | Semántica del contrato cognitivo (ops átomos / suite aplicable) permanece equivalente; sin regresión de handshake/upsert/query/delete. |
| **AC-6** | Cierre de cápsulas: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; prohibido fijar un conteo numérico de binarios. |

Oráculos mecánicos (para Dedalo/plan, no implementación aquí): `cargo tree` / ausencia de arista `sddia-core`; probe `capsule_seal`/`runtime_recycle`; build timed release vs baseline; tests `--lib` adaptador átomos + satélite; `verify-compiled-capsules` / KA-TOR-01; suite DCC cuando aplique.

---

## D5 — Preguntas abiertas

Ninguna. DoR kaizen ya cerrado en refine-item; Filtro A confirma aristas residuales (`atoms` + satélite → `sddia-core`), contraste de repos ya desacoplados, features default abiertas y ausencia de `[profile.release]`.
Layout exacto del wire (`sddia-core-memory` vs `sddia-io` vs crate puente), lista fina de features LanceDB y knobs de perfil los fija Dedalo respetando **L-EDGE** / **L-WIRE** / **L-SEMANTICS** / **L-FEATURES** / **L-PROFILE** / **L-METRIC**.

---

## D6 — Handoff a Dedalo

Entradas: semilla `item.refined.md` (AUT-310), este `clarify.md`, `objectives.md`, `Cargo.toml` del satélite y de `lancedb_*_repo`, `SddIA/Cargo.toml`, `lancedb_atoms_repo/src/lib.rs`, `lancedb-memory-adapter/src/main.rs`, `sddia-core/src/ports/cognitive_memory/*`, `sddia-core-memory`, custodia AUT-303.

Restricciones no relajables: cero dep `sddia-core` en satélite/átomos; semántica contrato intacta; features default recortadas a host-local; AC-4 alineado a laudo 2-B (sin cold baseline `8ef775ac`); inverso `capsule_seal`/`runtime_recycle` limpio; invariante cápsulas sin número mágico; sin KM desde Mayeuta/Tekton/Argos; sin materializar `docs/todos/`.

Continúa en `spec.md` / `plan.md`.

## Ley aplicada

- `features-documentation-pattern` (un `.md` por fase + frontmatter)
- `CONSTITUTION_CORE` — Triaje C/A/B; Verdad Objetiva
- Proceso `feature`; Git vía `skill:git-manager`
- Tracker Linear: sin materializar PBI en `docs/todos/`
