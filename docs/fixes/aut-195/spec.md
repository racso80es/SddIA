---
feature_name: aut-195
created: "2026-12-31"
process: bug-fix
branch_name: fix/aut-195
persist_ref: docs/fixes/aut-195
tracker_ref: AUT-195
pbi_ref: AUT-195
execution_id: "54330caa-960b-4514-9485-dc0387ea5618"
agent: dedalo
status: designed
effort_est: S
value_class: BLINDAJE
---

# Spec — AUT-195: git-manager enmascara fallos de git en el sobre exterior

## Problema

`SddIA/skills/git-manager/src/main.rs`, `fn ok(data, git_exit)` construye un objeto interno correcto
(`success: git_exit == 0`, `exitCode: git_exit`, `error` = `errorSummary`) pero lo emite con
`sddia_io::emit_success(Some(out))`, que **fija** `success: true`, `exitCode: 0` y `process::exit(0)`
(`SddIA/sddia-io/src/lib.rs` L197-206). Resultado para las 12 operaciones
(`status`, `checkout`, `commit`, `push`, `pull`, `fetch`, `branch_list`, `get_last_commit`, `merge`,
`delete_branch`, `diff_name_only`, `commit_summary`):

```json
{"success":true,"exitCode":0,"result":{"success":false,"exitCode":1,"data":{...},"error":"..."}}
```

con código OS 0. Cualquier consumidor que mire sólo el sobre exterior o el código de proceso
(shell, hooks, `sddia-invoke`, peaje/telemetría de aduana) ve éxito ante un rechazo de
pre-commit/pre-push, merge con conflicto, push rechazado, ref inexistente, etc.

El test de integración `tests/commit_summary.rs::commit_summary_root_commit_inner_failure` **codifica
el bug** (`assert_eq!(code, 0, "envelope always 0 on emit_success")`).

## Causa raíz

`sddia-io` sólo ofrece `emit_success` (siempre 0) y `emit_error` (descarta `result`). No existe
primitiva pública para emitir un fallo **con** `result`; el helper privado `emit()` ya hace lo correcto
(`println!` + `process::exit(response.exit_code)`).

## Diseño del fix

1. **`sddia-io` (aditivo, sin romper API):** exponer
   `pub fn emit_response<T: Serialize>(response: &SddiaResponse<T>)` delegando en el `emit` privado.
   `emit_success` / `emit_error` no cambian.
2. **`git-manager`:**
   - Nueva función pura `fn envelope(data: Value, git_exit: i32) -> SddiaResponse<Value>` (testeable sin
     `exit`):
     - `inner` = objeto actual (`success`, `exitCode: git_exit`, `data`, `error` si fallo) — **sin cambios**.
     - Éxito (`git_exit == 0`): `success: true`, `exit_code: 0`, `result: Some(inner)`, `error/feedback: None`.
     - Fallo: `success: false`, `exit_code: git_exit`, `result: Some(inner)`,
       `error` = `feedback` = `errorSummary` como string (fallback `"git exited with non-zero status"`,
       también si `errorSummary` es `null` o no-string).
   - `fn ok` pasa a `emit_response(&envelope(data, git_exit))`.
   - Código OS: `exit_code` del sobre = `git_exit`; si `git_exit` no está en `1..=255` y ≠ 0 se emite
     `exit_code` JSON = `git_exit` pero el proceso sale con `1` (evita truncado a 0 en `exit(256)`).
     Implementación sugerida: `os_exit_code(git_exit) -> i32` pura + `println!`/`process::exit` locales
     si `emit_response` no permite separar ambos valores; preferible mantener `exitCode` JSON == código OS
     en el caso normal (`1..=255`), que es el 100 % de salidas reales de `git` (`status.code()` `None` ya
     se mapea a `1` en `run_git`).
3. **Fuera de alcance:** errores de validación (`fail()` → `emit_error`, ya no-cero); semántica de qué ops
   cuentan como fallo (se respeta el `code` que devuelve `handle`); `_s_code` ignorado en
   `commit_summary` (no altera el sobre).

## Compatibilidad de consumidores (verificado)

