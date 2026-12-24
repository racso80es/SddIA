---
feature_name: aut-339-sddia-aduana-di-migration
created: "2026-12-24"
process: refactorization
purpose: Estabilización de alcance Motor Ola 1 (2/4) — migrar Cerbero RBAC R2, capability DI, execution_guard y peaje Raw_Execution_Finished a sddia-aduana (AUT-339)
branch_name: refactor/aut-339-sddia-aduana-di-migration
persist_ref: docs/refactors/aut-339-sddia-aduana-di-migration
tracker_ref: AUT-339
pbi_ref: AUT-339
document_id: PBI-CORE-MOTOR-OLA1-ADUANA-CERBERO-DI-PEAJE
refinement_execution_id: "42fe1cf3-6cc4-4883-afb6-6e648736fa56"
status: clarificado
mayeuta_verdict: ok
phase: mayeuta-stabilization
agents: mayeuta
norm_ref: features-documentation-pattern
related_refs: ["AUT-338", "KA-TOR-01", "AUT-163", "AUT-169"]
project_slug: core
open_decisions: 0
execution_id: "9d9e5f15-1b14-4b18-9bd8-38057eab7081"
---
# Clarificación — aut-339-sddia-aduana-di-migration

Transcript Mayeuta (2026-12-24). Fase **Estabilización de alcance** del proceso `refactorization`.
Semilla de orquestación: migrar desde `SddIA/engine/execute-process/src/engine/` hacia `SddIA/engine/sddia-aduana/src/` `cerbero_di_{rbac,envelope}`, `capability_di_{resolver,gate,output_validator}`, los adaptadores `execution_guard` (`sddia-process-guard`) y el peaje `Raw_Execution_Finished` (`thermodynamic` / `execution_telemetry_peaje`), exponiendo la fachada única tipada `invoke_capability(Skill|Tool|Action|Nft)` y sincronizando las 6 entradas `LEGACY_SKIP_PENDING_DI` (L13-L17, L28) en `gate_no_env_bypass.rs`.

No hubo diálogo interactivo con el Vértice en esta fase: la estabilización consume semilla, PBI refinado y evidencia de código. El refine-item previo cerró `open_questions: []`.

## D0 — Evidencia viva (baseline de estabilización)

