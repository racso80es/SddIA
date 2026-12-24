---
feature_name: aut-339-sddia-aduana-di-migration
created: "2026-12-24"
process: refactorization
branch_name: refactor/aut-339-sddia-aduana-di-migration
persist_ref: docs/refactors/aut-339-sddia-aduana-di-migration
tracker_ref: AUT-339
pbi_ref: AUT-339
document_id: PBI-CORE-MOTOR-OLA1-ADUANA-CERBERO-DI-PEAJE
refinement_execution_id: "42fe1cf3-6cc4-4883-afb6-6e648736fa56"
status: requisitos-estabilizados
mayeuta_verdict: ok
phase: mayeuta-stabilization
norm_ref: features-documentation-pattern
related_refs: ["AUT-338", "KA-TOR-01"]
project_slug: core
execution_id: "9d9e5f15-1b14-4b18-9bd8-38057eab7081"
---
# Objetivos — aut-339-sddia-aduana-di-migration

## Misión

Completar el desacople de la Aduana, partiendo del crate `lib` `SddIA/engine/sddia-aduana` ya existente, migrando desde `SddIA/engine/execute-process/src/engine/` hacia `SddIA/engine/sddia-aduana/src/` la gobernanza Cerbero RBAC Opción R2, la resolución y validación de contratos DI (`capability_di_*`), los adaptadores y hooks de `execution_guard` que consumen `sddia-process-guard`, y el peaje/emisión `Raw_Execution_Finished`, y exponiendo en `sddia-aduana` una fachada única tipada `invoke_capability(Skill|Tool|Action|Nft)` que integre carga `.env`, verificación `KA-TOR-01`, Cerbero RBAC R2, `execution_guard` y emisión `Raw_Execution_Finished`, **sin modificar** `SddIA/sddia-io`.

**Por qué:** AUT-338 extrajo el núcleo puro (env, Cúmulo, KA-TOR, envelope, spawn). Cerbero DI, capability DI, el cableado de `sddia-process-guard` y el peaje termodinámico siguen en `execute-process`, con seis módulos aún listados en `LEGACY_SKIP_PENDING_DI`. Motor Ola 1 (2/4) mueve esa aduana de gobernanza al crate lib y unifica la invocación tipada.

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Tracker | **AUT-339** (Linear) |
| Documento | **PBI-CORE-MOTOR-OLA1-ADUANA-CERBERO-DI-PEAJE** |
| Refine | `42fe1cf3-6cc4-4883-afb6-6e648736fa56` — `verdict: refined`, `open_questions: []` |
| Clarificaciones | `clarify.md` (laudos L-*; veredicto **ok**) |
| Baseline locked | `12a1af3a` (evidencia PBI); HEAD de estabilización `d2852a66` |
| `execution_id` | `9d9e5f15-1b14-4b18-9bd8-38057eab7081` |
| Rama | `refactor/aut-339-sddia-aduana-di-migration` |
| Prerrequisito | **AUT-338** materializado (`sddia-aduana` presente) |

## Alcance

### Incluido

- Partir del crate lib `SddIA/engine/sddia-aduana` existente (sin `src/main.rs`).
- Migrar a `SddIA/engine/sddia-aduana/src/`: `cerbero_di_rbac.rs`, `cerbero_di_envelope.rs`, `capability_di_resolver.rs`, `capability_di_gate.rs`, `capability_di_output_validator.rs`.
- Migrar el módulo `execution_guard` (composition, hooks, adapters, child_registry y tests colocalizados) consumiendo `sddia-process-guard`.
- Migrar el peaje/emisión `Raw_Execution_Finished`: `thermodynamic.rs` y `execution_telemetry_peaje.rs`.
- Resolver acoplamientos residuales de los módulos movidos hacia código que permanece en `execute-process` **sin** dependencia inversa.
- Exponer en `sddia-aduana` la fachada tipada `invoke_capability` para `Skill | Tool | Action | Nft`, integrando carga `.env`, `KA-TOR-01`, Cerbero RBAC R2, `execution_guard` y emisión `Raw_Execution_Finished`, con tests `--lib` deterministas `< 1 ms` sobre `TempDir`/dobles.
- Reexportar desde `execute-process` la superficie pública para `sddia-qa` y handlers residentes (`capability_di_reactor` incluido).
- `sddia-aduana`: `0` deps hacia `execute-process`; path-dep autorizada hacia `sddia-process-guard`; `0` otras deps de dominio/satélite; consumo de `sddia-io` sin mutar su árbol.
- Sincronizar las 6 entradas `LEGACY_SKIP_PENDING_DI` (L13–L17, L28) actualizando rutas a `sddia-aduana` o reduciendo la lista si el skip desaparece por DI; prohibido añadir entradas.

