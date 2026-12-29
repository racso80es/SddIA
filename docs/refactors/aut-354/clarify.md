---

feature_name: aut-354
created: "2026-12-29"
process: refactorization
purpose: Estabilización de alcance Motor Ola 1b — retirar atajos ELF invoke_git_manager* y telegram_fallback::resolve_capsule_native hacia sddia-aduana::invoke_capability (AUT-354)
branch_name: refactor/aut-354
persist_ref: docs/refactors/aut-354
tracker_ref: AUT-354
pbi_ref: AUT-354
refinement_execution_id: "038b262d-7734-4cb9-a889-8e6be3f41067"
status: clarificado
mayeuta_verdict: ok
phase: mayeuta-stabilization
agents: mayeuta
norm_ref: features-documentation-pattern
related_refs: ["AUT-338", "AUT-339", "KA-TOR-01"]
project_slug: core
open_decisions: 0
execution_id: "815d72b6-dc5c-4922-8598-32e4e5464d0f"
---
# Clarificación — aut-354

Transcript Mayeuta (2026-12-29). Fase **Estabilización de alcance** del proceso `refactorization`.
Semilla de orquestación: cerrar la Ola 1b del Motor retirando `invoke_git_manager` / `invoke_git_manager_for` (`capsules.rs:453-520`, 45 call sites PROD externos en 10 módulos, incluyendo `delivery_close.rs` L827/L1152 en `ee3675d0`) y `telegram_fallback::resolve_capsule_native` (`telegram_fallback.rs:5,12-88`), enrutando `skill:git-manager` y el atajo de `tool:send-telegram-notification` en `telegram_fallback` a través de `sddia-aduana::invoke_capability` bajo Cerbero RBAC y peaje `Raw_Execution_Finished`, preservando intacta la semántica de errores y `exitCode` no-cero de git-manager. Fuera de alcance explícito: los 3 call sites de `invoke_tool_capsule_json("send-telegram-notification")` (`route_domain_core.rs:566`, `notify_humanized_pr_merged.rs:302`, `handlers/email_noise_digest.rs:440`).

No hubo diálogo interactivo con el Vértice en esta fase: la estabilización consume semilla, PBI refinado y evidencia de código. El refine-item previo cerró `open_questions: []`.

## D0 — Evidencia viva (baseline de estabilización)

