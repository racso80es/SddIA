---

feature_name: aut-354
created: "2026-12-29"
process: refactorization
branch_name: refactor/aut-354
persist_ref: docs/refactors/aut-354
tracker_ref: AUT-354
pbi_ref: AUT-354
refinement_execution_id: "038b262d-7734-4cb9-a889-8e6be3f41067"
status: requisitos-estabilizados
mayeuta_verdict: ok
phase: mayeuta-stabilization
norm_ref: features-documentation-pattern
related_refs: ["AUT-338", "AUT-339", "KA-TOR-01"]
project_slug: core
execution_id: "815d72b6-dc5c-4922-8598-32e4e5464d0f"
---
# Objetivos — aut-354

## Misión

Cerrar la Ola 1b del Motor retirando `invoke_git_manager` / `invoke_git_manager_for` (`SddIA/engine/execute-process/src/engine/capsules.rs` L453-520, 45 call sites PROD externos en 10 módulos, incluyendo `delivery_close.rs` L827/L1152 en `ee3675d0`) y `telegram_fallback::resolve_capsule_native` (`telegram_fallback.rs` L5, L12-88), enrutando `skill:git-manager` y el atajo de `tool:send-telegram-notification` en `telegram_fallback` a través de `sddia-aduana::invoke_capability` bajo Cerbero RBAC y peaje `Raw_Execution_Finished`, preservando intacta la semántica de errores y `exitCode` no-cero de git-manager.

**Por qué:** AUT-338/AUT-339 dejaron la fachada única `invoke_capability` operativa, con Cerbero, guard y peaje. El orquestador sigue invocando git-manager y el telegram de fallback por spawn ELF directo, fuera de esa aduana. Este corte retira esos atajos y unifica la invocación, sin reabrir el contrato IO de git-manager ni ampliar el blast a los otros notificadores telegram.

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Tracker | **AUT-354** (Linear) |
| Refine | `038b262d-7734-4cb9-a889-8e6be3f41067` — `verdict: refined`, `open_questions: []` |
| Clarificaciones | `clarify.md` (laudos L-*; veredicto **ok**) |
| Baseline locked | `ee3675d0`; HEAD de estabilización `ee3675d01c4c91105fa22666a6edf24e2f882e4d` |
| `execution_id` | `b07cd326-51ca-4132-95ce-1410c0e09da0` |
| Rama | `refactor/aut-354` |
| Prerrequisito | Fachada `sddia-aduana::invoke_capability` materializada; `execute-process` ya depende del crate |

## Alcance

### Incluido

- Eliminar `invoke_git_manager` e `invoke_git_manager_for` en `capsules.rs` (L453-520) y migrar los 45 call sites PROD externos de los 10 módulos locked hacia `invoke_capability` (`CapabilityKind::Skill`, `name: "git-manager"`).
- Conservar un helper fino de desempaquetado si evita duplicación, sin reintroducir spawn directo ni el identificador `invoke_git_manager`.
- Preservar semántica de errores (`Result<Value, String>`, `success` / `offline`), propagación de fallo/`exitCode` no-cero, mapeo `capsule_repo` vs `git_repo` / `repository_path`, stdin congelado de git-manager, y fallbacks/fail-soft existentes (WASM→nativo git-manager; fail-soft PPR `status`).
- Eliminar `resolve_telegram_tool` y el spawn directo en `handlers/telegram_fallback.rs`, enrutando `send-telegram-notification` por `invoke_capability` (`CapabilityKind::Tool`).
- Aplicar validación Cerbero RBAC y peaje `Raw_Execution_Finished` en las invocaciones migradas, vía la fachada.
- Cumplir P7 (balance neto no creciente en `execute-process`), `0 B` en `sddia-io`, `0` handlers nuevos, `0` casos nuevos en `match process_name`, `0` deps nuevas de infraestructura en `execute-process/Cargo.toml`, `0` cambios en `sddia-core` / `sddia-core-memory` / `lancedb-memory-adapter`.

### Fuera de alcance

