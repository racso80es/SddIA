---

feature_name: aut-354
created: "2026-12-29"
process: refactorization
purpose: "Spec técnica — retirar atajos ELF invoke_git_manager* y telegram_fallback::resolve_capsule_native hacia sddia-aduana::invoke_capability (AUT-354; Motor Ola 1b)"
base: main
branch_name: refactor/aut-354
persist_ref: docs/refactors/aut-354
tracker_ref: AUT-354
pbi_ref: AUT-354
refinement_execution_id: "038b262d-7734-4cb9-a889-8e6be3f41067"
scope: "execute-process git-manager + telegram_fallback; sddia-aduana RBAC cápsula + fallback WASM git-manager; sddia-io intacto"
agent: dedalo
phase: diseno-refactor
status: design-ready
norm_ref: features-documentation-pattern
related_refs: ["AUT-338", "AUT-339", "KA-TOR-01"]
project_slug: core
execution_id: "815d72b6-dc5c-4922-8598-32e4e5464d0f"
---
# Especificación técnica — aut-354 (`AUT-354`)

Decisiones bloqueadas: laudos `L-*` de `clarify.md`. Esta spec fija el cómo: adaptador git-manager, cableado Cerbero/peaje/repos/fallback, retirada telegram y oráculos. El alcance permanece el de Mayeuta. Baseline HEAD de diseño: `ee3675d01c4c91105fa22666a6edf24e2f882e4d`. Fachada `invoke_capability` presente (AUT-338/AUT-339). Atajos `invoke_git_manager*` y spawn telegram **presentes**.

## 0. Inventario de evidencia (HEAD diseño)

| Hecho | Evidencia |
|-------|-----------|
| Git (git-manager nativo) | `status` = `?? docs/refactors/aut-354/` + `?? docs/audits/AUT-354.md` |
| Fachada | `sddia-aduana/src/engine/invoke_capability.rs`: un `repo`; `Ok` con `exit_code != 0`; RBAC DI solo si `requester_policies` no vacío **y** `payload.requires_capability`; `finalize_invoke` → `thermodynamic::run`; runtime default **sin** `GIT_MANAGER_NATIVE_FALLBACK_MARKERS` |
| Spawn cwd | `sddia-aduana/.../capsules.rs::invoke_capsule_subprocess` hace `current_dir(repo)` |
| Atajo git | `execute-process/.../capsules.rs` L211-229 unwrap; L453-520 spawn; `prefer_wasm=true`; rc subprocess descartado; stdin `operation_type` / `repository_path` / `operation_payload_json` |
| Inventario PROD | 45 call sites externos + delegación interna; 10 módulos locked (Mayeuta L-INV). `workspace_init` usa `_for`; el resto iguala ambos paths salvo `agent_runtime` / `tracker_markdown_apply` (`_for`) |
| Telegram | `telegram_fallback.rs` L5, L12-88: nativo→WASM; cápsula ausente `Ok((false, {error}))`; `ok = status.success() && body.success != false` |
| Fuera de alcance | `invoke_tool_capsule_json("send-telegram-notification")` en `route_domain_core.rs:566`, `notify_humanized_pr_merged.rs:302`, `handlers/email_noise_digest.rs:440` |
| Contextos proceso | `feature`/`bug-fix`/`refactorization`/`accept-pr`/`pull-request-review`/`tracker-markdown-apply` incluyen `source-control`. `delivery-close-cycle` y `route-domain-event` declaran solo `ecosystem-evolution` y **sí** invocan git-manager desde handlers nativos |
| Genoma cápsula | `skill:git-manager` `context: source-control`; `tool:send-telegram-notification` `context: ecosystem-evolution` |
| CLI fachada | `execute-process --tool` y `sddia-invoke` pasan `requester_policies` vacías |
| `sddia-invoke` | path-dep `sddia-aduana` → recompilar si se toca aduana (L-KA-TOR) |
| Consumidor QA | `sddia-qa` importa `execute_process::*`; no importa `invoke_git_manager*` |
| `sddia-io` | intocable |

## 1. Principio rector

