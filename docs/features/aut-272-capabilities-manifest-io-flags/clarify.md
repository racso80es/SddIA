---
feature_name: aut-272-capabilities-manifest-io-flags
created: "2026-12-16"
updated: "2026-12-16"
process: feature
purpose: Estabilización de requisitos — enriquecer capabilities-manifest --json con cli_flags SSOT y processes[] de solo lectura
branch_name: feat/aut-272-capabilities-manifest-io-flags
persist_ref: docs/features/aut-272-capabilities-manifest-io-flags
document_id: AUT-272
tracker_ref: AUT-272
phase: mayeuta-stabilization
mayeuta_verdict: ok
norm_ref: features-documentation-pattern
agents: mayeuta
related:
  - AUT-257
  - SddIA/tools/sddia-qa/src/capabilities_manifest.rs
  - SddIA/tools/sddia-qa/src/main.rs
  - SddIA/process
  - SddIA/library/codexes/codex-software-engineering/process
execution_id: "d8744ca9-2a8d-4af7-be1a-cf7f71f49c89"
anchor_sha: "a6270838"
effort_est: M
---

# Clarificación — aut-272-capabilities-manifest-io-flags

Transcript Mayeuta (2026-12-16). Fase **Estabilización de Requisitos** del proceso `feature`.
Extiende el Manifiesto Declarativo de Capacidades v1 (AUT-257) para eliminar `PEGAMENTO_COGNITIVO` al descubrir flags CLI de `sddia-qa` e I/O de procesos soberanos antes de `./sddia-run.sh`.

## D0 — Semilla y evidencia en fuente

| Hecho | Laudo |
|-------|-------|
| Fricción | `collect_manifest` (L389–L425) emite `qa_commands[]` vía `identity` solo con metadatos (`uuid`/`slug`/`version`/`origin`/`mode`/`elf_rel: null`/`io_contracts: []`); **sin** flags CLI reales. |
| Ejemplos usage | `runtime-proofs-status` documenta `--tracker-ref`/`--commit`/`--branch`; `telemetry-rollup` documenta `--date`/`--tracker-ref`/`--since`/`--until` en `main.rs` — no aparecen en el JSON. |
| Hueco procesos | El manifiesto **carece** de `processes[]` con `name`/`contract`/`inputs[]`/`outputs[]`/`rel` de procesos soberanos. |
| Fuentes proceso | Frontmatters canónicos bajo `SddIA/process` y `SddIA/library/codexes/codex-software-engineering/process` (al menos `refine-item`, `feature`, `bug-fix`, `delivery-close-cycle`, `accept-pr`). |
| Antecedente | AUT-257 introdujo `capabilities-manifest --json` (solo lectura, DA-2, `DOMAIN_BLIND`). |
| Talla | **M** (Aduana de Forja Compleja: amplía contrato JSON preservando claves existentes). |
| Ancla | SHA `a6270838`. |
| `execution_id` | `d8744ca9-2a8d-4af7-be1a-cf7f71f49c89` |
| Rama | `feat/aut-272-capabilities-manifest-io-flags` |

## D1 — Matriz fricción × alcance estabilizado

| Afirmación (semilla) | Laudo |
|----------------------|-------|
| `qa_commands[]` sin flags CLI reales | **L-FLAGS** / **L-SSOT** |
| Sin sección `processes[]` de solo lectura | **L-PROC** / **L-RO** |
| Retrocompatibilidad del contrato JSON | **L-COMPAT** / **L-KEYS** |
| 0 rutas absolutas de host (DA-2) | **L-DA2** |
| Paridad tests con `qa_command_slugs()` y procesos mínimos | **L-TEST** |
| Métrica: 0 lecturas manuales de código/frontmatter pre-invocación | **L-METRIC** |

## D2 — Laudos (qué / por qué; sin diseño ejecutable)