| Hecho | Evidencia |
|-------|-----------|
| Tracker Linear | **AUT-339**; canal `.SddIA/state/tracker-outbound/AUT-339.jsonl` (refine-item 2026-12-24T08:52Z + refactorization 08:57Z) |
| PBI refinado | `.SddIA/workspaces/refine-item/42fe1cf3-6cc4-4883-afb6-6e648736fa56/item.refined.md` (`refinement: refined`, `refined_by: mayeuta`, `verdict: refined`, `open_questions: []`) |
| Documento | `PBI-CORE-MOTOR-OLA1-ADUANA-CERBERO-DI-PEAJE`; `effort_est: M`; `value_class: CAPACIDAD`; `depends_on: [AUT-338]` |
| Semilla persistida | `docs/refactors/aut-339-sddia-aduana-di-migration/objectives.md` llegó truncada (misión cortada en «sincronizando las 6 en»; alcance = inicialización de laboratorio) |
| Prerrequisito AUT-338 | Crate `SddIA/engine/sddia-aduana` **presente**; `src/lib.rs` exporta `core`/`engine`/`envelope`; `Cargo.toml` sin dep hacia `execute-process`; workspace `default-members` incluye `engine/sddia-aduana`; `execute-process` declara path-dep `sddia-aduana`. Baseline git: rama `refactor/aut-339-sddia-aduana-di-migration`, HEAD `d2852a66` = `main` |
| Crate destino hoy | `sddia-aduana/src/`: `core/{env,env_parse,paths,repo}`, `engine/{capsule_digest,capsule_paths,capsules}`, `envelope`. **Ausentes**: módulos DI/Cerbero, `execution_guard`, peaje, fachada `invoke_capability` |
| Origen DI/Cerbero | En `execute-process/src/engine/`: `cerbero_di_rbac.rs`, `cerbero_di_envelope.rs`, `capability_di_resolver.rs`, `capability_di_gate.rs`, `capability_di_output_validator.rs` aún son `pub mod` locales (no reexport de aduana) |
| Reactor | `capability_di_reactor.rs` permanece en el orquestador; consume resolver/gate/Cerbero |
| Guard | `execution_guard/{mod,composition,hooks,child_registry,tests,aut233_vaccines}` + `adapters/{clock,event_sink,heartbeat_store,proc_tree,workspace_digest,mod}`; `composition`/`hooks` importan `sddia_process_guard` y `sddia_io`; `hooks::run_with_live_watchdog` llama `crate::engine::process_signals::request_cooperative_cancel` |
| Peaje | `thermodynamic.rs` emite `Raw_Execution_Finished` y acopla `fractal`, `telemetry_receipt`, `phase_terminal`, `llm_interaction_audit`; lee `SDDIA_LAB_SKIP_PBI_ARCHIVE` / `SDDIA_LAB_SKIP_DELIVERY_CLOSE`. `execution_telemetry_peaje.rs` consume `sddia_io` DTOs, `llm_interaction_audit`, `tracker_pbi_meta`, `telemetry_execution_ledger` |
| Acoplamientos residuales DI | `cerbero_di_rbac`: `capability_di_resolver`, `eda_bus_topology`, `fractal_bus`, `core::parser`, `core::resolver`. `cerbero_di_envelope`: resolver, `eda_bus_topology`, parser, `workspace::load_paths_config`, `jsonschema`. `capability_di_resolver`: parser, `eda_bus_topology`, `workspace`. `capability_di_gate`: parser, resolver, `eda_bus_topology`, workspace. `capability_di_output_validator`: resolver, `eda_bus_topology`, `jsonschema` |
| Gate env | `LEGACY_SKIP_PENDING_DI` L13–L17 = `capability_di_gate`, `capability_di_output_validator`, `capability_di_resolver`, `cerbero_di_envelope`, `cerbero_di_rbac`; L28 = `thermodynamic.rs`. `execution_telemetry_peaje.rs` y `execution_guard/*` **no** figuran en la lista |
| Fachada | `invoke_capability` **ausente** en `sddia-aduana` y en `execute-process`. Hoy el despacho alto nivel (`invoke_tool`, `invoke_action`, Cerbero kind, F5, git-manager) vive en `execute-process/.../capsules.rs` |
| Git manager | `invoke_git_manager` / `invoke_git_manager_for` en `capsules.rs` (evidencia locked `capsules.rs:569-636`) |
| Consumidor QA | `sddia-qa` depende de `execute-process` por path; no declara `sddia-aduana` |
| `sddia-io` | Intocable en este PBI; `sddia-process-guard` y el peaje ya consumen tipos de `sddia-io` |
| Git (git-manager / baseline) | `?? docs/refactors/aut-339-sddia-aduana-di-migration/`; `porcelain_count: 1` |
| Batch | `radamanto_batch_core.rs` y `telemetry_compliance_core.rs` siguen en `execute-process` |

## D1 — Matriz semilla × laudo

| Afirmación (semilla / PBI) | Laudo |
|---------------------------|-------|
| Partir del crate lib `sddia-aduana` (AUT-338) | **L-BASE** |
| Migrar Cerbero DI + capability DI (5 módulos) | **L-MOVE-DI** |
| Migrar `execution_guard` consumiendo `sddia-process-guard` | **L-GUARD** |
| Migrar peaje `Raw_Execution_Finished` | **L-PEAJE** |
| Fachada `invoke_capability(Skill\|Tool\|Action\|Nft)` | **L-FACADE** |
| Reexports y compatibilidad `sddia-qa` / reactor | **L-REEXPORT** / **L-QA-COMPAT** |
| Sincronizar 6 rutas LEGACY | **L-GATE** |
| 0 dep inversa; process-guard permitido | **L-DEPS** |
| `sddia-io` intacto | **L-IO** |
| `invoke_git_manager*` intacto | **L-GITMGR** |
| Permanencias reactor / batch | **L-STAY** |
| Residuales hacia código que no viaja | **L-RESIDUAL** |

## D2 — Laudos de estabilización (cerrados)