```text
sddia-aduana     →  invoke_capability + Cerbero contexto de cápsula + fallback WASM→nativo git-manager
execute-process  →  helper fino unwrap/adaptador; 0 spawn git-manager; telegram_fallback vía fachada
sddia-qa         →  sigue importando execute_process::*; oráculos --lib + verify-compiled-capsules
sddia-io         →  árbol intacto
```

Grafo permitido: `sddia-qa → execute-process → sddia-aduana`. Prohibido `sddia-aduana → execute-process`. Cero deps nuevas en `execute-process/Cargo.toml`.

## 2. Decisiones de cableado (cierre Dedalo)

### 2.1 D-REPO — `capsule_repo` vs `git_repo` (L-REPO / L-STDIN)

`InvokeCapabilityRequest.repo` = **`capsule_repo`** (resolución ELF/WASM, env, cwd del subprocess, Cerbero, peaje).

Stdin congelado construido en el helper, **sin claves nuevas**:

```json
{
  "operation_type": "<op>",
  "repository_path": "<git_repo canonicalizado o path original>",
  "operation_payload_json": <payload caller>
}
```

`workspace_init` conserva la distinción `capsule_repo` ≠ `git_repo`. El resto de call sites sigue pasando el mismo path en ambos roles. Prohibido usar `git_repo` como `req.repo` (rompería la resolución de cápsula en instancia Core).

### 2.2 D-ERR / D-EXIT — adaptador `InvokeCapabilityResult` → `Result<Value, String>` (L-ERR / L-EXIT / L-HELPER)

Helper sucesor **sin** identificador `invoke_git_manager`:

```rust
pub fn skill_git_invoke(capsule_repo: &Path, operation_type: &str, payload: &Value) -> Result<Value, String>;
pub fn skill_git_invoke_for(capsule_repo: &Path, git_repo: &Path, operation_type: &str, payload: &Value) -> Result<Value, String>;
```

Pipeline del helper:

1. `boot_aduana_ports()`.
2. Construir stdin §2.1.
3. `invoke_capability` (`CapabilityKind::Skill`, `name: "git-manager"`, `prefer_wasm: true`, policies §2.4, peaje §2.5).
4. `Err` de fachada (cápsula ausente, `StaleHash`, Cerbero, spawn) se propaga como `Err(String)`.
5. `Ok(res)`: **no** convertir `res.exit_code != 0` en éxito ni en fallo adicional. El caller sigue viendo `unwrap_git_manager_body(&res.body)`.
6. `unwrap_git_manager_body` (o sucesor homónimo) permanece: `success: true` o `data.offline: true` → `Ok(data)`; resto → `Err` con `error` o `"git-manager failed"`.

Paridad de mensajes:

| Hoy | Tras el corte |
|-----|----------------|
| stdout vacío → `Err(stderr)` o `"git-manager sin salida"` | fachada body `{success:false, error}` → unwrap `Err`; si `error` es `"cápsula sin salida"`, reescribir a `"git-manager sin salida"` |
| JSON inválido → `Err` parse | fachada body `{success:false, error}` → unwrap `Err` |
| `success != true` (salvo offline) → `Err` | igual |
| rc subprocess descartado | igual: no leer `res.exit_code` para el `Result` caller |

Un `Ok` de fachada con fallo git-manager **no** puede observarse como éxito del caller.

Call sites: sustituir el nombre; firmas caller (`Result<Value, String>`) intactas. Fail-soft PPR `status` (`pull_request_review.rs` L463) permanece en el caller.

### 2.3 D-FALLBACK — WASM→nativo git-manager y nativo→WASM telegram (L-FALLBACK)

**Git-manager.** El runtime default de la fachada hoy no aplica `GIT_MANAGER_NATIVE_FALLBACK_MARKERS` (`failed to execute git`, `operation not supported`) y no expone stderr crudo al caller. El fallback vive **dentro** de `DefaultCapsuleRuntime::resolve_and_spawn` cuando `name == "git-manager"`:

1. Resolver con `prefer_wasm` del request (helper pasa `true`).
2. Si kind resuelto es `wasm`: spawn WASM; blob `stderr + stdout`.
3. Si el blob contiene un marker **y** existe nativo (`resolve_capsule_native`, misma semántica actual, no `*_checked`): re-spawn nativo y devolver ese resultado.
4. Si stdout vacío, markers en stderr y nativo presente: mismo reintento nativo.
5. Si stdout vacío sin fallback: body de fallo actual de la fachada; el helper aplica §2.2.
6. Camino nativo directo: sin cambio.