| ID | Laudo |
|----|-------|
| **L-EXT** | Extender de forma retrocompatible `collect_manifest` en `SddIA/tools/sddia-qa/src/capabilities_manifest.rs` (tramo L389–L425 y camino adyacente necesario). No sustituir el subcomando ni romper el contrato v1 existente. |
| **L-FLAGS** | Cada entrada de `qa_commands[]` incorpora `cli_flags` estructurados (nombre, opcionalidad/arity y forma estable acordada por Dedalo) derivados de una tabla SSOT sincronizada con usage/dispatch de `SddIA/tools/sddia-qa/src/main.rs` y parsers de subcomandos. |
| **L-SSOT** | La tabla SSOT de flags es la única fuente para el manifiesto; debe permanecer alineada con `qa_command_slugs()` (misma cobertura de slugs). Agentes no leen el binario ni `main.rs` para descubrir flags. |
| **L-EXAMPLES** | `runtime-proofs-status` expone al menos `--tracker-ref`, `--commit`, `--branch` (y `--json` si aplica); `telemetry-rollup` expone al menos `--date`, `--tracker-ref`, `--since`, `--until` (y `--json`). |
| **L-PROC** | Añadir sección `processes[]` generada en **solo lectura** desde frontmatters canónicos de `SddIA/process` y `SddIA/library/codexes/codex-software-engineering/process`. |
| **L-PROC-SHAPE** | Por proceso: `name`, `contract`, `inputs[]`, `outputs[]`, `rel` (ruta relativa al repo; nunca abs host). |
| **L-PROC-MIN** | `processes[]` no vacío y cubre al menos: `refine-item`, `feature`, `bug-fix`, `delivery-close-cycle`, `accept-pr`. |
| **L-COMPAT** | Preservar claves existentes del manifiesto: `schema_version`, `compiled_capsules`, `qa_commands` (campos de identidad actuales), `contracts`, `dynamic_asset`. Ampliar solo de forma aditiva. |
| **L-KEYS** | En cada ítem de `qa_commands[]` se conservan `uuid`/`slug`/`version`/`origin`/`mode`/`io_contracts` (y `elf_rel` según contrato vigente); `cli_flags` es aditivo. |
| **L-DA2** | **0** rutas absolutas de host en JSON emitido ni en artefactos de diseño (DA-2); solo tokens/basenames/relativos. |
| **L-RO** | Operación estrictamente solo lectura respecto a Git/disco de producto al emitir el manifiesto; no muta procesos ni índices. |
| **L-TEST** | Tests unitarios de paridad: (1) 0 rutas absolutas DA-2; (2) `processes[]` cubre el mínimo soberano; (3) `cli_flags` sincronizado con `qa_command_slugs()` (todo slug tiene entrada de flags; sin slugs huérfanos en la SSOT). |
| **L-METRIC** | Criterio de mejora: reducción a **0** lecturas manuales de código/frontmatter para descubrir flags de `sddia-qa` o `inputs`/`outputs` de procesos antes de invocar `./sddia-run.sh`. |
| **L-INV** | Invocación APTO: `SDDIA_ALLOW_STALE_RUNTIME=0 <sddia_qa_release> capabilities-manifest --json` → `rc=0`, payload válido. |
| **L-SIZE** | Talla **M** bajo Aduana de Forja Compleja (amplía contrato JSON sin romper consumidores). |
| **L-ANCHOR** | Evidencia locked: `capabilities_manifest.rs`, `main.rs`, L389·L425, SHA `a6270838`, `PEGAMENTO_COGNITIVO`, procesos soberanos listados, `cli_flags`, `collect_manifest`, `qa_command_slugs`. |
| **L-DOC** | Artefactos bajo `persist_ref` con norma `features-documentation-pattern` (un `.md` por fase + frontmatter). |
| **L-GIT** | Git solo vía `skill:git-manager`. |
| **L-TRACKER** | Sin semillas Kaizen bajo `docs/todos/` (jurisdicción Cumulo / `Kaizen_Alert_Required`). |
| **L-NON-GOALS** | Fuera de alcance: mutar frontmatters de procesos; cambiar dispatch/parsers de `main.rs` salvo sincronización documental SSOT; acoplar proveedor IDE/NFT; materializar `plan.md`/`tasks.md` en esta fase. |

## Fuera de alcance

- Reescritura no aditiva del contrato JSON v1 / ruptura de consumidores AUT-257.
- Ejecución o mutación de procesos soberanos al generar el manifiesto.
- Sustitución de `./sddia-run.sh` o del Guardrail de Densidad de Prompt fuera de esta fricción.
- Semillas Kaizen bajo `docs/todos/`.
- Edición de `_agent_handoff.md` (gestión automática del runtime).
- `plan.md` / `tasks.md` (relevo Dedalo).

## AC (resumen)

| ID | Criterio |
|----|----------|
| CA-1 | `capabilities-manifest --json` → `rc=0`; payload con `cli_flags` poblados para entradas de `qa_commands[]` / cobertura `qa_command_slugs()`. |
| CA-2 | `processes[]` no vacío; incluye al menos `refine-item`, `feature`, `bug-fix`, `delivery-close-cycle`, `accept-pr` con `name`/`contract`/`inputs`/`outputs`/`rel`. |
| CA-3 | **0** rutas absolutas DA-2 en el JSON. |
| CA-4 | Regresión cero en claves existentes (`uuid`/`slug`/`version`/`origin`/`mode`/`io_contracts` y secciones v1). |
| CA-5 | Tests de paridad (DA-2, procesos mínimos, sync `cli_flags` ↔ `qa_command_slugs()`). |

## Evidencia locked (sin erosión)

`SddIA/library/codexes/codex-software-engineering/process` · `SddIA/process` · `SddIA/tools/sddia-qa/src/capabilities_manifest.rs` · `SddIA/tools/sddia-qa/src/main.rs` · L389 · L425 · `a6270838` · `M` · `PEGAMENTO_COGNITIVO` · `accept-pr` · `bug-fix` · `cli_flags` · `collect_manifest` · `contract` · `delivery-close-cycle` · `feature` · `inputs` · `mode` · `name` · `origin` · `outputs` · `qa_command_slugs` · `refine-item` · `rel` · `runtime-proofs-status` · `sddia-qa` · `slug` · `telemetry-rollup` · `uuid` · `version`