| Consumidor | Comportamiento tras fix |
|---|---|
| `execute-process/src/engine/capsules.rs::unwrap_git_manager_body` | Lee `result.success`/`result.error` (o el cuerpo fusionado por `unwrap_tool_envelope`, que ya se activa porque `result` contiene `error`). Sin cambio funcional. |
| `capsules.rs::finalize_capsule_body` | Toma `exitCode` del sobre → ahora ≠ 0 en fallo (coherente con `success:false`). |
| `sddia-aduana/.../invoke_capability.rs::capsule_result_from_stdio` | Parsea `stdout` con independencia de `rc`; `result` se conserva. El peaje pasa a registrar `success=false` real (efecto deseado). |
| Camino WASM (`wasmtime` CLI subprocess) | `proc_exit(n)` → código `n`; `println!` vuelca línea antes de salir. Fallback nativo sólo por marcadores, no por `rc`. |
| `sddia-workspace-server` `git_status` | Recibe `(Value, i32)`; en fallo verá `rc ≠ 0` con cuerpo íntegro. |

Riesgo residual a vigilar por Tekton/Argos: llamadores que trataban fallos "blandos" esperados
(p. ej. `delete_branch` previo a recrear rama en `workspace_init`, `show-ref`/probes) sólo vía
`result.success` siguen funcionando; si alguno exigía `rc == 0` para leer el cuerpo, aflorará en la suite
`execute-process` (no se encontró ninguno con `exit_code != 0` en los consumidores git-manager).

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| AC-1 | Con `git_exit != 0`, el sobre exterior tiene `success:false`, `exitCode: git_exit` y `error` (string) = `errorSummary` o fallback. |
| AC-2 | `result` se preserva íntegro en el sobre exterior en fallo y en éxito (`result.success`, `result.exitCode`, `result.data`, `result.error`). |
| AC-3 | Código de proceso OS ≠ 0 cuando `git_exit != 0` (igual a `git_exit` si `1..=255`, `1` en otro caso); `0` cuando `git_exit == 0`. |
| AC-4 | Con `git_exit == 0` el sobre es idéntico al actual (`success:true`, `exitCode:0`, sin `error`). |
| AC-5 | Tests unitarios en `git-manager` sobre `envelope`/`os_exit_code`: éxito, fallo con `errorSummary` string, fallo con `errorSummary: null` (fallback), `git_exit` fuera de rango. |
| AC-6 | Tests de integración (binario `CARGO_BIN_EXE_git-manager`) que cubren fallo real de git: `get_last_commit` con ref inexistente y `commit` rechazado por hook `pre-commit` (`exit 1`) en repo temporal → `code != 0`, `/success == false`, `/result/success == false`, `/result/data/gitStderr` presente. Un caso éxito (`status`) → `code == 0`. |
| AC-7 | `commit_summary_root_commit_inner_failure` actualizado: `assert_ne!(code, 0)`, `/success == false`, `/result/success == false`. |
| AC-8 | `cargo test -p git-manager` y `cargo test -p sddia-io` verdes; suite de `execute-process` sin regresiones atribuibles. |

## Alcance (archivos)

- `SddIA/sddia-io/src/lib.rs` — `pub fn emit_response` (+ test de serialización si procede).
- `SddIA/skills/git-manager/src/main.rs` — `envelope`, `os_exit_code`, `ok`; tests unitarios.
- `SddIA/skills/git-manager/tests/commit_summary.rs` — corregir AC-7.
- `SddIA/skills/git-manager/tests/envelope_failure.rs` (nuevo) — AC-6.
- Recompilar cápsula nativa (`SddIA/target/release/git-manager`) y WASM si el pipeline lo exige.

## Evidencia de diagnóstico

- `fn ok` + `emit_success`: `SddIA/skills/git-manager/src/main.rs` L13-24; `SddIA/sddia-io/src/lib.rs` L197-228.
- Test que fija el bug: `SddIA/skills/git-manager/tests/commit_summary.rs` (último test).
- No se localizó un fichero `AUT-195` en el repo piloto (sólo `objectives.md`/`async_inputs.json`); la spec
  se basa en la semilla del PBI y la lectura del código.