Prohibido reintroducir spawn de git-manager en `execute-process`.

**Telegram.** Helper del handler: `prefer_wasm: false` (nativo primero; la fachada cae a WASM si no hay nativo). Equivale a la preferencia actual. Cápsula ausente: la fachada devuelve `Err`; el handler mapea a `Ok((false, {"error": "cápsula send-telegram-notification no encontrada"}))` y **no** aborta `run`. Éxito: `ok = (exit_code == 0) && body.success != false`. Fallo de tool: `Ok((false, body))` con envelope `exit_code` 0|1 del proceso intacto.

### 2.4 D-RBAC — Cerbero en el paso por la fachada (L-RBAC)

El stdin congelado de git-manager **no** puede llevar `requires_capability`. El gate DI actual no cubre CA-2.

Extender `apply_pre_invoke_gates` **después** del bloque DI existente:

- Si `requester_policies` está vacío: no-op (CLI `--tool` / `sddia-invoke` actuales).
- Si no está vacío: Cerbero de **contexto de cápsula**, independiente del payload:
  1. Entidad `skill:{name}` / `tool:{name}` revocada → deny `CERBERO_ENTITY_REVOKED` + DLQ.
  2. Leer `context` del genoma `SddIA/skills|{tools}/{name}.md`.
  3. Allow si algún contexto de la cápsula ∈ `requester_policies` (misma regla que `provider_allowed_for_requester`).
  4. Deny → `CERBERO_RBAC_DENIED` + DLQ; **sin** spawn.

Kind SSOT Cerbero (`validate_kind_ssot`) permanece.

El helper de `execute-process` **siempre** pasa policies no vacías:

```text
policies = resolve_requester_policies(proceso activo, process_inputs)
         ∪ context[] del genoma de la cápsula invocada
```

`run_process` instala un ámbito thread-local `{process_name, process_def, process_inputs}` al entrar y lo libera al salir (incluye handlers nativos: DCC, `route-domain-event`, telegram, tracker, executor genérico).

Si no hay ámbito (CLI `--seal-capsules`, tests `--lib` que llaman git sin `run_process`): policies = `context[]` del genoma de la cápsula. El grant de runtime del orquestador preserva DCC y `route-domain-event`, cuyos `context` no incluyen `source-control`.

Tests CA-2 llaman la fachada **directamente**:

- policies `["filesystem-ops"]` + `git-manager` → deny, 0 spawn.
- policies `["source-control"]` + `git-manager` → allow (doble runtime).
- policies `["ecosystem-evolution"]` + `send-telegram-notification` → allow.
- policies vacías → no aplica este gate (compat CLI).

### 2.5 D-PEAJE — `Raw_Execution_Finished` sin PEC anidado (L-PEAJE)

Cada invocación migrada pasa por `finalize_invoke` → `thermodynamic::run` → evento `Raw_Execution_Finished`.

Convivencia con el peaje de proceso:

| Campo request | Valor en llamadas anidadas |
|---------------|----------------------------|
| `process_name` | proceso activo o `"execute-process"` |
| `process_inputs` | `{}` (sin `correlation_id`) |
| `workspace_path` | `None` |
| `execution_id` | `None` |

Así `thermodynamic::run` emite telemetría `Raw_Execution_Finished` y **no** emite `Process_Execution_Completed` (PEC exige `workspace_path` o `correlation_id`). El peaje de proceso al cierre del orquestador permanece intacto. Fail-soft de I/O de peaje no altera el `Result` caller.

### 2.6 D-TOUCH-ADUANA

Sí se toca `sddia-aduana` (§2.3 fallback + §2.4 RBAC cápsula). Blast KA-TOR: `execute-process`, `sddia-qa`, **y** `sddia-invoke`. Cero cambios en `sddia-core` / `sddia-core-memory` / `lancedb-memory-adapter`.

## 3. T1 — retirar `invoke_git_manager*` (L-GITMGR-RETIRE / L-INV / L-FACADE-GIT)

