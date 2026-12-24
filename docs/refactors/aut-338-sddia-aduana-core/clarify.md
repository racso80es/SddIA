---

feature_name: aut-338-sddia-aduana-core
created: "2026-12-23"
process: refactorization
purpose: Estabilización de alcance Motor Ola 1 (1/4) — extraer núcleo puro de Aduana a crate lib SddIA/engine/sddia-aduana (AUT-338)
branch_name: refactor/aut-338-sddia-aduana-core
persist_ref: docs/refactors/aut-338-sddia-aduana-core
tracker_ref: AUT-338
pbi_ref: AUT-338
document_id: PBI-CORE-MOTOR-OLA1-SDDIA-ADUANA-CORE
refinement_execution_id: "ecc372d4-50db-4a84-be08-9168cdb545a0"
status: clarificado
mayeuta_verdict: ok
phase: mayeuta-stabilization
agents: mayeuta
norm_ref: features-documentation-pattern
related_refs: ["AUT-335", "AUT-336", "AUT-337", "MAN-36", "KA-TOR-01"]
project_slug: core
open_decisions: 0
execution_id: "7c70629d-dc78-4ae0-93f0-db7d4c15f57f"
---
# Clarificación — aut-338-sddia-aduana-core

Transcript Mayeuta (2026-12-23). Fase **Estabilización de alcance** del proceso `refactorization`.
Semilla de orquestación: extraer el núcleo puro de la Aduana de ejecución desde `SddIA/engine/execute-process` hacia el crate biblioteca `SddIA/engine/sddia-aduana`, de modo que `execute-process` deje el acoplamiento directo a resolución Cúmulo/F5, carga jerárquica `.env` (`MAN-36`), verificación de integridad ELF (`KA-TOR-01`) y despacho base de subprocesos/envelopes, preservando consumidores de `sddia-qa` y el crate `sddia-io`.

No hubo diálogo interactivo con el Vértice en esta fase: la estabilización consume semilla, PBI refinado y evidencia de código. El refine-item previo cerró `open_questions: []`.

## D0 — Evidencia viva (baseline de estabilización)

| Hecho | Evidencia |
|-------|-----------|
| Tracker Linear | **AUT-338**; canal `.SddIA/state/tracker-outbound/AUT-338.jsonl` (refine-item 2026-12-23T19:06Z + refactorization 19:09Z) |
| PBI refinado | `.SddIA/workspaces/refine-item/ecc372d4-50db-4a84-be08-9168cdb545a0/item.refined.md` (`refinement: refined`, `refined_by: mayeuta`, `verdict: refined`, `open_questions: []`) |
| Documento | `PBI-CORE-MOTOR-OLA1-SDDIA-ADUANA-CORE`; `effort_est: M`; `value_class: CAPACIDAD`; `depends_on: []` |
| Semilla persistida | `docs/refactors/aut-338-sddia-aduana-core/objectives.md` llegó truncada (misión cortada en «consumidores existe»; alcance = inicialización de laboratorio) |
| Crate destino | `SddIA/engine/sddia-aduana` **ausente** en HEAD de esta rama |
| Workspace Cargo | `SddIA/Cargo.toml`: `members` incluye `"engine/*"`; `default-members` actuales de motor: `engine/execute-process`, `engine/sddia-process-guard`, `engine/sddia-telemetry-rollup` |
| execute-process | Lib + bin; `description`: «Aduana Universal de Ejecución»; deps incluyen `sddia-io` y `file-tracker-adapter` |
| Cúmulo | `core/paths.rs`: carga `SddIA/core/cumulo.paths.json` + overlay `.SddIA/local.paths.json` |
| MAN-36 | `core/env.rs`: jerarquía `.dev/.env` → `.SddIA/.dev/.env`; parser en `core/env_parse.rs`; `main.rs` llama `load_hierarchical_env` |
| KA-TOR-01 | `engine/capsule_paths.rs` (`SCAN_ROOTS`, testigo `.sha256`, `resolve_capsule_native_checked`); digest en `engine/capsule_digest.rs`; gate QA `sddia-qa verify-compiled-capsules` importa `execute_process::engine::capsule_paths::load_compiled_capsule_roots` |
| Envelope | `envelope.rs`: `OrchestratorEnvelope` + `emit` |
| Despacho base | `engine/capsules.rs`: `invoke_capsule_subprocess`, `parse_capsule_stdout`; el mismo fichero contiene despacho F5 (`file-tracker-adapter::dispatch`), Cerbero DI y gates de tracker |
| F5 (laudo refine) | Despacho `file-tracker-adapter` en `capsules.rs` permanece en `execute-process` |
| Consumidor QA | `SddIA/tools/sddia-qa` depende de `execute-process` por path; importa `core::{repo,parser,paths,env,resolver}`, `engine::{done_gate,eda_coverage,verify_process_integrity,capsule_paths,execution_registry,capsules,actions,diff_seal,eda_bus_topology,invoke_orchestrator,entity_no_anemia,accept_pr_remote_ci,memory_provider_resolve,route_domain_core}`, `forges::{common,capability_contract}` |
| `sddia-io` | Intocable en este PBI |
| Git (git-manager) | `?? docs/refactors/aut-338-sddia-aduana-core/` |
| Precedentes recomendados | AUT-335 / AUT-336 / AUT-337: observabilidad PPR en F1 `execution-status`; **no** son prerrequisito duro |

