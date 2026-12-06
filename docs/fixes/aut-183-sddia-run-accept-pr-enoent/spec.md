---
feature_name: aut-183-sddia-run-accept-pr-enoent
created: "2026-12-06"
process: bug-fix
phase: design
branch_name: fix/aut-183-sddia-run-accept-pr-enoent
persist_ref: docs/fixes/aut-183-sddia-run-accept-pr-enoent
document_id: PBI-CORE-SDDIA-RUN-ACCEPT-PR-ENOENT
tracker_ref: AUT-183
related:
  - AUT-169
  - AUT-178
execution_id: "1f1aec78-2295-40e3-9ebe-26dd491cb71d"
priority: medium
effort_est: S
value_class: FRICCION
head_witness: "883e383a"
refine_execution_id: "07af119e-2d7b-44ec-ac82-5a991246d76b"
---

# Spec — AUT-183 `sddia-run.sh --process accept-pr` ENOENT

## Misión

Restaurar la uniformidad del lanzador canónico `./sddia-run.sh` para `--process accept-pr` con `--inputs-file` bajo `/tmp/`, de modo que con `SDDIA_ALLOW_STALE_RUNTIME=0` resuelva y ejecute el mismo orquestador operable que el control+ release, sin devolver `OrchestratorEnvelope` `success: false` / `exitCode: 1` / `error: "No such file or directory (os error 2)"` antes de arrancar fases.

## Diagnóstico (causa raíz)

Testigos: cierres `AUT-169` / `AUT-178`; refine `07af119e…`; EXEC posterior `f4d260dc-877b-4ca7-b6c8-e8df63c6bb18` (release directo → fases `executed`, `status_code: 0`); HEAD `883e383a`.

| Pieza | Hecho |
|-------|--------|
| Wrapper | `sddia-run.sh` L1–L7: `REPO_ROOT` → `source sddia_shell_lib.sh` → `_sddia_resolve_orchestrator` → `exec "$SDDIA_EXECUTE_PROCESS_BIN" "$@"`. **No** llama `_sddia_discard_foreign_orchestrator_pin`, `_sddia_load_vault` ni `_sddia_augment_operator_path`. |
| Pin env | Si `SDDIA_EXECUTE_PROCESS_BIN` está definido, `_sddia_resolve_orchestrator` (L34–L41) lo reutiliza sin aduana F-DEP-09 (pin foráneo). `start-sddia.sh` sí descarta pin foráneo en el camino hermético. |
| mtime | Sin pin: compara `target/debug/execute-process` vs `target/release/execute-process` y elige **debug** si `mtime(debug) > mtime(release)` (F-DEP-07, L49–L58). Ambos ELFs coexisten en lab → wrapper ≠ control+ release. |
| Control+ A | `SddIA/target/release/execute-process` + mismos args → `exitCode: 0`. |
| Control+ B | `./sddia-run.sh --tool …` OK → cwd / `find_repo_root` / exec del binario resuelto **funcionan**; la divergencia es binario elegido × rama `--process`. |
| Envelope | `--process` → `run_main` → `OrchestratorEnvelope::failure(e, 1)` (main ~L485–L488). Cualquier `io::Error` sin path (`main.rs:113`, `repo.rs:5`, `paths.rs:9`, `resolver.rs:82`, `parser.rs:7`, `workspace.rs:81,100`) colapsa a la cadena literal `No such file or directory (os error 2)`. |
| Stale gate | `SDDIA_ALLOW_STALE_RUNTIME=0` activa paridad KZ-CA5 (`sddia-runtime-parity` / `validacion_runtime_parity`); mensajes tipados (`testigo ausente`, `capsule-stale-hash`), **no** el ENOENT crudo pre-fase. Es contexto de lab del repro, no la superficie del fallo inmediato. |

Cadena causal:

```text
./sddia-run.sh --process accept-pr …
  → resolve sin discard-pin + (debug más nuevo | pin foráneo)
  → exec binario ≠ release control+
  → io::Error opaco en hot-path --process
  → OrchestratorEnvelope { success:false, exitCode:1, error:"No such file or directory (os error 2)" }
  → 0 fases arrancadas
```