Eliminar en `capsules.rs` las fn `invoke_git_manager` e `invoke_git_manager_for` (L453-520), incluida la delegación L458. Conservar `unwrap_git_manager_body` y constantes de markers si el fallback de aduana las reutiliza; si el fallback vive solo en aduana, las constantes de `execute-process` se eliminan (P7).

Migrar imports y 45 call sites de los 10 módulos a `skill_git_invoke` / `skill_git_invoke_for` (mismos argumentos). Tras el corte, el identificador `invoke_git_manager` no permanece bajo `SddIA/engine/`.

`resolve_capsule_native` reexportado en `capsules.rs` **puede** permanecer: CA-1 solo exige 0 coincidencias de ese identificador en `telegram_fallback.rs`.

## 4. T2 — telegram_fallback (L-TELEGRAM / L-FACADE-TG / L-TELEGRAM-OOS)

Eliminar `resolve_telegram_tool`, import `resolve_capsule_native` / `resolve_capsule_wasm`, `Command::new` y spawn wasmtime/nativo en `handlers/telegram_fallback.rs`.

`invoke_send_telegram_notification` llama `invoke_capability` `CapabilityKind::Tool`, payload `{ "message": ... }` (contrato actual del handler; no ampliar claves). Policies y peaje: §2.4 / §2.5.

Los 3 call sites `invoke_tool_capsule_json("send-telegram-notification")` **no** se modifican.

## 5. T3 — gobernanza (L-RBAC / L-PEAJE)

Materializar §2.4 y §2.5. `sddia-invoke` recompila por path-dep; su CLI con policies vacías no cambia de comportamiento.

## 6. T4 — invariantes de talla (L-P7 / L-IO / L-HANDLERS / L-DEPS / L-CORE / L-GIT-RAW-OOS)

- Recuento de líneas de `SddIA/engine/execute-process` (`.rs` + `Cargo.toml`) ≤ baseline Ola 0.
- `SddIA/sddia-io/` diff vacío.
- 0 handlers nuevos; 0 casos nuevos en `match process_name`; 0 deps nuevas en `execute-process/Cargo.toml`.
- `Command::new("git")` residual en `delivery_close.rs` / `route_domain_core.rs` / PPR restore: fuera de alcance; no erradicar en este PBI.

## 7. Corpus mutable (cerrado)

**Aduana:**

- `SddIA/engine/sddia-aduana/src/engine/invoke_capability.rs` (RBAC cápsula, fallback git-manager, tests)
- `SddIA/engine/sddia-aduana/src/engine/cerbero_di_rbac.rs` solo si hace falta exportar allow de contexto; preferir reutilizar helpers existentes

**Orquestador:**

- `SddIA/engine/execute-process/src/engine/capsules.rs`
- los 10 módulos de call sites (`accept_pr`, `agent_runtime`, `capsule_seal`, `delivery_close`, `handlers/tracker_markdown_apply`, `notify_humanized_pr_merged`, `phase_capsules`, `pull_request_review`, `route_domain_core`, `workspace_init`)
- `handlers/telegram_fallback.rs`
- `engine/mod.rs::run_process` (ámbito thread-local; **sin** nuevos brazos `match` de negocio)

**Docs:** `docs/refactors/aut-354/**`

**Prohibido mutar:** `SddIA/sddia-io/**`, los 3 `invoke_tool_capsule_json` telegram, enum/claves git-manager, `docs/todos/**`, genoma de cápsulas a mano, `sddia-qa/Cargo.toml`, binarios nuevos.

`sddia-qa` fuentes: mutación solo si un import deja de compilar (no esperado).

## 8. Oráculos mecánicos (Ola 0 obligatoria)

Captura: `docs/refactors/aut-354/oracle-red.log` **antes** de mutar código productivo (`KZ-PRM-01`). Canal tests: `SddIA/target/{debug,release}/sddia-qa run-cargo-test` vía `skill:shell-executor`. Git: solo `skill:git-manager`.