| ID | Decisión |
|----|----------|
| **L-BASE** | AUT-338 está materializado en HEAD de esta rama: crate lib `sddia-aduana` con núcleo puro. Este corte **no** recrea el crate ni reabre el corpus 1/4. |
| **L-OLA** | Alcance = Motor Ola 1 **(2/4)** únicamente. Los tajos 3/4 y 4/4 quedan fuera. |
| **L-MOVE-DI** | Viajan a `SddIA/engine/sddia-aduana/src/`: `cerbero_di_rbac.rs`, `cerbero_di_envelope.rs`, `capability_di_resolver.rs`, `capability_di_gate.rs`, `capability_di_output_validator.rs`. |
| **L-GUARD** | Viaja el módulo `execution_guard` como unidad de cableado hacia `sddia-process-guard`: `mod.rs`, `composition.rs`, `hooks.rs`, `child_registry.rs`, `adapters/*` y tests colocalizados (`tests.rs`, `aut233_vaccines.rs`). La semilla nombra «adaptadores»; el PBI refinado exige adaptadores **y** hooks que consumen `sddia-process-guard`. El crate `sddia-process-guard` **no** se reescribe. |
| **L-PEAJE** | Viajan `thermodynamic.rs` y `execution_telemetry_peaje.rs` como componente de peaje/emisión `Raw_Execution_Finished`. `thermodynamic.rs` hoy también emite `Process_Execution_Completed`; ese comportamiento forma parte del fichero nombrado y no se recorta en requisitos. Los consumidores batch `radamanto_batch_core.rs` y `telemetry_compliance_core.rs` permanecen en `execute-process`. |
| **L-FACADE** | `sddia-aduana` expone la fachada única tipada `invoke_capability` para `Skill \| Tool \| Action \| Nft`, integrando carga `.env`, verificación `KA-TOR-01`, Cerbero RBAC R2, `execution_guard` y emisión `Raw_Execution_Finished`. Cobertura `--lib` determinista `< 1 ms` por test sobre `TempDir`/dobles en memoria. Mayeuta no diseña la firma ni el cableado interno. |
| **L-STAY** | Permanecen en `execute-process`: `capability_di_reactor.rs`, `radamanto_batch_core.rs`, `telemetry_compliance_core.rs`, despacho F5 / gates tracker, y `invoke_git_manager*`. El reactor debe seguir compilando vía reexports. |
| **L-RESIDUAL** | Los módulos movidos hoy acoplan código que **no** figura en L-MOVE-DI / L-GUARD / L-PEAJE: `core::parser`, `core::resolver`, `workspace::load_paths_config`, `eda_bus_topology`, `fractal`/`fractal_bus`, `telemetry_receipt`, `phase_terminal`, `llm_interaction_audit`, `tracker_pbi_meta`, `telemetry_execution_ledger`, `process_signals`, y tests `eda_port`. El corte resuelve esos residuales **sin** dependencia inversa `sddia-aduana` → `execute-process`. Dedalo fija el mecanismo en `spec.md`. Mayeuta no diseña ese mecanismo. |
| **L-REEXPORT** | `execute-process` reexporta módulos y símbolos públicos necesarios para que imports actuales de `sddia-qa` y handlers residentes (incluido `capability_di_reactor`) sigan compilando. |
| **L-QA-COMPAT** | `sddia-qa` conserva su dependencia hacia `execute-process`. Este PBI no obliga a `sddia-qa` a depender de `sddia-aduana`. |
| **L-DEPS** | `sddia-aduana`: `0` dependencias hacia `execute-process`. Path-dep hacia `sddia-process-guard` **autorizada** porque el alcance exige consumirlo. `0` otras dependencias de dominio/satélite (`sw-cycle-persist`, `file-tracker-adapter`, `user-preference-core`, `sddia-core-memory`, `sw-memory-projector`, `repo-retention-purger`). Consumir `sddia-io` queda permitido **sin** mutar el árbol `SddIA/sddia-io`. |
| **L-IO** | `git diff -- SddIA/sddia-io/` vacío. |
| **L-GITMGR** | `invoke_git_manager` / `invoke_git_manager_for` permanecen operativos; retirada diferida bajo Principio X al ciclo siguiente. |
| **L-GATE** | Tras el traslado, `gate_no_env_bypass` reporta `0` violaciones. Las 6 entradas L13–L17 y L28 se sincronizan: o se actualizan a rutas `SddIA/engine/sddia-aduana/src/...`, o se retiran si el bypass `SDDIA_LAB_SKIP_*` desaparece por DI. Prohibido **añadir** entradas nuevas. `execution_telemetry_peaje` y `execution_guard` no entran en la lista. |
| **L-NOBIN** | Este PBI no introduce ningún binario nuevo. |
| **L-KA-TOR** | Tras recompilar y sellar `execute-process` y `sddia-qa`: `verify-compiled-capsules` con `success: true`, `binary_count == crate_count`, `missing_count: 0`, `stale_count: 0`. Un crate lib no incrementa `crate_count`. |
| **L-GIT** | Git solo vía `skill:git-manager` / evidencia nativa. |
| **L-TRACKER** | Provider Linear **AUT-339**: sin ficheros nuevos bajo `docs/todos/`; KM/TODOs solo `agent:cumulo` / `Kaizen_Alert_Required`. |
| **L-DOC-NORM** | Artefactos de fase con frontmatter `features-documentation-pattern`; un `.md` por acción. |