### Fuera de alcance

- Recrear o reabrir el corpus AUT-338 (1/4).
- Traslado de `capability_di_reactor.rs`, `radamanto_batch_core.rs` o `telemetry_compliance_core.rs`.
- Cambios en `invoke_git_manager*` (retirada diferida, Principio X, ciclo siguiente).
- Diff en `SddIA/sddia-io`.
- Obligar a `sddia-qa` a depender de `sddia-aduana`.
- Cualquier binario nuevo.
- Motor Ola 1 tajos 3/4 y 4/4.
- Semillas Kaizen bajo `docs/todos/` por Mayeuta/Tekton/Argos.

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1 (`K-LIB-GREEN`)** | `cargo test -p sddia-aduana --lib`, `cargo test -p execute-process --lib` y `cargo test -p sddia-qa --lib` pasan en verde; tests unitarios de `invoke_capability(Skill\|Tool\|Action\|Nft)` se ejecutan en `< 1 ms` en modo aislado (`TempDir`/dobles en memoria). |
|  | **Oráculo:** exit 0 de esos tres `--lib` (vía `sddia-qa run-cargo-test` o equivalente canónico) + aserción de duración `< 1 ms` en los tests de fachada. |
| **AC-2 (`K-DEPS-IO`)** | `SddIA/engine/sddia-aduana/Cargo.toml` declara `0` dependencias hacia `execute-process` y `0` dependencias de dominio/satélite (path-dep `sddia-process-guard` autorizada); `git diff -- SddIA/sddia-io/` vacío. |
|  | **Oráculo:** lectura de `Cargo.toml` del crate + diff git de `sddia-io`. |
| **AC-3 (`K-NO-ENV-BYPASS`)** | `gate_no_env_bypass` reporta `0` violaciones tras sincronizar las 6 rutas L13–L17 y L28. |
|  | **Oráculo:** `sddia-qa gate-no-env-bypass --json` con `ok: true` / `violation_count: 0`. |
| **AC-4 (`K-KA-TOR-01`)** | Tras recompilar y sellar `execute-process` y `sddia-qa`: `SDDIA_ALLOW_STALE_RUNTIME=0 SddIA/target/release/sddia-qa verify-compiled-capsules --json` devuelve `success: true`, `binary_count == crate_count`, `missing_count: 0`, `stale_count: 0`. |
|  | **Oráculo:** salida JSON del gate con esos campos. |
| **AC-5 (`K-GITMGR-DA2`)** | `invoke_git_manager*` permanece operativo sin regresiones y `0` DA-2. |
|  | **Oráculo:** tests `--lib` del orquestador que cubren git-manager + ausencia de rutas absolutas de host en JSON de gates citados. |
| **AC-6 (`K-REEXPORT`)** | Imports actuales de `sddia-qa` y del reactor DI hacia `execute_process::*` siguen compilando vía reexport. |
|  | **Oráculo:** `cargo test -p sddia-qa --lib` y `cargo test -p execute-process --lib` en verde (mismo que AC-1). |

## Dependencias

- `depends_on: [AUT-338]` — crate lib `sddia-aduana` con núcleo puro; materializado en HEAD.
- Clarificaciones canónicas: `clarify.md`.

## Invariantes

- `sddia-aduana` no depende de `execute-process`.
- Superficie pública de `execute-process` preservada por reexport.
- `invoke_git_manager*` sin cambios de contrato.
- Cero binarios nuevos; árbol `sddia-io` intacto.
- `capability_di_reactor`, batch Radamanto/compliance y F5/tracker permanecen en el orquestador.
- Git solo vía `skill:git-manager`.
- Sin materializar PBI en `docs/todos/` (Linear).

## Ley aplicada

- Norma `features-documentation-pattern` — un `.md` por fase con frontmatter YAML mínimo.
- Proceso `refactorization`; Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
- KM / `docs/todos/`: solo `agent:cumulo` o evento `Kaizen_Alert_Required`.