| ID | Criterio | Oráculo mecánico | Rojo / baseline Ola 0 |
|----|----------|-------------------|------------------------|
| **AC-1** | 0 `invoke_git_manager` bajo `SddIA/engine/`; 0 `resolve_capsule_native` en `telegram_fallback.rs` | `sddia-qa run-cargo-test --json -- -p execute-process --lib aut354_ac1_retired_shortcuts` — test recorre `SddIA/engine/**/*.rs` (aguja construida; el scan ignora el propio test). Falla si hay coincidencia productiva | Hoy el test **falla** (identificadores presentes) |
| **AC-2** | git-manager y telegram fallback vía `invoke_capability` + Cerbero + peaje; errores/`exitCode` preservados; 3 call sites OOS intactos | `--lib` `execute-process`: unwrap success/offline/Err; telegram ausente/fallo/éxito; `--lib` `sddia-aduana`: deny RBAC sin spawn; allow con contexto; toll presente en resultado de doble; fallback markers con runtime doble. Test de fuentes: los 3 OOS siguen conteniendo `invoke_tool_capsule_json` | Hoy no existen esos tests; gate RBAC cápsula ausente |
| **AC-3** | 0 B `sddia-io`; P7 no creciente | `skill:git-manager` `diff_name_only` acotado a `SddIA/sddia-io/` vacío + test `--lib` `aut354_ac3_p7_line_budget` con constante = recuento Ola 0 | Ola 0 registra el recuento en `oracle-red.log` |
| **AC-4** | 0 regresiones `-Dwarnings` | `RUSTFLAGS="-Dwarnings"` + `sddia-qa run-cargo-test --json -- -p sddia-aduana -p execute-process -p sddia-qa --lib` exit 0 | Baseline `--lib` de los tres crates |
| **AC-5** | KA-TOR-01 | Rebuild+sello `execute-process`, `sddia-qa`, `sddia-invoke` (aduana tocada), release+debug, `CARGO_TARGET_DIR=SddIA/target`, `-p` selectivo. `verify-compiled-capsules --json` → `success: true`, `binary_count == crate_count`, `missing_count: 0`, `stale_count: 0` | Drift si se muta sin reseal |

CA-1 del PBI menciona `git grep`; el oráculo de cierre es el test `--lib` AC-1. Un grep manual no cierra.

Comando canónico de regresión (constraints):

```text
RUSTFLAGS="-Dwarnings" cargo test --manifest-path SddIA/Cargo.toml -p sddia-aduana -p execute-process -p sddia-qa --lib
```

Invocación runtime: binario `sddia-qa run-cargo-test` (Cerbero no abre `cargo`/`git` crudos en la forja).

## 9. Viabilidad RBAC (ejecutor Tekton)

`target_executor_rbac.allowed_policies` alineado a `agent:tekton`: `ecosystem-evolution`, `filesystem-ops`, `source-control`, `system-operations`, `chaos-engineering`, `tracker-operations`.

Proceso padre `refactorization`: `ecosystem-evolution`, `filesystem-ops`, `source-control`.

| Cápsula en blueprint | Context | Cruce |
|----------------------|---------|-------|
| `agent:tekton` | policies propias | OK |
| `skill:git-manager` | `source-control` | OK |
| `skill:filesystem-manager` | `filesystem-ops` | OK |
| `skill:shell-executor` | `system-operations` | OK vía Tekton para `sddia-qa` / cargo canónico |
| `agent:argos` | fase Verificación | fuera de forja Dedalo |

El blueprint **no** declara `tool:sddia-qa`. Git solo `skill:git-manager`.

Cruce de las invocaciones **migradas** (producto, no forja): ver §2.4.

## 10. Fuera de alcance

- 3 call sites `invoke_tool_capsule_json("send-telegram-notification")`.
- `Command::new("git")` que no pasan por el atajo retirado.
- Reabrir IO congelado de git-manager.
- Diff `SddIA/sddia-io`.
- Binario nuevo; `docs/todos/` desde Dedalo/Tekton/Argos.
- Ampliar RBAC a CLI con policies vacías.

## 11. Criterios de Done de diseño

- [x] `objectives.md` + `clarify.md` consumidos sin reabrir laudos.
- [x] D-REPO / D-ERR / D-EXIT / D-FALLBACK / D-RBAC / D-PEAJE / D-TOUCH-ADUANA cerrados.
- [x] Oráculos AC-1..AC-5 con comando ejecutable.
- [x] `plan.md` con Ola 0 + tareas atomizables.