## D3 — Tajos canónicos (qué, no cómo)

| Tajo | Contenido estabilizado |
|------|------------------------|
| **T1** | Partir del crate lib existente; declarar deps permitidas (**L-DEPS**) sin dep inversa. |
| **T2** | Trasladar corpus **L-MOVE-DI** + **L-GUARD** + **L-PEAJE** y resolver residuales **L-RESIDUAL**. |
| **T3** | Exponer **L-FACADE** `invoke_capability(Skill\|Tool\|Action\|Nft)` con la integración exigida. |
| **T4** | Reexportar (**L-REEXPORT**), preservar **L-STAY** / **L-GITMGR** / **L-QA-COMPAT**, sincronizar **L-GATE**. |
| **T-close** | Oráculos `--lib` (`sddia-aduana`, `execute-process`, `sddia-qa`) + tests `< 1 ms` de la fachada + `gate-no-env-bypass` + `verify-compiled-capsules` + `validacion.md` APTO. |

## D4 — Preguntas abiertas → cerradas

| # | Pregunta | Resolución |
|---|----------|------------|
| 1 | ¿AUT-338 bloquea el arranque? | El crate lib ya existe en HEAD (**L-BASE**). `depends_on: [AUT-338]` queda satisfecho como prerrequisito materializado. |
| 2 | ¿`capability_di_reactor` viaja? | Permanece en `execute-process` y consume reexports (**L-STAY**). |
| 3 | ¿Solo adaptadores de `execution_guard` o el módulo entero? | Viaja la unidad de cableado `execution_guard` (adaptadores, hooks, composition, child_registry y tests) porque el PBI exige consumir `sddia-process-guard` desde esos hooks (**L-GUARD**). |
| 4 | ¿`sddia-aduana` puede depender de `sddia-process-guard`? | Sí, path-dep autorizada (**L-DEPS**). El resto de satélites sigue prohibido. |
| 5 | ¿`sddia-io` se modifica si el peaje usa sus DTOs? | Se consume el crate; el árbol `SddIA/sddia-io` no se muta (**L-IO** / **L-DEPS**). |
| 6 | ¿Hay que mover `parser` / `workspace` / EDA / fractal? | No entran al corpus nombrado. Los residuales se cierran sin dep inversa (**L-RESIDUAL**); Dedalo elige el mecanismo. |
| 7 | ¿Las 6 entradas LEGACY se reescriben o se eliminan? | Ambas vías son válidas si el gate queda en `0` violaciones y la lista no crece (**L-GATE**). |
| 8 | ¿`invoke_capability` sustituye ya `invoke_git_manager*`? | No. Git-manager permanece (**L-GITMGR**). |
| 9 | ¿`sddia-qa` debe importar `sddia_aduana`? | No en este corte (**L-QA-COMPAT** / **L-REEXPORT**). |
| 10 | ¿Cuerpo Linear / semilla truncada bloquean? | El PBI refinado materializado y la evidencia de código bastan. |
| 11 | ¿`Nft` exige un índice nuevo en este PBI? | La fachada tipada acepta el kind `Nft`; Mayeuta no diseña el resolutor. Dedalo concreta el contrato en `spec.md` bajo **L-FACADE**. |
| 12 | ¿Los consumidores batch del peaje viajan? | Permanecen en `execute-process` (**L-PEAJE** / **L-STAY**). |

## D5 — Bloqueadores

- Ninguno documental. Riesgo de forja (de requisitos cerrado): residuales **L-RESIDUAL** (parser, resolver, workspace, EDA, fractal, telemetría LLM/ledger, `process_signals`, harness de tests) y partición de `execution_guard`/`thermodynamic` sin arrastrar reactor ni batch. Dedalo los cierra en `spec.md`.
- `execute-process` ya declara `sddia-process-guard` y `sddia-io`; el crate nuevo puede consumirlos **sin** dep hacia `execute-process` y **sin** diff en `sddia-io`.

## D6 — Veredicto

**ok** — Alcance estabilizado. El *qué* queda cerrado: sobre el crate lib `sddia-aduana` ya existente se migran Cerbero DI, capability DI (salvo reactor), `execution_guard` y el peaje `Raw_Execution_Finished`; se expone `invoke_capability(Skill|Tool|Action|Nft)`; se reexporta desde `execute-process`; se sincronizan las 6 entradas LEGACY; `invoke_git_manager*` y `sddia-io` permanecen. Cero preguntas bloqueantes. Handoff a Dedalo.
