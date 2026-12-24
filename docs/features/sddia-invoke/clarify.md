---
feature_name: sddia-invoke
created: "2026-12-24"
updated: "2026-12-24"
process: feature
purpose: Estabilización Mayeuta — PBI Motor Ola 1 (3/4) crear binario SddIA/engine/sddia-invoke (--skill|--tool|--action|--nft) sobre sddia-aduana
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/sddia-invoke
persist_ref: docs/features/sddia-invoke
pbi_ref: AUT-340
document_id: PBI-CORE-MOTOR-OLA1-SDDIA-INVOKE-BIN
execution_id: "99f6961d-999f-48a5-aa68-36d042d3ec28"
refinement_execution_id: "841f4a71-b48a-41c3-aad6-ffb0deccbc4f"
norm_ref: features-documentation-pattern
mayeuta_verdict: ok
laudo: sddia-invoke-bin-sobre-aduana-sin-execute-process
open_decisions: 0
depends_on:
  - AUT-339
---

# Clarificación — sddia-invoke

Transcript Mayeuta (2026-12-24). Fase **Estabilización de Requisitos** del proceso `feature`.
Semilla refinada: **PBI-CORE-MOTOR-OLA1-SDDIA-INVOKE-BIN** / tracker **AUT-340** (`refine-item` `841f4a71-b48a-41c3-aad6-ffb0deccbc4f`, verdict `refined`, `open_questions: []`).
Dependencia cerrada: **AUT-339** / **PBI-CORE-MOTOR-OLA1-ADUANA-CERBERO-DI-PEAJE** (`docs/refactors/aut-339-sddia-aduana-di-migration/validacion.md` global **APTO**; canal `.SddIA/state/tracker-outbound/AUT-339.jsonl` con `accept-pr`).
Provider Linear: sin copia nueva bajo `docs/todos/`. Canal leído: `.SddIA/state/tracker-outbound/AUT-340.jsonl` (refine-item 2026-12-24T17:38Z + feature 17:41Z).
Baseline DoR locked: `12a1af3a`. workspace-init recreó rama `feat/sddia-invoke` desde `main`; porcelain MCP: `?? docs/features/sddia-invoke/`.
Esta parada: `clarify.md` + `objectives.md`; diseño Dedalo después.
No hubo diálogo interactivo con el Vértice: la estabilización consume semilla, PBI refinado y evidencia de código.

---

## D0 — Apertura formal

| Pregunta | Decisión |
|----------|----------|
| Proceso | `feature` |
| `feature_name` | `sddia-invoke` |
| Rama | `feat/sddia-invoke` |
| `persist_ref` | `docs/features/sddia-invoke` |
| `document_id` | `PBI-CORE-MOTOR-OLA1-SDDIA-INVOKE-BIN` |
| Tracker | **AUT-340** (Linear) |
| `execution_id` | `99f6961d-999f-48a5-aa68-36d042d3ec28` |
| Refine previo | `841f4a71-b48a-41c3-aad6-ffb0deccbc4f` — DoR feature cerrado |
| Dependencia | **AUT-339** (fachada `invoke_capability` y gobernanza Cerbero/DI/peaje en `sddia-aduana`) — APTO |
| Stop planning | esta parada: estabilización; Dedalo produce `spec.md` / `plan.md` |

**Peaje:** un `persist_ref`, un PR.

---

## D1 — Estado actual (Filtro A, no narrativa)