## D1 — Matriz semilla × laudo

| Afirmación (semilla / PBI) | Laudo |
|---------------------------|-------|
| Extraer núcleo puro a `sddia-aduana` | **L-CRATE** |
| Carga jerárquica `.env` (MAN-36) | **L-MAN36** |
| Resolución Cúmulo / paths de cápsulas | **L-MOVE** / **L-F5-STAY** |
| Verificación integridad ELF (KA-TOR-01) | **L-KATOR** |
| Despacho base subprocesos / envelopes | **L-DISPATCH** / **L-ENVELOPE** |
| Sin romper `sddia-qa` | **L-QA-COMPAT** |
| Sin modificar `sddia-io` | **L-IO** |
| F5 tracker / Cerbero / gates tracker | **L-F5-STAY** |
| `invoke_git_manager*` | **L-GITMGR** |

## D2 — Laudos de estabilización (cerrados)

| ID | Decisión |
|----|----------|
| **L-CRATE** | Crear crate `lib` `SddIA/engine/sddia-aduana` (sin `src/main.rs`). Queda miembro del workspace vía `"engine/*"` y entra en `default-members`. Declara `0` dependencias hacia `execute-process` y `0` dependencias de dominio/satélite: `sw-cycle-persist`, `file-tracker-adapter`, `user-preference-core`, `sddia-core-memory`, `sw-memory-projector`, `repo-retention-purger`. |
| **L-MOVE** | Corpus de traslado a `sddia-aduana/src/`: `core/{env,env_parse,paths,repo}`, `engine/{capsule_digest,capsule_paths}`, `envelope`, y el núcleo de `capsules.rs` limitado a resolución/ejecución de subprocesos y parseo JSON (`invoke_capsule_subprocess`, `parse_capsule_stdout` y los símbolos públicos que `sddia-qa` importa hoy desde `execute_process::engine::capsules` para ese despacho: p. ej. `resolve_capsule_native`, `resolve_capsule_wasm`). |
| **L-F5-STAY** | El despacho F5 (`file-tracker-adapter`), Cerbero y los gates de tracker que hoy viven en `capsules.rs` permanecen en `execute-process`. La frase de semilla «resolución Cúmulo/F5» se lee así: **Cúmulo/paths y resolución de artefactos de cápsula** viajan al crate; el **despacho F5 de tracker** se queda. |
| **L-RESIDUAL** | `capsule_paths.rs` hoy consume `crate::core::parser::parse_frontmatter` y `super::workspace::load_paths_config`. Esos módulos **no** figuran en **L-MOVE**. El corte resuelve esos acoplamientos residuales **sin** dependencia inversa `sddia-aduana` → `execute-process`. Dedalo fija el mecanismo en `spec.md` (mover el mínimo necesario, o reubicar la llamada dentro del crate nuevo). Mayeuta no diseña ese mecanismo. |
| **L-REEXPORT** | `execute-process` reexporta todos los módulos y símbolos públicos necesarios para que los imports actuales de `sddia-qa` sigan compilando al 100 %. Los módulos que `sddia-qa` importa y que **no** viajan en este corte (`parser`, `resolver`, `done_gate`, `execution_registry`, etc.) permanecen en `execute-process` y siguen exportados. |
| **L-QA-COMPAT** | `sddia-qa` conserva su dependencia actual hacia `execute-process`. Este PBI no obliga a `sddia-qa` a depender de `sddia-aduana`. La compatibilidad se mide por compilación y tests `--lib`. |
| **L-MAN36** | MAN-36 en este corte = carga jerárquica de bóveda `.env` del orquestador (`core/env.rs` + `env_parse.rs`). No se reabre trabajo de Event Manager. |
| **L-KATOR** | KA-TOR-01 en este corte = núcleo de digest/testigo/anclaje y resolución nativa/WASM (`capsule_digest`, `capsule_paths`). El gate `verify-compiled-capsules` permanece en `sddia-qa` y sigue descubriendo crates con `src/main.rs`; un crate `lib` no altera `binary_count`. |
| **L-DISPATCH** | El despacho base de subproceso WASM/nativo y parseo JSON de stdout forma parte del núcleo. Invocaciones de alto nivel (`invoke_tool`, `invoke_action`, fallbacks shell/git) que acoplan Cerbero/tracker/actions permanecen en `execute-process` salvo los símbolos públicos de despacho base que QA ya importa. |
| **L-ENVELOPE** | El contrato `OrchestratorEnvelope` y `emit` viajan al crate; `execute-process` los reexporta. Contratos CLI/JSON del binario se conservan. |
| **L-GITMGR** | `invoke_git_manager*` permanece sin cambios (retirada diferida bajo Principio X al ciclo siguiente). |
| **L-NOBIN** | Este PBI no introduce ningún binario nuevo. |
| **L-IO** | `git diff -- SddIA/sddia-io/` vacío. |
| **L-ENV-GATE** | `sddia-aduana/src/` cumple `gate_no_env_bypass` con `0` violaciones; prohibido añadir entradas a `LEGACY_SKIP_PENDING_DI`. Los módulos movidos no leen `SDDIA_LAB_SKIP_*`. El scan de QA ya recorre `SddIA/engine`. |
| **L-OLA** | Alcance = Motor Ola 1 **(1/4)** únicamente. Los tajos 2/4, 3/4 y 4/4 quedan fuera. |
| **L-GIT** | Git solo vía `skill:git-manager` / evidencia nativa. |
| **L-TRACKER** | Provider Linear **AUT-338**: sin ficheros nuevos bajo `docs/todos/`; KM/TODOs solo `agent:cumulo` / `Kaizen_Alert_Required`. |
| **L-DOC-NORM** | Artefactos de fase con frontmatter `features-documentation-pattern`; un `.md` por acción. |

