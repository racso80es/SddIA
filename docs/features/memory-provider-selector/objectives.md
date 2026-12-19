---
feature_name: memory-provider-selector
created: "2026-12-19"
updated: "2026-12-19"
process: feature
branch_name: feat/memory-provider-selector
persist_ref: docs/features/memory-provider-selector
pbi_ref: AUT-300
document_id: PBI-MEM-02
execution_id: "17eedbda-914f-4e89-9975-098d7a3d4ae9"
norm_ref: features-documentation-pattern
status: requisitos-estabilizados
mayeuta_verdict: ok
laudo: memory-provider-selector-man36-capability-di
phase: Estabilización de Requisitos
agents: mayeuta
depends_on:
  - AUT-298
---

# Objetivos — memory-provider-selector

## Misión

Introducir el **selector de proveedor de memoria** (`memory.provider` / `SDDIA_MEMORY_PROVIDER`) con precedencia **MAN-36** (entorno del SO → instancia → global) y **retirar el hardcode** `lancedb-memory-adapter` del runtime de `execute-process`, resolviendo el proveedor vía el puerto **PBI-MEM-01** (`CognitiveMemoryPort` / DI) y `capability_di.bindings`.

**Por qué:** tras AUT-298 el Shared Kernel ya expone el puerto ciego, pero los call-sites productivos de evolución, preferencias y Aiúa siguen invocando la cápsula LanceDB por literal. Sin selector con precedencia soberana, no hay cutover de proveedor ni override de despliegue sin tocar código.

## Punto objetivo

> **O-MEM-02:** Los tres call-sites productivos resuelven el tool/proveedor sin literales hardcodeados; `SDDIA_MEMORY_PROVIDER` pisa instancia y binding global; el default `tool:lancedb-memory-adapter` vive solo en `capability-bindings.md`; cápsulas saneadas y 0 DA-2.

## Alcance

| Dentro | Fuera |
|--------|-------|
| Resolución `memory.provider` / `SDDIA_MEMORY_PROVIDER` (precedencia MAN-36) | Schemas `memory.*` de publicación (`PBI-MEM-03`) |
| Retirada de hardcodes en `memory_evolution_ingest_core.rs`, `user_preference.rs`, `aiua_stimulus.rs` (fuera de tests de binding) | Poda de símbolos muertos (`PBI-MEM-04`) |
| Wiring al puerto `ports/cognitive_memory/` ya en main (`pub mod`, sin reexport glob) | Primitiva `memory-store-status` (`PBI-MEM-05`) |
| Lectura de default desde `capability_di.bindings` / `capability-bindings.md` | Convertir `sddia-core-memory` en adaptador LanceDB |
| Protocolo de build/seal si cambia `execute-process` (nota de plan) | Diff en `sddia-io` |
| Invariante cápsulas post-forja + 0 DA-2 | Reexport glob de `cognitive_memory` |

## Objetivos medibles

| ID | Objetivo | Criterio |
|----|----------|----------|
| **O1** | Superficie sin literales productivos | AC-1 |
| **O2** | Override SO sobre instancia/global | AC-2 |
| **O3** | Default solo en SSOT bindings | AC-3 |
| **O4** | Cápsulas + 0 DA-2 | AC-4 |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1** | Cero literales `lancedb-memory-adapter` en `memory_evolution_ingest_core.rs`, `user_preference.rs` y `aiua_stimulus.rs` fuera de tests de binding. |
| **AC-2** | `SDDIA_MEMORY_PROVIDER` pisa la configuración de instancia y el binding global. |
| **AC-3** | El default `tool:lancedb-memory-adapter` permanece solo en `capability-bindings.md`. |
| **AC-4** | `binary_count` igual a `crate_count`, `stale_count` 0, `missing_count` 0, `success` true; cero DA-2. |

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Tracker | **AUT-300** (Linear; canal `.SddIA/state/tracker-outbound/AUT-300.jsonl`) |
| Semilla | **PBI-MEM-02** |
| Dependencia | **AUT-298** / **PBI-MEM-01** cerrado (`validacion.md` APTO; módulo `cognitive_memory` en main) |
| Call-sites vivos | Literales productivos confirmados en los tres archivos del AC-1 |
| SSOT | Filas `memory:evolution-store` / `memory:pref-vector` / `memory:thought-graph` → `tool:lancedb-memory-adapter` |
| Clarificaciones | `clarify.md` (laudos L-*; veredicto **ok**) |
| Continuidad | Dedalo: `spec.md` / `plan.md` (incl. **L-BUILD** si toca `execute-process`) |
| `execution_id` | `17eedbda-914f-4e89-9975-098d7a3d4ae9` |

## Nota de implementación (plan Dedalo / Tekton)

Si `execute-process` cambia en la forja:

1. Compilar con `cargo build --release -p <crate>` **sin** bandera de workspace.
2. Si `sddia-qa` o `sw-cycle-persist-capsule` quedan stale: `--seal-capsules --inputs JSON` **antes** de `cargo test … --lib` y **antes** de `run-dcc-pre-pr-validation-suite.sh`.

## No objetivos

- Publicar schemas de memoria o poda ontológica (MEM-03/04).
- Primitiva de status de store (MEM-05).
- Mutar `sddia-io` o reexport glob del puerto.
- Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos.

## Dependencias

- **AUT-298** (PBI-MEM-01) — cerrada; prerequisito del puerto.
- Capacidad DI: `capability_di.bindings` → `SddIA/core/capability-bindings.md`.
- Precedencia MAN-36 (bóveda / entorno).
- Norma `features-documentation-pattern`.
- Clarificaciones canónicas: `clarify.md`.

## Ley aplicada

- Norma `features-documentation-pattern` (un `.md` por fase + frontmatter)
- Proceso `feature`; Git exclusivamente vía `skill:git-manager`
- Jerarquía: Acción → Agente → Skill → Tools
- Tracker Linear: cierre documental sin fichero nuevo en `docs/todos/`
- Clarificaciones canónicas: `clarify.md`