| Hecho | Evidencia |
|-------|-----------|
| Proceso `feature` reparte fases: estabilización → `agent:mayeuta` (`clarify.md`/`objectives.md`); diseño → `agent:dedalo` (consume cuerpo de `objectives.md` como `refined_requirements`); ejecución → `agent:tekton`; verificación → `agent:argos` | `SddIA/library/codexes/codex-software-engineering/process/feature.md` |
| Semilla persistida | `docs/features/sddia-invoke/objectives.md` llegó mínima (YAML del PBI en Misión; alcance = inicialización de laboratorio) |
| PBI refinado | `.SddIA/workspaces/refine-item/841f4a71-b48a-41c3-aad6-ffb0deccbc4f/item.refined.md` (`refinement: refined`, `refined_by: mayeuta`) |
| `SddIA/engine` hoy | crates: `execute-process`, `sddia-aduana`, `sddia-process-guard`, `sddia-telemetry-rollup`. Directorio `SddIA/engine/sddia-invoke` **ausente** (`fs_list` error ENOENT) |
| Workspace Cargo | `members` ya cubre `engine/*`. `default-members` incluye `engine/execute-process` y `engine/sddia-aduana`; **no** incluye `engine/sddia-invoke` | 
| CLI actual del orquestador | `execute-process/src/main.rs`: `--process`, `--tool`, `--action`, `--forge`, `--prefer-native`, `--inputs`, `--inputs-file`. Flags `--skill` y `--nft` **ausentes** |
| Fachada AUT-339 | `sddia-aduana/src/lib.rs` reexporta `invoke_capability`, `CapabilityKind::{Skill,Tool,Action,Nft}`, `InvokeCapabilityRequest`, `InvokeCapabilityResult`. Implementación en `engine/invoke_capability.rs`: carga `.env`, Cerbero DI/RBAC, `execution_guard`, peaje `thermodynamic`. Tests `--lib` cubren los cuatro kinds |
| Resolución NFT en fachada | `CapabilityKind::Nft` busca genoma `SddIA/nfts/{name}.md` y cápsula compilada por slug. Directorio `SddIA/nfts` **ausente** hoy |
| `sddia-aduana` deps | path `sddia-process-guard` + `sddia-io` + auxiliares crates.io; **0** dep hacia `execute-process` |
| `execute-process` deps | path-dep `sddia-aduana` + dominio/satélites (tracker, memoria, EDA, etc.) |
| KA-TOR-01 | `verify_compiled_capsules.rs` `SCAN_ROOTS` incluye `"SddIA/engine"`; descubre crates con `Cargo.toml` + `src/main.rs` |
| F4 manifiesto | `capabilities_manifest.rs` `SCAN_ROOTS` incluye `"SddIA/engine"` L18; `dynamic_asset.nft_ready: true` y `dlt_agnostic: true`; gate DA-2 vía `json_has_absolute_host_paths` |
| Contrato I/O | norma `SddIA/norms/capsule-json-io.md` — envelope JSON v2; orquestador consume `sddia-io::read_capsule_json_from_args` |
| `sddia-io` | crate presente (`Cargo.toml` + `src`); este PBI exige diff vacío |
| AUT-338 | crate lib `sddia-aduana` materializado; `validacion.md` global APTO |
| AUT-339 | gobernanza + fachada materializadas; `validacion.md` global APTO |
| Git (git-manager / MCP) | rama `feat/sddia-invoke`; porcelain `?? docs/features/sddia-invoke/` |

---

## D2 — Fisuras / tentaciones (triadas)

| ID | Tentación | Clasificación | Resolución |
|----|-----------|---------------|------------|
| L-01 | Reimplementar resolución, `.env`, KA-TOR, Cerbero o peaje dentro del binario nuevo | *Duplicar Aduana* | **L-FACADE** — toda la gobernanza se delega a `sddia_aduana::invoke_capability`. |
| L-02 | Declarar path-dep hacia `execute-process` «para reutilizar el parser CLI» | *Arrastrar orquestador* | **L-DEPS** — `0` deps hacia `execute-process`; workspace solo `sddia-aduana` + `sddia-io`; auxiliares mínimos de parseo/serialización. |
| L-03 | Meter `--process`, `--forge` o ciclo de vida async en el binario ligero | *Acreción de orquestador* | **L-CLI** — CLI de `sddia-invoke` = `--skill` / `--tool` / `--action` / `--nft` (excluyentes) + `--inputs` / `--inputs-file` + `--prefer-native`. |
| L-04 | Acoplar SDK DLT/IOTA o cliente de minteo para `--nft` | *Satélite DLT* | **L-NFT** — `--nft` expone contrato NFT-ready: validación de esquema/identidad y respuesta determinista `capsule-json-io`. |
| L-05 | Mutar `SddIA/sddia-io` para el nuevo CLI | *Contrato I/O* | **L-IO** — `git diff -- SddIA/sddia-io/` vacío; el crate se consume. |
| L-06 | Retirar `--tool`/`--action` de `execute-process` en este tajo | *Tajo 4/4* | **L-ORCH-KEEP** — el orquestador conserva su CLI; este PBI añade el binario simétrico. |
| L-07 | Fijar conteo mágico de binarios en ACs/docs | *Oráculo frágil* | **L-CAPSULE** — `binary_count == crate_count`, `stale/missing: 0`, `success: true`, incluyendo `sddia-invoke`. |
| L-08 | Emitir rutas absolutas de host en JSON de gates | *DA-2* | **L-DA2** — 0 abs host en salidas de `capabilities-manifest`. |
| L-09 | Reabrir AUT-338/AUT-339 o el tajo 4/4 | *Acreción de ola* | **L-OLA** — alcance = Motor Ola 1 **(3/4)** únicamente. |
| L-10 | Materializar PBI en `docs/todos/` | *Provider Linear* | **L-TRACKER** — `pbi_ref: AUT-340`; KM solo `agent:cumulo` / `Kaizen_Alert_Required`. |
| L-11 | Omitir registro en `default-members` confiando solo en `engine/*` | *Descubrimiento de build* | **L-WS** — registrar `engine/sddia-invoke` en `default-members`. |

