---
feature_name: aut-338-sddia-aduana-core
created: "2026-12-23"
process: refactorization
branch_name: refactor/aut-338-sddia-aduana-core
persist_ref: docs/refactors/aut-338-sddia-aduana-core
tracker_ref: AUT-338
pbi_ref: AUT-338
document_id: PBI-CORE-MOTOR-OLA1-SDDIA-ADUANA-CORE
execution_id: "0923ca58-715a-464d-a9df-ec8505ec743f"
refinement_execution_id: "ecc372d4-50db-4a84-be08-9168cdb545a0"
status: requisitos-estabilizados
mayeuta_verdict: ok
phase: mayeuta-stabilization
norm_ref: features-documentation-pattern
related_refs: ["AUT-335", "AUT-336", "AUT-337", "MAN-36", "KA-TOR-01"]
project_slug: core
---

# Objetivos — aut-338-sddia-aduana-core

## Misión

Extraer el **núcleo puro de la Aduana de ejecución** desde `SddIA/engine/execute-process` hacia el crate biblioteca `SddIA/engine/sddia-aduana`, de modo que `execute-process` deje de acoplarse de forma directa a la resolución Cúmulo y de artefactos de cápsula, a la carga jerárquica `.env` (`MAN-36`), a la verificación de integridad ELF (`KA-TOR-01`) y al despacho base de subprocesos/envelopes, **sin romper** los consumidores existentes en `sddia-qa` y **sin modificar** `sddia-io`.

**Por qué:** `execute-process` concentra hoy orquestación de procesos **y** la Aduana (bóveda, Cúmulo, resolución WASM/nativa, testigo ELF, envelope, spawn de cápsulas). `sddia-qa` consume esa lib por path. El crate aún no existe. Motor Ola 1 (1/4) abre el corte de biblioteca pura; F5 tracker, Cerbero y gates de tracker permanecen en el orquestador.

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Tracker | **AUT-338** (Linear) |
| Documento | **PBI-CORE-MOTOR-OLA1-SDDIA-ADUANA-CORE** |
| Refine | `ecc372d4-50db-4a84-be08-9168cdb545a0` — `verdict: refined`, `open_questions: []` |
| Clarificaciones | `clarify.md` (laudos L-*; veredicto **ok**) |
| Baseline locked | `12a1af3a` (evidencia PBI) |
| `execution_id` | `0923ca58-715a-464d-a9df-ec8505ec743f` |
| Rama | `refactor/aut-338-sddia-aduana-core` |

## Alcance

### Incluido

- Crear crate `lib` `SddIA/engine/sddia-aduana` (sin `src/main.rs`) e incluirlo en `SddIA/Cargo.toml` (`members` vía `"engine/*"` y `default-members`).
- `sddia-aduana`: `0` dependencias hacia `execute-process`; `0` dependencias de dominio/satélite (`sw-cycle-persist`, `file-tracker-adapter`, `user-preference-core`, `sddia-core-memory`, `sw-memory-projector`, `repo-retention-purger`).
- Trasladar a `SddIA/engine/sddia-aduana/src/`: `core/{env,env_parse,paths,repo}`, `engine/{capsule_digest,capsule_paths}`, `envelope`, y el núcleo de `capsules.rs` de resolución/ejecución de subprocesos y parseo JSON (`invoke_capsule_subprocess`, `parse_capsule_stdout` y símbolos públicos que `sddia-qa` importa hoy desde `execute_process::engine::capsules` para ese despacho).
- Resolver acoplamientos residuales de los módulos movidos hacia código que permanece en `execute-process` **sin** dependencia inversa (`sddia-aduana` no depende de `execute-process`). Incluye el consumo actual de `capsule_paths` hacia `core::parser` y `engine::workspace::load_paths_config`.
- Reexportar desde `execute-process` todos los módulos y símbolos públicos para preservar el 100 % de compatibilidad de compilación con los imports actuales de `SddIA/tools/sddia-qa`.
- `SddIA/engine/sddia-aduana/src/` cumple `gate_no_env_bypass` con `0` violaciones y sin nuevas entradas en `LEGACY_SKIP_PENDING_DI`.