| Hecho | Evidencia |
|-------|-----------|
| Tracker Linear | **AUT-354**; registro de salida de tracker (refine-item 2026-12-29T20:19Z + refactorization 20:21Z) |
| PBI refinado | ejecución `refine-item` `038b262d-7734-4cb9-a889-8e6be3f41067` (`refinement: refined`, `refined_by: mayeuta`, `verdict: refined`, `open_questions: []`) |
| Documento | `effort_est: M`; `value_class: ARQUITECTURA`; `depends_on: []`; `baseline_sha: ee3675d0` |
| Semilla persistida | `docs/refactors/aut-354/objectives.md` llegó truncada (misión cortada en «sddia-aduana::invo»; alcance = inicialización de laboratorio) |
| Git (git-manager nativo) | HEAD `ee3675d01c4c91105fa22666a6edf24e2f882e4d` = baseline PBI; `status` = `?? docs/refactors/aut-354/` |
| Fachada destino | `SddIA/engine/sddia-aduana/src/engine/invoke_capability.rs`: `invoke_capability`, `apply_pre_invoke_gates` (Cerbero RBAC condicionado), `finalize_invoke` (`thermodynamic::run`). `sddia-aduana/src/lib.rs` exporta `invoke_capability`, `CapabilityKind`, `InvokeCapabilityRequest`, `InvokeCapabilityResult`. `execute-process` ya declara path-dep `sddia-aduana`. `main.rs:8,257` importa la fachada para CLI `--tool`/`--action` |
| Atajo git-manager | `execute-process/src/engine/capsules.rs`: `invoke_git_manager` L453, delegación L458, `invoke_git_manager_for` L462-520. Stdin congelado: `operation_type`, `repository_path` (= `git_repo` canonicalizado), `operation_payload_json`. Resolución ELF/WASM en `capsule_repo`. Fallback WASM→nativo por `GIT_MANAGER_NATIVE_FALLBACK_MARKERS` (`failed to execute git`, `operation not supported`). `unwrap_git_manager_body` L211-229: `success: true` o `data.offline: true` → `Ok(data)`; resto → `Err`. El rc del subprocess se descarta (`let (stdout, stderr, _)`) |
| Inventario PROD | Confirmado en HEAD: 45 call sites externos + 1 delegación interna. accept_pr 7 (L214,218,317,397,405,420,596); agent_runtime 2 (L594,612, `_for`); capsule_seal 2 (L264,274); delivery_close 2 (L827,1152); tracker_markdown_apply 2 (L270,285, `_for`); notify_humanized_pr_merged 1 (L137); phase_capsules 12 (L750,1097,1104,1115,1120,1167,1184,1213,1227,1229,1306,1411); pull_request_review 3 (L452,455,463); route_domain_core 1 (L1595); workspace_init 13 (L100,256,270,312,329,407,416,432,441,469,815,823,850, `_for`). Imports cuentan para CA-1. Barrido de módulos restantes de `execute-process` (engine, handlers, core, forges), `sddia-aduana` y `sddia-invoke`: 0 coincidencias adicionales de `invoke_git_manager*` |
| Mapeo de repos | `workspace_init.rs` distingue `capsule_repo` vs `git_repo` en 13 sitios `_for`. El resto de call sites usa el mismo path en ambos roles |
| Fail-soft | `pull_request_review.rs` L463 trata fallo de `status` como `status_fail_soft`. Ese comportamiento de caller se preserva |
| Telegram fallback | `handlers/telegram_fallback.rs`: import L5 (`resolve_capsule_native`, `resolve_capsule_wasm`); `resolve_telegram_tool` L12-27 (nativo primero, WASM si wasmtime); spawn `Command::new` L44/L61; cápsula ausente → `Ok((false, {error}))`; `ok = status.success() && body.success != false` |
| Fuera de alcance telegram | Verificado vivo: `route_domain_core.rs:566`, `notify_humanized_pr_merged.rs:302`, `handlers/email_noise_digest.rs:440` |
| Git crudo residual | `Command::new("git")` existe en `delivery_close.rs` y `route_domain_core.rs`; no forma parte de este PBI |
| Contrato IO git-manager | Norma congelada `skill-io-git-manager-frozen` v1.2.0. Este corte no reabre el enum ni las claves de payload |
| `invoke_capability` hoy | Un solo `repo` (resolución + cwd). `payload` se serializa tal cual como stdin. `Ok(InvokeCapabilityResult {exit_code, body, toll})` incluso con `exit_code != 0`. Cerbero `validate_di_rbac` solo si `requester_policies` no está vacío y el payload declara `requires_capability`. El runtime por defecto no aplica `GIT_MANAGER_NATIVE_FALLBACK_MARKERS`. No aplica `unwrap_git_manager_body` |
| Consumidor QA | `sddia-qa` depende de `execute-process` por path; `lib.rs` no importa `invoke_git_manager*` |
| `sddia-io` | Intocable |
| Constraints de orquestación | 0 handlers nuevos; 0 casos `match process_name`; 0 deps nuevas en `execute-process/Cargo.toml`; 0 B `sddia-io`; 0 cambios `sddia-core` / `sddia-core-memory` / `lancedb-memory-adapter`; blast KA-TOR 2-3 binarios; tests `-Dwarnings` `-p sddia-aduana -p execute-process -p sddia-qa --lib`; `stop_after: [design]` |

## D1 — Matriz semilla × laudo

| Afirmación (semilla / PBI) | Laudo |
|---------------------------|-------|
| Retirar `invoke_git_manager` / `invoke_git_manager_for` | **L-GITMGR-RETIRE** / **L-INV** |
| Migrar 45 call sites PROD en 10 módulos | **L-INV** |
| Enrutar `skill:git-manager` por `invoke_capability` | **L-FACADE-GIT** |
| Retirar `telegram_fallback::resolve_capsule_native` | **L-TELEGRAM** |
| Enrutar telegram fallback por `CapabilityKind::Tool` | **L-FACADE-TG** |
| 3 call sites `invoke_tool_capsule_json` fuera de alcance | **L-TELEGRAM-OOS** |
| Cerbero RBAC + peaje `Raw_Execution_Finished` | **L-RBAC** / **L-PEAJE** |
| Semántica de errores y `exitCode` no-cero | **L-ERR** / **L-EXIT** |
| Mapeo `capsule_repo` vs `git_repo` / `repository_path` | **L-REPO** |
| Fallbacks / fail-soft existentes | **L-FALLBACK** |
| Helper fino de desempaquetado permitido | **L-HELPER** |
| P7 Cero Engorde; 0 B `sddia-io` | **L-P7** / **L-IO** |
| Constraints de orquestación | **L-HANDLERS** / **L-DEPS** / **L-CORE** / **L-QA** / **L-KA-TOR** |
| CA-1 redactado como `git grep` | **L-ORACLE** |