- Los 3 call sites `invoke_tool_capsule_json("send-telegram-notification")`: `route_domain_core.rs:566`, `notify_humanized_pr_merged.rs:302`, `handlers/email_noise_digest.rs:440`.
- Sitios `Command::new("git")` que no pasan por `invoke_git_manager*`.
- Reabrir el enum o las claves del contrato IO congelado de git-manager.
- Diff en `SddIA/sddia-io`.
- Cualquier binario nuevo.
- Semillas Kaizen bajo `docs/todos/` por Mayeuta/Tekton/Argos.

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1** | Tras el corte, `0` coincidencias de `invoke_git_manager` bajo `SddIA/engine/` y `0` coincidencias de `resolve_capsule_native` en `SddIA/engine/execute-process/src/engine/handlers/telegram_fallback.rs`. |
|  | **Oráculo:** test `--lib` o subcomando `sddia-qa` que falle si permanece cualquiera de esos identificadores en el ámbito indicado (Dedalo declara el comando en `spec.md`). Un grep manual no es el único medio de cierre. |
| **AC-2** | Todas las invocaciones de `skill:git-manager` y la de `tool:send-telegram-notification` desde `telegram_fallback` en `execute-process` pasan por `sddia-aduana::invoke_capability`, con validación Cerbero RBAC y peaje `Raw_Execution_Finished`, sin alterar el contrato de salida ni la propagación de fallo/`exitCode` no-cero. Los 3 call sites `invoke_tool_capsule_json` citados permanecen fuera de este CA. |
|  | **Oráculo:** tests `--lib` de `execute-process` / `sddia-aduana` que cubran unwrap git-manager (`success`/`offline`/`Err`), telegram fallback (cápsula ausente, fallo, éxito) y registro de peaje/RBAC en el paso por la fachada. |
| **AC-3** | `0 B` modificados en `SddIA/sddia-io` y balance neto P7 no-creciente en `SddIA/engine/execute-process`. |
|  | **Oráculo:** diff de `SddIA/sddia-io/` vacío + recuento de líneas de `SddIA/engine/execute-process` no superior al baseline `ee3675d0`. |
| **AC-4** | `RUSTFLAGS="-Dwarnings" cargo test --manifest-path SddIA/Cargo.toml -p sddia-aduana -p execute-process -p sddia-qa --lib` pasa con `0` regresiones. |
|  | **Oráculo:** exit 0 de ese comando (el PBI nombra execute-process y sddia-aduana; las constraints añaden sddia-qa). |
| **AC-5** | `verify-compiled-capsules --json` (KA-TOR-01) pasa por invariante: `success: true`, `binary_count == crate_count`, `missing_count: 0`, `stale_count: 0`. |
|  | **Oráculo:** salida JSON del gate con esos campos. Compilación selectiva `-p execute-process -p sddia-qa` (y `-p sddia-invoke` solo si se toca `sddia-aduana`), `--manifest-path SddIA/Cargo.toml`, `CARGO_TARGET_DIR=SddIA/target`, release + debug. |

## Dependencias

- `depends_on: []`.
- Prerrequisito materializado: crate `sddia-aduana` con `invoke_capability` (AUT-338/AUT-339).
- Clarificaciones canónicas: `clarify.md`.

## Invariantes

- Contrato caller git-manager: `Result<Value, String>` con unwrap `success`/`offline`.
- Stdin congelado de git-manager intacto.
- `capsule_repo` resuelve cápsula; `git_repo` alimenta `repository_path`.
- Telegram fallback: cápsula ausente no aborta el handler por spawn; éxito exige status y `success`.
- 3 notificadores `invoke_tool_capsule_json` intactos.
- Árbol `sddia-io` intacto; P7 no creciente; cero binarios nuevos.
- Git solo vía `skill:git-manager`.
- Sin materializar PBI en `docs/todos/` (Linear).

## Ley aplicada

- Norma `features-documentation-pattern` — un `.md` por fase con frontmatter YAML mínimo.
- Proceso `refactorization`; Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
- KM / `docs/todos/`: solo `agent:cumulo` o evento `Kaizen_Alert_Required`.
- 5.º Pilar P7 «Cero Engorde».