## D3 — Tajos canónicos (qué, no cómo)

| Tajo | Contenido estabilizado |
|------|------------------------|
| **T1** | Crear crate lib `sddia-aduana` e incorporarlo al workspace (`members` + `default-members`) sin deps prohibidas. |
| **T2** | Trasladar corpus **L-MOVE** + resolver residuales **L-RESIDUAL** sin dependencia inversa. |
| **T3** | Dejar en `execute-process` F5/Cerbero/tracker/**L-GITMGR** y reexportar superficie pública **L-REEXPORT**. |
| **T4** | Preservar consumidores `sddia-qa` y cero diff en `sddia-io`. |
| **T-close** | Oráculos `--lib` (`sddia-aduana`, `execute-process`, `sddia-qa`) + `gate-no-env-bypass` + `verify-compiled-capsules` + `validacion.md` APTO. |

## D4 — Preguntas abiertas → cerradas

| # | Pregunta | Resolución |
|---|----------|------------|
| 1 | ¿F5 significa mover el despacho `file-tracker-adapter`? | El despacho permanece en `execute-process` (**L-F5-STAY**). La resolución de cápsulas/Cúmulo sí viaja. |
| 2 | ¿`sddia-qa` debe cambiar imports a `sddia_aduana`? | En este PBI se reexporta desde `execute-process` (**L-REEXPORT** / **L-QA-COMPAT**). |
| 3 | ¿`parser` y `workspace` entran al corpus? | Quedan fuera de **L-MOVE**. El acoplamiento residual de `capsule_paths` se cierra en este corte sin dep inversa (**L-RESIDUAL**); Dedalo elige el mecanismo. |
| 4 | ¿`repo.rs` / `env*` viajan? | Sí (**L-MOVE**). |
| 5 | ¿KA-TOR-01 obliga a mover el gate QA? | El gate permanece; el núcleo de integridad/resolución viaja (**L-KATOR**). |
| 6 | ¿Se toca `sddia-io` o se añade binario? | Queda intacto y sin binario nuevo (**L-IO** / **L-NOBIN**). |
| 7 | ¿AUT-335/336/337 bloquean el arranque? | `depends_on: []`; recomendación de observabilidad. |
| 8 | ¿Cuerpo Linear / semilla truncada bloquean? | El PBI refinado materializado y la evidencia de código bastan. |
| 9 | ¿La cifra «22 submódulos» es oráculo de cierre? | El oráculo es compilación/tests de `sddia-qa` con la superficie reexportada. La cifra vive en el PBI refinado; Argos verifica compilación. |

## D5 — Bloqueadores

- Ninguno documental. Riesgo de forja (de requisitos cerrado): acoplamientos residuales de `capsule_paths` hacia `parser` / `workspace`, y partición de `capsules.rs` sin arrastrar F5/Cerbero/tracker. Dedalo los cierra en `spec.md` bajo **L-RESIDUAL** / **L-F5-STAY** / **L-DISPATCH**.
- `execute-process` hoy declara dep `sddia-io`; el crate nuevo puede consumir I/O de cápsula que ya use el núcleo, **sin** modificar el árbol `SddIA/sddia-io`.

## D6 — Veredicto

**ok** — Alcance estabilizado. El *qué* queda cerrado: crate lib `sddia-aduana` con núcleo puro de Aduana (env MAN-36, paths Cúmulo, digest/resolución KA-TOR-01, envelope, despacho base de subproceso); `execute-process` reexporta y conserva F5/Cerbero/tracker/git-manager; `sddia-qa` sigue compilando; `sddia-io` intacto. Cero preguntas bloqueantes. Handoff a Dedalo.