## D2 — Laudos de estabilización (cerrados)

| ID | Decisión |
|----|----------|
| **L-BASE** | HEAD de esta rama es `ee3675d01c4c91105fa22666a6edf24e2f882e4d`, coincidente con el `baseline_sha` locked del PBI. El crate `sddia-aduana` y la fachada `invoke_capability` ya están materializados (AUT-338/AUT-339). |
| **L-OLA** | Alcance = cierre Motor Ola 1b únicamente: retirada de los dos atajos ELF nombrados y enrutado por la fachada. Tajos posteriores quedan fuera. |
| **L-GITMGR-RETIRE** | Se eliminan las definiciones `invoke_git_manager` y `invoke_git_manager_for` en `SddIA/engine/execute-process/src/engine/capsules.rs` (L453-520), incluida la delegación interna L458. Tras el corte, el identificador `invoke_git_manager` no permanece en `SddIA/engine/`. |
| **L-INV** | Se migran los 45 call sites PROD externos confirmados en los 10 módulos locked, más imports y cualquier mención residual del identificador bajo `SddIA/engine/`. El inventario locked coincide con HEAD. |
| **L-FACADE-GIT** | Toda invocación productiva de `skill:git-manager` desde `execute-process` pasa por `sddia_aduana::invoke_capability` con `CapabilityKind::Skill` y `name: "git-manager"`. Queda prohibido reintroducir spawn directo de esa skill. |
| **L-TELEGRAM** | Se eliminan `resolve_telegram_tool`, el import de `resolve_capsule_native` y el spawn directo (`Command::new`) en `handlers/telegram_fallback.rs` (L5, L12-88). |
| **L-FACADE-TG** | La invocación de `tool:send-telegram-notification` desde `telegram_fallback` pasa por `sddia_aduana::invoke_capability` con `CapabilityKind::Tool`. |
| **L-TELEGRAM-OOS** | Los 3 call sites `invoke_tool_capsule_json("send-telegram-notification")` en `route_domain_core.rs:566`, `notify_humanized_pr_merged.rs:302` y `handlers/email_noise_digest.rs:440` permanecen intactos. |
| **L-GIT-RAW-OOS** | Los sitios `Command::new("git")` que no pasan por `invoke_git_manager*` quedan fuera de este PBI. |
| **L-RBAC** | Las invocaciones migradas quedan bajo la gobernanza Cerbero de `invoke_capability`. Hoy `apply_pre_invoke_gates` aplica `validate_di_rbac` solo con `requester_policies` no vacío y `requires_capability` en el payload; el payload congelado de git-manager no declara esa clave, y el CLI actual usa policies vacías. El *qué* exige que CA-2 (validación Cerbero RBAC) se cumpla en el paso por la fachada. Dedalo concreta el cableado en `spec.md`. Mayeuta no diseña ese mecanismo. |
| **L-PEAJE** | Cada invocación migrada registra el peaje `Raw_Execution_Finished` que emite `finalize_invoke` / `thermodynamic::run`. El peaje de proceso del orquestador permanece. Dedalo concreta cómo conviven ambos sin romper el contrato de orquestación. |
| **L-ERR** | Se preserva el contrato caller actual de git-manager: `Result<Value, String>`. `success: true` y `data.offline: true` siguen siendo `Ok` con el `data` interno. Fallo de cápsula, stdout vacío, JSON inválido o `success` distinto de true (salvo offline) siguen siendo `Err`. Un `Ok` de `invoke_capability` con fallo de git-manager no puede observarse como éxito del caller. |
| **L-EXIT** | La propagación de `exitCode` no-cero se preserva en el sentido de CA-2: un fallo de git-manager o de telegram no se coerce a éxito. Telegram conserva `ok = status.success() && body.success != false` a nivel de envelope (`notified` / `exit_code` 0|1). El atajo actual de git-manager descarta el rc del subprocess; el corte no introduce un éxito nuevo donde hoy hay `Err`. |
| **L-REPO** | Se preserva el mapeo: resolución de cápsula en `capsule_repo` (instancia Core) y operación Git sobre `git_repo` vía `repository_path` del stdin congelado. `workspace_init` sigue distinguiendo ambos paths. `InvokeCapabilityRequest` hoy expone un solo `repo`; el corte preserva ambos roles. Dedalo concreta el cableado. |
| **L-STDIN** | Se preserva el contrato stdin congelado de git-manager: `operation_type`, `repository_path`, `operation_payload_json`. Este PBI no reabre el enum ni las claves. Payloads caller existentes se conservan. |
| **L-FALLBACK** | Se preservan los fallbacks y fail-soft observables: fallback WASM→nativo de git-manager ante los markers actuales; fail-soft de `status` en PPR; cápsula telegram ausente como fallo notificado (`Ok((false, error))` hoy) y no como aborto de spawn; preferencia nativo→WASM de telegram mientras el resultado caller permanezca equivalente. Dedalo concreta dónde vive cada fallback tras el paso por la fachada. |
| **L-HELPER** | Se autoriza un helper fino de desempaquetado (`unwrap_git_manager_body` o sucesor) si evita duplicación, siempre que no reintroduzca spawn directo ni el identificador `invoke_git_manager`. |
| **L-P7** | Balance neto de líneas/atajos en `SddIA/engine/execute-process` no creciente. Sin handlers nuevos. Sin duplicar la lógica de `sddia-aduana`. |
| **L-IO** | `0 B` modificados en `SddIA/sddia-io`. |
| **L-HANDLERS** | `0` nuevos handlers en `execute-process/src/engine/handlers/`. `0` nuevos casos de negocio en `match process_name`. |
| **L-DEPS** | `0` nuevas dependencias de infraestructura en `execute-process/Cargo.toml`. La path-dep `sddia-aduana` ya existe. |
| **L-CORE** | `0` cambios en `sddia-core`, `sddia-core-memory` y `lancedb-memory-adapter`. |
| **L-QA** | Oráculo de regresión: `RUSTFLAGS="-Dwarnings" cargo test --manifest-path SddIA/Cargo.toml -p sddia-aduana -p execute-process -p sddia-qa --lib`. El PBI CA-4 nombra `execute-process` y `sddia-aduana`; las constraints de orquestación añaden `sddia-qa --lib`. Ambos quedan exigidos. |
| **L-KA-TOR** | `verify-compiled-capsules --json` (KA-TOR-01) pasa por invariante: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. La cifra de laboratorio `42/42` de las constraints es baseline esperado; el oráculo canónico es la invariante CA-5. Blast de compilación acotado a 2-3 binarios (`execute-process`, `sddia-qa`, y `sddia-invoke` solo si se toca `sddia-aduana`). |
| **L-ORACLE** | CA-1 del PBI está redactado como `git grep`. La norma `features-documentation-pattern` exige oráculo mecánico ejecutable; un grep manual no puede ser el único medio. El cierre exige `0` coincidencias de `invoke_git_manager` bajo `SddIA/engine/` y `0` de `resolve_capsule_native` en `telegram_fallback.rs`, verificadas por test `--lib` o subcomando `sddia-qa`. Dedalo declara el oráculo concreto en `spec.md`. |
| **L-NOBIN** | Este PBI no introduce ningún binario nuevo. |
| **L-GIT** | Git solo vía `skill:git-manager` / evidencia nativa. |
| **L-TRACKER** | Provider Linear **AUT-354**: sin ficheros nuevos bajo `docs/todos/`; KM/TODOs solo `agent:cumulo` / `Kaizen_Alert_Required`. |
| **L-DOC-NORM** | Artefactos de fase con frontmatter `features-documentation-pattern`; un `.md` por acción. |