### Fuera de alcance

- Despacho F5 (`file-tracker-adapter`), Cerbero y gates de tracker que hoy viven en `capsules.rs` (permanecen en `execute-process`).
- Cambios en `invoke_git_manager*` (retirada diferida, Principio X, ciclo siguiente).
- Cualquier binario nuevo.
- Diff en `SddIA/sddia-io`.
- Obligar a `sddia-qa` a depender de `sddia-aduana` en este corte.
- Motor Ola 1 tajos 2/4, 3/4 y 4/4.
- Semillas Kaizen bajo `docs/todos/` por Mayeuta/Tekton/Argos.

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1 (`K-LIB-GREEN`)** | `cargo test -p sddia-aduana --lib`, `cargo test -p execute-process --lib` y `cargo test -p sddia-qa --lib` pasan en verde. |
|  | **Oráculo:** exit 0 de esos tres `--lib` (vía `sddia-qa run-cargo-test` o equivalente canónico). |
| **AC-2 (`K-DEPS-IO`)** | `SddIA/engine/sddia-aduana/Cargo.toml` declara `0` dependencias hacia `execute-process` ni crates de dominio/satélite listados; `git diff -- SddIA/sddia-io/` vacío. |
|  | **Oráculo:** lectura de `Cargo.toml` del crate nuevo + diff git de `sddia-io`. |
| **AC-3 (`K-NO-ENV-BYPASS`)** | `SddIA/tools/sddia-qa/src/gate_no_env_bypass.rs` reporta `0` violaciones sobre el workspace tras la extracción. |
|  | **Oráculo:** `sddia-qa gate-no-env-bypass --json` con `ok: true` / `violation_count: 0`. |
| **AC-4 (`K-KA-TOR-01`)** | Tras recompilar y sellar `execute-process` y `sddia-qa`: `SDDIA_ALLOW_STALE_RUNTIME=0 SddIA/target/release/sddia-qa verify-compiled-capsules --json` devuelve `success: true`, `binary_count == crate_count`, `missing_count: 0`, `stale_count: 0`. |
|  | **Oráculo:** salida JSON del gate con esos campos. Un crate `lib` sin `src/main.rs` no incrementa `crate_count`. |
| **AC-5 (`K-CLI-DA2`)** | `0` rutas absolutas de host (`0` DA-2) y `0` regresiones en contratos CLI/JSON de `execute-process`. |
|  | **Oráculo:** tests `--lib` de envelope/CLI del orquestador + ausencia de DA-2 en salidas JSON de gates citados. |
| **AC-6 (`K-REEXPORT`)** | Los imports actuales de `sddia-qa` hacia `execute_process::*` siguen compilando vía reexport. |
|  | **Oráculo:** `cargo test -p sddia-qa --lib` en verde (mismo que AC-1). |

## Dependencias

- `depends_on: []` — sin prerrequisito duro.
- Recomendado (no bloqueante): AUT-335, AUT-336, AUT-337 para observabilidad PPR en F1 `execution-status`.
- Clarificaciones canónicas: `clarify.md`.

## Invariantes

- `sddia-aduana` no depende de `execute-process`.
- Superficie pública de `execute-process` preservada por reexport.
- `invoke_git_manager*` sin cambios.
- Cero binarios nuevos; `sddia-io` intacto.
- Git solo vía `skill:git-manager`.
- Sin materializar PBI en `docs/todos/` (Linear).

## Ley aplicada

- Norma `features-documentation-pattern` — un `.md` por fase con frontmatter YAML mínimo.
- Proceso `refactorization`; Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
- KM / `docs/todos/`: solo `agent:cumulo` o evento `Kaizen_Alert_Required`.