---

## D3 — Decisiones estabilizadas

| ID | Decisión |
|----|----------|
| **L-MISSION** | Materializar el binario dedicado `SddIA/engine/sddia-invoke` como punto de entrada ligero y simétrico para invocación directa de capacidades gobernadas (`--skill`, `--tool`, `--action`, `--nft`) sobre `sddia-aduana` y `sddia-io`. |
| **L-OLA** | Alcance = Motor Ola 1 **(3/4)**. Los tajos 1/4 (AUT-338), 2/4 (AUT-339) quedan consumidos. El tajo 4/4 queda fuera. |
| **L-CRATE** | Crear crate binario `SddIA/engine/sddia-invoke` (`Cargo.toml` + `src/main.rs`) y registrarlo en `SddIA/Cargo.toml` `default-members` (**L-WS**). `members` ya cubre `engine/*`. |
| **L-DEPS** | Path-deps de workspace: exclusivamente `sddia-aduana` y `sddia-io`. `0` deps hacia `execute-process`. `0` deps de dominio Software o satélites DLT/Linear/Telegram/Correo/Memoria. Auxiliares mínimos de parseo/serialización (crates.io) quedan autorizados por el AC del PBI. |
| **L-IO** | Consumir `sddia-io` sin mutar su árbol (`git diff -- SddIA/sddia-io/` vacío). |
| **L-CLI** | Interfaz CLI simétrica: `--skill <slug>`, `--tool <slug>`, `--action <slug>`, `--nft <slug>` mutuamente excluyentes; `--inputs <json>` / `--inputs-file <path>`; `--prefer-native`. |
| **L-FACADE** | Resolución, carga `.env`, verificación `KA-TOR-01`, Cerbero RBAC R2 y peaje se delegan íntegramente a `sddia_aduana::invoke_capability` con el `CapabilityKind` correspondiente. Mayeuta no diseña el parseo ni el mapeo de flags a `InvokeCapabilityRequest`. |
| **L-NFT** | `--nft <slug>` expone contrato validado NFT-ready: validación de esquema/identidad y respuesta determinista `capsule-json-io`. Sin cliente ni SDK DLT/IOTA. Dedalo cierra en `spec.md` el mínimo de validación dado que `SddIA/nfts` está ausente hoy; el AC de tests CLI cubre `--nft`. |
| **L-ORCH-KEEP** | `execute-process` conserva `--process`/`--tool`/`--action`/`--forge` y el resto de su CLI. Este PBI no retira flags del orquestador. |
| **L-SEAL** | Compilar y sellar el binario en perfiles `release` y `debug`. Descubrimiento automático vía KA-TOR-01 y F4 porque `SCAN_ROOTS` ya incluye `SddIA/engine`. |
| **L-CAPSULE** | Post-forja: `SDDIA_ALLOW_STALE_RUNTIME=0 … verify-compiled-capsules --json` → `success: true`, `binary_count == crate_count`, `missing_count: 0`, `stale_count: 0`, incluyendo `sddia-invoke`. Prohibido hardcodear recuento numérico. |
| **L-MANIFEST** | `capabilities-manifest --json` refleja `sddia-invoke` en el inventario de cápsulas compiladas y `0` DA-2 en todas sus salidas. |
| **L-TESTS** | Tests unitarios y de contrato CLI en `sddia-invoke` cubren `--skill`, `--tool`, `--action`, `--nft`, exclusión mutua de flags, `--inputs`/`--inputs-file` y `--prefer-native`. |
| **L-DEP** | Bloqueante: **AUT-339** APTO. Cadena AUT-338 también APTO. |
| **L-DA2** | 0 rutas absolutas de host en salidas de manifiesto / evidencia de gates. |
| **L-TRACKER** | Canal **AUT-340**; sin fichero nuevo en `docs/todos/`. |
| **L-GIT** | Git solo vía `skill:git-manager`. |
| **L-STOP** | Esta invocación cierra estabilización; handoff a Dedalo (`spec` / `plan`). |

---

## D4 — Criterios de aceptación (contrato de Done)