Hipótesis descartadas como causa **directa** del ENOENT crudo: genoma `accept-pr` ausente (sería `Proceso no encontrado`); fallo de fase accept-pr (no es «antes de fases»); ausencia de `_sddia_load_vault` sola (afectaría por igual a `--tool`).

## Directrices (D1–D5)

| ID | Decisión |
|----|----------|
| **D1** | `sddia-run.sh` debe invocar `_sddia_discard_foreign_orchestrator_pin "$REPO_ROOT"` **antes** de `_sddia_resolve_orchestrator` (paridad F-DEP-09 con ignición). |
| **D2** | Con gate stale activo (`SDDIA_ALLOW_STALE_RUNTIME` ≠ `1\|true\|yes\|on`, p.ej. `0`): el lanzador canónico **prefiere `release`** cuando ambos ELFs nativos existen. F-DEP-07 (debug si mtime estrictamente mayor) queda para lab con stale permitido o para resolución interna Rust ya cubierta por tests. No reutilizar pin foráneo. |
| **D3** | Diagnóstico: en `parse_args` (`--inputs-file`) y, como mínimo, en las lecturas tempradas locked del hot-path tempr, `map_err` debe incluir la **ruta** (`"--inputs-file {path}: {e}"`, etc.). No cambiar semántica de éxito/fallo. |
| **D4** | Vacuna rojo-primero: smoke shell hermético bajo `SddIA/scripts/qa/` que ejercite resolve del wrapper (pin foráneo descartado + preferencia release con gate activo) y una invocación `./sddia-run.sh --process … --inputs-file /tmp/…` cuyo envelope **no** contenga `os error 2` por resolución/lectura temprana. |
| **D5** | No ampliar alcance a reescribir `accept-pr`, ni relajar KA-TOR / DA-2, ni sembrar Kaizen desde Tekton. Opcional (no bloqueante AC): `cd "$REPO_ROOT"` antes del `exec` (paridad `start-sddia.sh`); no sustituye D1/D2. |

## Solución

### L1 — Aduana de pin + preferencia release en lanzador (AC-1)

**`sddia-run.sh`:**

```text
source …/sddia_shell_lib.sh
_sddia_discard_foreign_orchestrator_pin "$REPO_ROOT"
_sddia_resolve_orchestrator "$REPO_ROOT"   # o helper tipado CLI si se extrae
exec "$SDDIA_EXECUTE_PROCESS_BIN" "$@"
```

**`sddia_shell_lib.sh`:** extender `_sddia_resolve_orchestrator` **o** añadir `_sddia_resolve_orchestrator_cli` usado solo por `sddia-run.sh`:

1. Tras (o integrado con) discard de pin foráneo.
2. Si ambos `debug` y `release` son ELF nativos **y** `allow_stale` está inactivo → elegir **release**.
3. Si `allow_stale` activo → conservar F-DEP-07 (mtime).
4. Un solo perfil presente → ese perfil (como hoy).
5. Ninguno → error bash existente de «compilar».

Semántica `allow_stale` alineada con `sddia-runtime-parity::allow_stale_runtime` (solo `1|true|yes|on` permiten stale).

### L2 — Errores con path (diagnóstico / no-regresión operativa)

En `SddIA/engine/execute-process/src/main.rs` L112–L113:

```text
fs::read_to_string(&path).map_err(|e| format!("--inputs-file {path}: {e}"))?
```

Aplicar el mismo patrón mínimo a las superficies locked que hoy hacen `e.to_string()` crudo en el arranque (`paths.rs` lectura `cumulo.paths.json`; opcional `repo.rs` si `current_dir` falla). Objetivo: el próximo fallo de fichero **no** sea anónimo.

### L3 — Regresión hermética (AC-2)

Nuevo script p.ej. `SddIA/scripts/qa/test-sddia-run-orchestrator-resolve.sh` (patrón `test-instance-root-resolver.sh`):