## D3 — Tajos canónicos (qué, no cómo)

| Tajo | Contenido estabilizado |
|------|------------------------|
| **T1** | Retirar definiciones **L-GITMGR-RETIRE** y migrar el inventario **L-INV** hacia **L-FACADE-GIT**, preservando **L-ERR** / **L-EXIT** / **L-REPO** / **L-STDIN** / **L-FALLBACK** / **L-HELPER**. |
| **T2** | Retirar el atajo telegram **L-TELEGRAM** y enrutar por **L-FACADE-TG**, preservando el contrato caller del handler y **L-TELEGRAM-OOS**. |
| **T3** | Hacer efectiva la gobernanza **L-RBAC** y el peaje **L-PEAJE** en las invocaciones migradas. |
| **T4** | Cumplir **L-P7** / **L-IO** / **L-HANDLERS** / **L-DEPS** / **L-CORE** / **L-GIT-RAW-OOS**. |
| **T-close** | Oráculos **L-ORACLE** + **L-QA** + **L-KA-TOR** + `validacion.md` APTO. |

## D4 — Preguntas abiertas → cerradas

| # | Pregunta | Resolución |
|---|----------|------------|
| 1 | ¿El inventario locked de 45 PROD / 10 módulos sigue vigente en HEAD? | Sí. Recuento vivo coincide, incluidos `delivery_close.rs` L827/L1152 y `route_domain_core.rs` L1595 (**L-INV**). |
| 2 | ¿Hay call sites `invoke_git_manager*` fuera de esos 10 módulos? | En el barrido de `execute-process` (engine/handlers/core/forges), `sddia-aduana` y `sddia-invoke` no aparecieron coincidencias adicionales. CA-1 cubre todo `SddIA/engine/` (**L-ORACLE**). |
| 3 | ¿`invoke_capability` puede devolver `Ok` con `exit_code != 0` y eso rompería a los callers? | El contrato caller de git-manager sigue siendo `Result<Value, String>` vía unwrap; un fallo no puede observarse como éxito (**L-ERR** / **L-EXIT**). Dedalo concreta el adaptador. |
| 4 | ¿`capsule_repo` ≠ `git_repo` cabe en el `repo` único de la fachada? | El *qué* exige preservar ambos roles y `repository_path` (**L-REPO** / **L-STDIN**). Dedalo concreta el cableado. |
| 5 | ¿El fallback WASM→nativo de git-manager desaparece al pasar por la fachada? | No. Los fallbacks/fail-soft observables se preservan (**L-FALLBACK**). Dedalo concreta dónde viven. |
| 6 | ¿Pasar por `invoke_capability` basta para Cerbero RBAC? | CA-2 exige validación Cerbero. La fachada actual solo evalúa RBAC bajo policies + `requires_capability`. El corte deja las invocaciones migradas bajo esa gobernanza (**L-RBAC**). Dedalo concreta el cableado. |
| 7 | ¿El peaje por cada git call duplica el peaje de proceso? | Cada invocación migrada registra el peaje de la fachada; el peaje de proceso permanece (**L-PEAJE**). Dedalo concreta la convivencia. |
| 8 | ¿Se migran también los 3 `invoke_tool_capsule_json` de telegram? | No (**L-TELEGRAM-OOS**). |
| 9 | ¿Se erradican los `Command::new("git")` residuales? | Quedan fuera de este PBI (**L-GIT-RAW-OOS**). |
| 10 | ¿CA-1 se cierra con grep manual? | No. Hace falta oráculo mecánico (**L-ORACLE**). |
| 11 | ¿CA-4 incluye `sddia-qa`? | El PBI nombra execute-process y sddia-aduana; las constraints añaden sddia-qa `--lib`. Ambos quedan exigidos (**L-QA**). |
| 12 | ¿Se permite un helper de unwrap? | Sí, helper fino sin spawn ni identificador `invoke_git_manager` (**L-HELPER**). |
| 13 | ¿Hace falta tocar `sddia-aduana`? | El *qué* no lo prohíbe si hace falta para preservar repo/fallback/RBAC/peaje sin reintroducir spawn. Constraints: compilar `sddia-invoke` solo si se toca aduana. Dedalo decide en `spec.md`. |
| 14 | ¿Cuerpo Linear / semilla truncada bloquean? | El PBI refinado materializado y la evidencia de código bastan. |
| 15 | ¿`stop_after: [design]` reduce el alcance de requisitos? | No. Esta fase estabiliza el corte completo; la orquestación de esta ejecución se detiene tras diseño. |