| ID | Criterio |
|----|----------|
| **AC-1** | `SddIA/engine/sddia-invoke/Cargo.toml` depende únicamente de `sddia-aduana`, `sddia-io` y crates auxiliares mínimos de parseo/serialización; `git diff -- SddIA/sddia-io/` está vacío. |
| **AC-2** | Tests unitarios y de contrato CLI en `sddia-invoke` cubren `--skill`, `--tool`, `--action`, `--nft`, exclusión mutua de flags, `--inputs`/`--inputs-file` y `--prefer-native`. |
| **AC-3** | `SDDIA_ALLOW_STALE_RUNTIME=0 SddIA/target/release/sddia-qa verify-compiled-capsules --json` devuelve `success: true`, `binary_count == crate_count`, `missing_count: 0`, `stale_count: 0` incluyendo `sddia-invoke` (sin hardcodear recuento numérico). |
| **AC-4** | `SDDIA_ALLOW_STALE_RUNTIME=0 SddIA/target/release/sddia-qa capabilities-manifest --json` refleja `sddia-invoke` en el inventario de cápsulas compiladas y `0` DA-2 en todas sus salidas. |

Oráculos mecánicos (para Dedalo/plan, no implementación aquí): lectura de `Cargo.toml` del crate + `git diff -- SddIA/sddia-io/`; `cargo test -p sddia-invoke` (unitarios + contrato CLI); gates `verify-compiled-capsules` y `capabilities-manifest` con `SDDIA_ALLOW_STALE_RUNTIME=0`. Norma `features-documentation-pattern`: cada AC declara oráculo ejecutable; captura en rojo (`oracle-red.log`) antes de cambios productivos en Ola 1 de forja.

---

## D5 — Preguntas abiertas

Ninguna. DoR feature ya cerrado en refine-item (`open_questions: []`). Filtro A confirma: crate `sddia-invoke` ausente; fachada `invoke_capability` presente con los cuatro kinds; CLI del orquestador sin `--skill`/`--nft`; AUT-339 APTO; `SCAN_ROOTS` ya cubre `SddIA/engine`; `default-members` aún no lista el crate nuevo; `SddIA/nfts` ausente.

Puntos que Dedalo fija en `spec.md` sin reabrir alcance: forma del parser CLI; mapeo `--prefer-native` → `InvokeCapabilityRequest` (`prefer_wasm`); precedencia `--inputs` / `--inputs-file` / stdin vía `sddia-io`; envelope de salida (cuerpo de cápsula vs `OrchestratorEnvelope`); validación NFT-ready mínima con catálogo `SddIA/nfts` ausente; tests CLI con dobles o TempDir. Restricciones no relajables: **L-DEPS** / **L-FACADE** / **L-CLI** / **L-NFT** / **L-IO** / **L-ORCH-KEEP** / **L-CAPSULE** / **L-DA2**.

---

## D6 — Handoff a Dedalo

Entradas: semilla `item.refined.md` (PBI-CORE-MOTOR-OLA1-SDDIA-INVOKE-BIN), este `clarify.md`, `objectives.md`, `process/feature.md`, `SddIA/Cargo.toml`, `SddIA/engine/` (sin `sddia-invoke`), `sddia-aduana/src/lib.rs` + `engine/invoke_capability.rs`, `execute-process/src/main.rs` (contraste CLI), `verify_compiled_capsules.rs`, `capabilities_manifest.rs`, norma `capsule-json-io.md`, custodias AUT-338 / AUT-339.

Restricciones no relajables: crate binario nuevo bajo `SddIA/engine/sddia-invoke`; path-deps workspace solo `sddia-aduana` + `sddia-io`; delegación total a `invoke_capability`; CLI de cuatro kinds excluyentes + inputs + prefer-native; `--nft` NFT-ready sin DLT; `sddia-io` intacto; `execute-process` conserva su CLI; `default-members` incluye el crate; KA-TOR y manifiesto descubren `sddia-invoke`; invariante cápsulas sin número mágico; 0 abs host; sin KM desde Mayeuta/Tekton/Argos; sin materializar `docs/todos/`.

Continúa en `spec.md` / `plan.md`.

## Ley aplicada

- `features-documentation-pattern` (un `.md` por fase + frontmatter)
- `CONSTITUTION_CORE` — Triaje C/A/B; Verdad Objetiva
- Proceso `feature`; Git vía `skill:git-manager`
- Tracker Linear: sin materializar PBI en `docs/todos/`
- Jerarquía: Acción → Agente → Skill → Tools
