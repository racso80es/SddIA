---
feature_name: aut-310-desacoplo-lancedb-core
created: "2026-12-21"
updated: "2026-12-21"
process: feature
branch_name: feat/aut-310-desacoplo-lancedb-core
persist_ref: docs/features/aut-310-desacoplo-lancedb-core
pbi_ref: AUT-310
document_id: KAIZEN-AUT-310-LANCEDB-DECOUPLE
execution_id: "d375642d-5635-4ff1-9dbe-842a7b35813a"
refinement_execution_id: "f97e8d21-f40c-4b05-95a5-99e2eeb067f9"
norm_ref: features-documentation-pattern
status: requisitos-estabilizados
mayeuta_verdict: ok
laudo: aut-310-lancedb-decouple-core-trim-features
phase: Estabilización de Requisitos
agents: mayeuta
depends_on: []
baseline_sha: 8ef775ac
---

# Objetivos — aut-310-desacoplo-lancedb-core

## Misión

Desacoplar **`lancedb-memory-adapter`** y **`sddia-infrastructure-lancedb-atoms`** de la arista de crate **`sddia-core`**, consumiendo tipos de contrato wire desde **`sddia-core-memory` / `sddia-io`**, y recortar las **features default** de **`lancedb`** (más **`[profile.release]`** si procede sin degradar seguridad ni contratos) para abatir el coste termodinámico de rebuild release del satélite.

**Por qué:** el puerto cognitivo vive en `sddia-core` y el adaptador de átomos + satélite lo arrastran; tocar el kernel invalida fan-out de cápsulas y dispara rebuilds release ~20+ min (fricción observada en AUT-303/304; `accept-pr` p90 cerca de `PROVIDER_TIMEOUT`). Los repos evolution/thought/preferences ya están desacoplados; el residuo es atoms + satélite, con `lancedb = "=0.37.1"` a features completas y sin perfil release en el workspace.

## Punto objetivo

> **O-AUT-310:** Tras el corte, satélite y `lancedb_atoms_repo` no dependen de `sddia-core`; tocar el kernel no marca el satélite en `capsule_seal`/`runtime_recycle`; `lancedb_*_repo` usan `default-features = false` (host-local); **no** se rebuilda `lancedb-memory-adapter` al cambiar `sddia-core` (laudo 1-A + 2-B); semántica del contrato cognitivo intacta; cápsulas saneadas.

## Alcance

| Dentro | Fuera |
|--------|-------|
| Quitar dep `sddia-core` de satélite + `lancedb_atoms_repo` | Reabrir semántica MEM2-01 / contrato 1.1.0 |
| Wire compartido vía `sddia-core-memory` / `sddia-io` | Proyectores MEM2-03; query acotada MEM2-04 |
| `default-features = false` + features mínimas host-local en `lancedb_*_repo` | LanceDB remoto / object stores cloud |
| Evaluar `[profile.release]` sin degradar seguridad/contratos | MiniLM/ONNX; regenerar embeddings |
| Eliminar rebuild satélite al tocar `sddia-core` + hardening features; sin cold baseline `8ef775ac` (laudo 2-B) | Selector/status MEM-02/05; compactación M4; umbral >50% cold build |
| Invariante cápsulas post-forja (sin número mágico) | Materializar PBI en `docs/todos/` |

## Objetivos medibles

| ID | Objetivo | Criterio |
|----|----------|----------|
| **O1** | Arista `sddia-core` eliminada en satélite/átomos | AC-1 |
| **O2** | Fan-out seal/recycle sin inverso satélite | AC-2 |
| **O3** | Features LanceDB recortadas a host-local | AC-3 |
| **O4** | Satélite fuera del fan-out `sddia-core` + evidencia hardening | AC-4 |
| **O5** | Contrato cognitivo equivalente | AC-5 |
| **O6** | Cápsulas saneadas | AC-6 |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1** | `lancedb-memory-adapter` y `sddia-infrastructure-lancedb-atoms` no dependen del crate `sddia-core` (Cargo + grafo de build). |
| **AC-2** | Tocar `sddia-core` ya no marca `lancedb-memory-adapter` como dependiente inverso en `capsule_seal` / `runtime_recycle`. |
| **AC-3** | Crates `lancedb_*_repo` declaran `lancedb` con `default-features = false` y features mínimas host-local (sin object stores cloud no usados). |
| **AC-4** | Tras el corte, un cambio que invalida `sddia-core` **no** obliga rebuild de `lancedb-memory-adapter`; evidencia: `cargo tree` sin arista `sddia-core`, probe inverso `capsule_seal`/`runtime_recycle`, `lancedb 0.37.1` con `default = []` (0 crates cloud en `SddIA/Cargo.lock`), sin modificar `[profile.release]` en `SddIA/Cargo.toml` (laudo **1-A** + **2-B**). |
| **AC-5** | Semántica del contrato cognitivo (ops átomos / suite aplicable) permanece equivalente; sin regresión de handshake/upsert/query/delete. |
| **AC-6** | `binary_count` igual a `crate_count`, `stale_count` 0, `missing_count` 0, `success` true; prohibido fijar un conteo numérico de binarios. |

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Tracker | **AUT-310** (Linear; canal `.SddIA/state/tracker-outbound/AUT-310.jsonl`) |
| Semilla | Kaizen refinada (`refine-item` `f97e8d21-…`, verdict `refined`) |
| Baseline DoR | `8ef775ac` |
| Hueco vivo | Solo atoms + satélite arrastran `sddia-core`; evolution/thought/preferences ya desacoplados |
| Features | `lancedb = "=0.37.1"` sin `default-features = false` en los cuatro repos |
| Perfil | Workspace sin `[profile.release]` (solo `dev`) |
| Custodia relacionada | AUT-303 `validacion.md` global **APTO** (consumir, no reabrir) |
| Clarificaciones | `clarify.md` (laudos L-*; veredicto **ok**) |
| Continuidad | Dedalo: `spec.md` / `plan.md` |
| `execution_id` | `d375642d-5635-4ff1-9dbe-842a7b35813a` |

## No objetivos

- Reabrir el diseño semántico del puerto/adaptador átomo (MEM2-01) más allá de relocalizar wire.
- Proyectores nativo/dominio (MEM2-03) o consulta acotada de agentes (MEM2-04).
- Object stores cloud, LanceDB remoto, MiniLM/ONNX.
- Compactación/migración M4 sobre `evolution.lance`.
- Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos.

## Dependencias

- Crate ligero `sddia-core-memory` y `sddia-io` (superficie wire).
- Custodia consumible AUT-303 (contrato cognitivo APTO) — no bloqueante de semilla, sí ancla de no-regresión (**AC-5**).
- Norma `features-documentation-pattern`.
- Clarificaciones canónicas: `clarify.md`.

## Ley aplicada

- Norma `features-documentation-pattern` (un `.md` por fase + frontmatter)
- Proceso `feature`; Git exclusivamente vía `skill:git-manager`
- Jerarquía: Acción → Agente → Skill → Tools
- Tracker Linear: cierre documental sin fichero nuevo en `docs/todos/`
- Clarificaciones canónicas: `clarify.md`
