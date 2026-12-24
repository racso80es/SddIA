---
feature_name: sddia-invoke
created: "2026-12-24"
updated: "2026-12-24"
process: feature
branch_name: feat/sddia-invoke
persist_ref: docs/features/sddia-invoke
pbi_ref: AUT-340
document_id: PBI-CORE-MOTOR-OLA1-SDDIA-INVOKE-BIN
execution_id: "99f6961d-999f-48a5-aa68-36d042d3ec28"
refinement_execution_id: "841f4a71-b48a-41c3-aad6-ffb0deccbc4f"
norm_ref: features-documentation-pattern
status: requisitos-estabilizados
mayeuta_verdict: ok
laudo: sddia-invoke-bin-sobre-aduana-sin-execute-process
phase: Estabilización de Requisitos
agents: mayeuta
depends_on:
  - AUT-339
---

# Objetivos — sddia-invoke

## Misión

Materializar el binario dedicado **`SddIA/engine/sddia-invoke`** como punto de entrada ligero y simétrico para la invocación directa de capacidades gobernadas (`--skill`, `--tool`, `--action`, `--nft`) sobre **`sddia-aduana`** y **`sddia-io`**, delegando resolución, carga `.env`, `KA-TOR-01`, Cerbero RBAC R2 y peaje a **`sddia_aduana::invoke_capability`**.

**Por qué:** AUT-338 extrajo el núcleo puro de Aduana y AUT-339 expuso la fachada tipada `invoke_capability(Skill|Tool|Action|Nft)` con gobernanza Cerbero/DI/peaje. Hoy la invocación directa de tool/action sigue dentro de `execute-process`, que arrastra dominio y satélites, y el CLI del orquestador no expone `--skill` ni `--nft`. Motor Ola 1 (3/4) añade el binario ligero sin reabrir la Aduana ni retirar aún el CLI del orquestador.

## Punto objetivo

> **O-INVOKE:** Existe el crate binario `SddIA/engine/sddia-invoke`, registrado en `default-members`, con path-deps de workspace solo hacia `sddia-aduana` y `sddia-io`; el CLI acepta `--skill|--tool|--action|--nft` (excluyentes), `--inputs`/`--inputs-file` y `--prefer-native`; toda gobernanza pasa por `invoke_capability`; `--nft` es NFT-ready sin SDK DLT; `sddia-io` permanece intacto; KA-TOR-01 y `capabilities-manifest` descubren el binario; 0 DA-2.

## Alcance

| Dentro | Fuera |
|--------|-------|
| Crate binario `SddIA/engine/sddia-invoke` (`Cargo.toml` + `src/main.rs`) | Path-dep hacia `execute-process` |
| Registro `engine/sddia-invoke` en `SddIA/Cargo.toml` `default-members` | Deps de dominio Software o satélites DLT/Linear/Telegram/Correo/Memoria |
| Path-deps workspace: `sddia-aduana` + `sddia-io`; auxiliares mínimos de parseo/serialización | Mutar árbol `SddIA/sddia-io` |
| CLI `--skill` / `--tool` / `--action` / `--nft` excluyentes + `--inputs` / `--inputs-file` + `--prefer-native` | Flags `--process`, `--forge`, ciclo async o CLI de orquestación |
| Delegación íntegra a `sddia_aduana::invoke_capability` | Reimplementar `.env`, KA-TOR, Cerbero o peaje en el binario |
| `--nft` NFT-ready: esquema/identidad + respuesta `capsule-json-io` | Cliente o SDK DLT/IOTA; minteo on-chain |
| Compilar y sellar `release` y `debug` | Retirar `--tool`/`--action` de `execute-process` (tajo 4/4) |
| Descubrimiento KA-TOR-01 y F4; 0 DA-2 | Reabrir AUT-338 / AUT-339 |
| Tests unitarios y de contrato CLI del crate nuevo | Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos |

## Objetivos medibles