| ID | Caso | Expectativa |
|----|------|-------------|
| T1 | `SDDIA_EXECUTE_PROCESS_BIN` apunta fuera de `REPO_ROOT` → source lib + discard + resolve | pin ignorado; bin bajo `$REPO_ROOT/SddIA/target/…` |
| T2 | Ambos ELF (fixtures tocados) + `SDDIA_ALLOW_STALE_RUNTIME=0` + debug mtime mayor | resolve CLI elige **release** |
| T3 | `SDDIA_ALLOW_STALE_RUNTIME=1` + debug mtime mayor | puede elegir debug (no-regresión F-DEP-07 lab) |
| T4 | Invocar `./sddia-run.sh --process accept-pr --foreground --inputs-file "$tmp/inputs.json"` con JSON mínimo válido **o** stub que corte antes de fases costosas | stdout/stderr envelope **sin** substring `os error 2` atribuible a resolución/lectura temprana; si el proceso sigue y falla por inputs incompletos, el error debe ser tipado (no ENOENT opaco de resolve) |

Si T4 completo de `accept-pr` es demasiado pesado en CI local, el oráculo mínimo AC-2 es: resolve + lectura de `--inputs-file` existente bajo `/tmp` vía wrapper sin ENOENT; documentar flags/`SDDIA_*` de acotación en `implementation.md`.

### L4 — Higiene (AC-3)

- `cargo test -p execute-process --lib` (filtros `invoke_orchestrator` / parser tocados + suite razonable).
- Smoke shell T1–T4 verde.
- KA-TOR-01: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`.
- 0 violaciones DA-2 en el diff de la rama.

## Criterios de aceptación

| ID | Criterio | Oráculo |
|----|----------|---------|
| AC-1 | `SDDIA_ALLOW_STALE_RUNTIME=0 ./sddia-run.sh --process accept-pr --foreground --inputs-file /tmp/<archivo>.json` resuelve/ejecuta sin `No such file or directory (os error 2)` por resolución de orquestador o lectura temprana del inputs-file. | Repro canónico + T1/T2/T4 |
| AC-2 | Test hermético/CLI de invocación wrapper + `--inputs-file` en `/tmp/` sin `os error 2` de esa clase. | Script QA + evidencia en `validacion.md` (fase posterior) |
| AC-3 | Suite afectada verde + KA-TOR-01 limpia + 0 DA-2. | `cargo test` / smoke / paridad |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `sddia-run.sh` | Discard pin foráneo antes de resolve; opcional `cd "$REPO_ROOT"`. |
| `SddIA/scripts/common/sddia_shell_lib.sh` | Preferencia release bajo gate stale inactivo; (re)uso de discard en camino CLI. |
| `SddIA/engine/execute-process/src/main.rs` | `map_err` con path en `--inputs-file`. |
| `SddIA/engine/execute-process/src/core/paths.rs` | (Opcional) path en error de lectura `cumulo.paths.json`. |
| `SddIA/scripts/qa/test-sddia-run-orchestrator-resolve.sh` | Vacuna T1–T4 (nuevo). |
| Tests Rust `invoke_orchestrator` | Solo si se alinea semántica CLI↔Rust; **no** obligatorio si D2 queda acotado al shell del lanzador. |

## Fuera de alcance

- Cambiar genoma / handlers de `accept-pr`.
- Reabrir AUT-169 / AUT-178 más allá del related testigo.
- Sustituir F-DEP-07 en **todas** las resoluciones internas Rust (subprocesos) en este ciclo — salvo que Tekton demuestre que es el mismo bug; default = lanzador canónico.
- Semillas Kaizen en `docs/todos/` (solo Cumulo / evento).
- Reescritura íntegra de `_agent_handoff.md`.
- Forjar entidad `process` / blueprint genómico nuevo.

## Riesgos / no-regresión

- Lab que dependía de debug-más-nuevo vía `./sddia-run.sh` sin `SDDIA_ALLOW_STALE_RUNTIME=1` pasará a release: documentar en `implementation.md`; mitigación = export explícito `SDDIA_ALLOW_STALE_RUNTIME=1` o pin local **dentro** del repo.
- No romper `start-sddia.sh` / bundle hermético.
- No inventar éxito de higiene/paridad en esta fase de Diseño.
- Enrich de errores no debe filtrar secretos de rutas de bóveda (solo paths de inputs/cumulo ya públicos en el repo).

## Dependencias

- AUT-169 / AUT-178 — testigos empíricos del síntoma en cierre soberano; no bloquean código.
- F-DEP-07 / F-DEP-09 — se **honran** con matiz: discard pin en CLI; F-DEP-07 lab bajo allow-stale.
- Paridad `invoke_orchestrator::resolve_orchestrator_bin` — referencia; alineación opcional.