## D5 — Bloqueadores

- Ninguno documental. Riesgo de forja (de requisitos cerrado): cableado Cerbero cuando la fachada hoy condiciona RBAC; preservación de `capsule_repo`/`git_repo` con un solo `repo` en la request; fallback WASM→nativo ausente en el runtime por defecto de la fachada; adaptación `InvokeCapabilityResult` → `Result<Value, String>` sin perder offline/`Err`; peaje por invocación. Dedalo los cierra en `spec.md` bajo **L-RBAC** / **L-REPO** / **L-FALLBACK** / **L-ERR** / **L-PEAJE**.
- `execute-process` ya depende de `sddia-aduana`; el corte no requiere dep nueva.

## D6 — Veredicto

**ok** — Alcance estabilizado. El *qué* queda cerrado: retirar `invoke_git_manager*` y el atajo nativo de `telegram_fallback`; enrutar `skill:git-manager` y el telegram de ese handler por `sddia-aduana::invoke_capability` bajo Cerbero RBAC y peaje `Raw_Execution_Finished`; preservar errores, `exitCode` no-cero, mapeo de repos, stdin congelado y fallbacks/fail-soft; dejar intactos los 3 call sites `invoke_tool_capsule_json` y `sddia-io`. Cero preguntas bloqueantes. Handoff a Dedalo.