| ID | Objetivo | Criterio |
|----|----------|----------|
| **O1** | Deps acotadas e `sddia-io` intacto | AC-1 |
| **O2** | Contrato CLI cubierto por tests | AC-2 |
| **O3** | Cápsulas compiladas coherentes incluyendo `sddia-invoke` | AC-3 |
| **O4** | Manifiesto F4 con `sddia-invoke` y 0 DA-2 | AC-4 |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1** | `SddIA/engine/sddia-invoke/Cargo.toml` depende únicamente de `sddia-aduana`, `sddia-io` y crates auxiliares mínimos de parseo/serialización; `git diff -- SddIA/sddia-io/` está vacío. |
| **AC-2** | Tests unitarios y de contrato CLI en `sddia-invoke` cubren `--skill`, `--tool`, `--action`, `--nft`, exclusión mutua de flags, `--inputs`/`--inputs-file` y `--prefer-native`. |
| **AC-3** | `SDDIA_ALLOW_STALE_RUNTIME=0 SddIA/target/release/sddia-qa verify-compiled-capsules --json` devuelve `success: true`, `binary_count == crate_count`, `missing_count: 0`, `stale_count: 0` incluyendo `sddia-invoke` (sin hardcodear recuento numérico). |
| **AC-4** | `SDDIA_ALLOW_STALE_RUNTIME=0 SddIA/target/release/sddia-qa capabilities-manifest --json` refleja `sddia-invoke` en el inventario de cápsulas compiladas y `0` DA-2 en todas sus salidas. |

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Tracker | **AUT-340** (Linear; canal `.SddIA/state/tracker-outbound/AUT-340.jsonl`) |
| Semilla | **PBI-CORE-MOTOR-OLA1-SDDIA-INVOKE-BIN** refinada (`refine-item` `841f4a71-…`, verdict `refined`) |
| Dependencia | **AUT-339** / Aduana DI-peaje-fachada — `validacion.md` global APTO |
| Cadena | **AUT-338** crate lib `sddia-aduana` — APTO |
| Hueco vivo | `SddIA/engine/sddia-invoke` ausente; `default-members` sin el crate; CLI orquestador sin `--skill`/`--nft` |
| Fachada | `sddia_aduana::{invoke_capability, CapabilityKind}` operativa para Skill/Tool/Action/Nft |
| Catálogo NFT | `SddIA/nfts` ausente; Dedalo cierra validación NFT-ready mínima en `spec.md` |
| Descubrimiento | `SCAN_ROOTS` de KA-TOR-01 y F4 ya incluye `SddIA/engine` |
| Baseline DoR | `12a1af3a` |
| Clarificaciones | `clarify.md` (laudos L-*; veredicto **ok**) |
| Continuidad | Dedalo: `spec.md` / `plan.md` |
| `execution_id` | `99f6961d-999f-48a5-aa68-36d042d3ec28` |

## No objetivos

- Reabrir el núcleo AUT-338 o la migración Cerbero/DI/peaje AUT-339.
- Convertir `sddia-invoke` en orquestador de procesos (`--process`, `--forge`, async).
- Acoplar SDK DLT/IOTA o minteo para `--nft`.
- Mutar `SddIA/sddia-io`.
- Retirar flags `--tool`/`--action` de `execute-process`.
- Forzar a `sddia-qa` a depender de `sddia-invoke` o de `sddia-aduana`.
- Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos.

## Dependencias

- **AUT-339** (PBI-CORE-MOTOR-OLA1-ADUANA-CERBERO-DI-PEAJE) — cerrada APTO; fachada `invoke_capability` y gobernanza en `sddia-aduana`.
- **AUT-338** — crate lib `sddia-aduana` materializado (prerrequisito de cadena).
- SSOT: `SddIA/Cargo.toml`, `SddIA/engine/sddia-aduana`, `execute-process/src/main.rs` (contraste), `verify_compiled_capsules.rs`, `capabilities_manifest.rs`, norma `capsule-json-io`.
- Norma `features-documentation-pattern`.
- Clarificaciones canónicas: `clarify.md`.

## Ley aplicada

- Norma `features-documentation-pattern` (un `.md` por fase + frontmatter)
- Proceso `feature`; Git exclusivamente vía `skill:git-manager`
- Jerarquía: Acción → Agente → Skill → Tools
- Tracker Linear: cierre documental sin fichero nuevo en `docs/todos/`
- Clarificaciones canónicas: `clarify.md`
