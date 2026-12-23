---
feature_name: aut-335
created: "2026-12-23"
process: bug-fix
phase: design
branch_name: fix/aut-335
persist_ref: docs/fixes/aut-335
pbi_ref: AUT-335
tracker_ref: AUT-335
execution_id: "e8730eb9-668c-4abb-9f2b-755317e87b9f"
priority: high
effort_est: M
value_class: BLINDAJE
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - AUT-290
  - AUT-279
  - AUT-330
  - MAN-34
  - tekton-fire-and-forget
impacts_doc: false
dedalo_verdict: ok
---

# Spec — AUT-335: indexar cli-detach y residual_runner en `active-executions.json`

Entrada: `objectives.md` (misión inyectada) + semilla de runtime **AUT-335**. PersistKind::Fix → `docs/fixes/aut-335` (`sw_cycle_persist` `resolve_persist_ref` kind `bug-fix` slug `aut-335` → `canonical: docs/fixes/aut-335`).
Este `spec.md` más `plan.md` son el contrato de Tekton. Hay blueprint porque el arreglo cubre dos escritores (padre detach y motor residual), paridad con `cli_async` / `executor::flush_active`, vacunas `--lib` y rebuild KA-TOR-01 de `execute-process`.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — rama `fix/aut-335`, `persist_ref`, `execution_id`, misión completa. |
| Semilla runtime AUT-335 | OK — `cli_detach.rs` y `residual_runner.rs` omiten `upsert_active_execution`; referencia `cli_async.rs` L481–495; F1 `sddia-qa execution-status` → `NOT_FOUND` en cli-detach y residual (PPR). |
| Cuerpo Linear AUT-335 | Canal `.SddIA/state/tracker-outbound/AUT-335.jsonl` sólo registra refine/lifecycle. Texto del issue no materializado vía MCP. |
| `cli_detach.rs` `maybe_detach` | OK — resuelve `execution_id`, emite PEC, spawnea huérfano y ACK `detached: true`. Cero import de `execution_registry`. |
| `cli_async.rs` L481–495 | OK — `active_execution_entry_extended(..., "running", ..., Some(pid), Some(pgid), true, None)` + `upsert_active_execution` fail-closed (`STORE_ERROR` + `terminate_process_group`). |
| `residual_runner.rs` | OK — importa `hydrate_persist_ref_from_active_execution` y `resume_exempt_required_keys`. Cero `upsert_active_execution`. `run_generic` bootstrapea workspace y recorre fases sin flush de índice. |
| `executor.rs` | OK — `GENERIC_PROCESSES = [feature, bug-fix, refactorization]`. `flush_active` (L399–433) upsert fail-soft, preserva `pid`/`pgid`/`async`/`cancelled_at`, respeta `cancelled`. |
| `engine/mod.rs` `run_process` | OK — `maybe_detach` retorna antes del motor; `executor::handles` cubre sólo los tres genéricos; el resto cae a `residual_runner::run`. PPR está en allowlist detach (`DEFAULT_ALLOWLIST`). |
| `execution_status.rs` | OK — `lookup_active_execution`; ausencia → `NOT_FOUND` fail-closed. El lector ya es correcto. |
| Índice vivo `.SddIA/state/active-executions.json` | OK — 343 entradas: `feature` 205, `bug-fix` 126, `refactorization` 12. Cero `pull-request-review`. Cero `accept-pr`. |
| Repro F1 (ELF `SddIA/target/release/sddia-qa`) | OK — `execution-status --json --execution-id ffe0def6-52f5-4813-903c-86d02912bbec` (PPR con `execution_report.json`) → `NOT_FOUND`. `004a71d0-fe14-4a72-a18d-d574dd38506f` (accept-pr) → `NOT_FOUND`. Control: `e8730eb9-668c-4abb-9f2b-755317e87b9f` (`bug-fix` vía executor) → `success: true`, `status: running`. |
| Spec AUT-290 | OK — L-REG-BOOT exige índice con `pid`/`pgid` antes del ACK de `--async`. El detach legado quedó fuera de AC-1 de aquel PBI; este fix cierra ese hueco. |
| MCP `git_status` | `?? docs/fixes/aut-335/` |
| MCP `sw_cycle_persist` | `persist_ref: docs/fixes/aut-335`, `legacy_alias: false`. |
| `sddia-qa` en PATH (Diseño) | Ausente de PATH; el ELF release sí respondió vía `run_check`. `rg`/`cargo` denegados o fuera de whitelist. Oráculos de compilación quedan a Tekton en host autorizado. |

Carga Dedalo: `SddIA/core/cumulo.paths.json` leído (SSOT topológico); `features-documentation-pattern` v1.3.0 + proceso `bug-fix` como pack activo; RBAC Tekton (`ecosystem-evolution`, `filesystem-ops`, `source-control`, `system-operations`) cubre `skill:filesystem-manager`, `skill:git-manager` y `skill:shell-executor`. Requisitos mecanizables: no escala a Mayeuta.

## Problema

`sddia-qa execution-status` lee exclusivamente `.SddIA/state/active-executions.json`. Sólo el motor `executor` (feature / bug-fix / refactorization) y el boot `--async` escriben ese índice.

```text
CLI --process pull-request-review
  → run_process
  → maybe_detach (allowlist)  → ACK con execution_id, 0 upsert
  → hijo SDDIA_CLI_FOREGROUND=1
  → residual_runner::run_generic  → 0 upsert durante fases ni al cierre

F1: sddia-qa execution-status --json --execution-id <ACK o PPR>
  → lookup miss → NOT_FOUND
```

El mismo hueco cubre cualquier proceso residual en foreground (`accept-pr`, `delivery-close-cycle`, …): el workspace existe y `execution_report.json` se materializa; el índice nunca ve el `execution_id`.

Impacto: Canal 1 (`execution-status`, `--resume-execution`, `--cancel-execution`) queda ciego para PPR detached y para todo residual. `--resume-execution` hidrata `persist_ref` desde el índice (AUT-279); sin entrada, resume también responde `NOT_FOUND`.

## Reproducción (locked)

1. `fs_read` `cli_detach.rs` → `maybe_detach` termina en ACK; imports sin `execution_registry`.
2. `fs_read` `residual_runner.rs` → imports de registry limitados a hydrate/waiver; `run_generic` sin `upsert_active_execution`.
3. `fs_read` `cli_async.rs` bloque L481–495 → upsert fail-closed de referencia.
4. `fs_read` `executor.rs` `handles` / `flush_active` → sólo tres procesos genéricos indexan.
5. Índice vivo: 0 claves `process_name: pull-request-review`.
6. `sddia-qa execution-status --json --execution-id ffe0def6-52f5-4813-903c-86d02912bbec` → `error_code: NOT_FOUND` (repro Diseño 2026-12-23).
7. Control: el mismo subcomando sobre `e8730eb9-668c-4abb-9f2b-755317e87b9f` → `success: true`.

Ola 0 captura este rojo **antes** de mutar producto.

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| Lector F1 | `execution_status::run` → `lookup_active_execution`; miss = `NOT_FOUND` |
| Escritor async | `cli_async` upsert fail-closed tras spawn |
| Escritor genérico | `executor::flush_active` en init, post-fase y cierre |
| Padre detach | ACK con `execution_id` y `pid` sin escribir el índice (hueco documentado en AUT-290 §0) |
| Motor residual | PPR y el catálogo no genérico pasan por `residual_runner`; hydrate exige entrada previa que nadie crea |
| Índice vivo | sólo `feature` / `bug-fix` / `refactorization` |
| Identidad hijo | `bootstrap_workspace` ya honra `SDDIA_DETACHED_EXECUTION_ID`; el hijo reutiliza el id del ACK si el env llega |

## Directrices (D1–D10)

| ID | Decisión |
|----|----------|
| **D1** | Padre `maybe_detach`: tras spawn exitoso y **antes** del ACK, upsert fail-closed alineado a `cli_async` L481–495. Entrada: `active_execution_entry_extended(process_name, ws_rel, persist_ref, "running", stop_after, Some(pid), Some(pid), false, None)`. `pgid == pid` (líder `process_group(0)`). `async` permanece ausente (detach ≠ `--async`). `stop_after` vía `stop_after_from_inputs`. `workspace_path` y `persist_ref` relativos (DA-2). |
| **D2** | Fallo de upsert o `validate_execution_id` → no emitir ACK de éxito. `terminate_process_group(pid, 500)` best-effort; envelope/`Err` con causa de store. `execution_id` generado por UUID v4 ya cumple el alfabeto AUT-290. |
| **D3** | `residual_runner::run_generic`: tras `bootstrap_workspace`, flush `running`; al cierre, flush `final_active_status_from_reports`. Reutilizar la misma semántica que `executor::flush_active`: preservar `pid`/`pgid`/`async`/`cancelled_at`; si el ledger ya está `cancelled`, no pisar; fallo de upsert en residual = fail-soft `eprintln` (paridad executor, el proceso ya está en curso). Exponer `flush_active` como `pub(crate)` **o** extraer el helper a `execution_registry`; residual no duplica la preservación de metadatos. |
| **D4** | Flush residual también cubre `execute-suite` (hace `bootstrap_workspace`). Handlers tempranos de `residual_runner::run` sin workspace (`route-*`, `radamanto-batch`, `telemetry-*`, `llm-interaction-audit`) quedan fuera de este fix. |
| **D5** | El hijo detach corre con `SDDIA_CLI_FOREGROUND=1` y `SDDIA_DETACHED_EXECUTION_ID`. Residual flush **conserva** `pid`/`pgid` escritos por el padre. Sin esa preservación, `--cancel-execution` pierde el grupo. |
| **D6** | `execution-status`, schema `sddia.qa.execution-status.output/1.0.0` y `lookup_active_execution` permanecen. El arreglo es sólo de escritores. |
| **D7** | Cero backfill de workspaces históricos. Los `execution_id` ya cerrados (p. ej. `ffe0def6-…`) siguen `NOT_FOUND` hasta una corrida nueva post-fix. El oráculo de aceptación usa TempDir / corrida nueva, no el PPR de 2026-12-04. |
| **D8** | `--async`, allowlist detach, PEC `awaiting_agents` + `detach: true`, y foreground de feature/bug-fix se conservan. `--async` sigue excluyendo `--detach`. |
| **D9** | Vacunas `--lib` prefijo `aut335_`, TempDir, 0 red, 0 mutación del índice vivo del piloto. Nombres ≤ 128 B. Conservar `aut290_*` / `aut279_*`. |
| **D10** | Rebuild KA-TOR-01 de `execute-process` (debug + release). `sddia-qa` no cambia de código. KZ-PRM-05: el diff toca crate de binario residente → `cargo build --workspace` y `--release` en host autorizado. Cero `docs/todos/`. |

Mapa locked post-fix:

| Camino | Índice antes del retorno visible |
|--------|----------------------------------|
| `maybe_detach` ACK | entrada `running` + `pid`/`pgid`; F1 ≠ `NOT_FOUND` |
| residual `run_generic` en curso | entrada `running` (o `awaiting_agents` si reports lo dictan) |
| residual cierre success | `completed` (o `blocked`/`failed`/`awaiting_agents`/`interrupted` según `final_active_status_from_reports`) |
| feature/bug-fix executor | sin cambio |
| `--async` | sin cambio |
| F1 sobre id histórico PPR | sigue `NOT_FOUND` (D7) |

## Solución

### Ola 0 — oráculo en rojo (antes de mutar producto)

Tekton materializa `{persist_ref}/oracle-red.log` con evidencia **real**:

1. `fs_read` de `cli_detach.rs` mostrando ausencia de `upsert_active_execution`.
2. `fs_read` de `residual_runner.rs` mostrando imports de registry sin upsert y `run_generic` sin flush.
3. `fs_read` de `cli_async.rs` L481–495 (referencia de upsert).
4. Índice vivo: 0 `pull-request-review`; F1 sobre `ffe0def6-52f5-4813-903c-86d02912bbec` → `NOT_FOUND`; control bug-fix actual → hit.
5. Vacuna `aut335_` en rojo (añadida antes del parche) **o** aserción equivalente en host autorizado.

Queda prohibido mutar detach, residual o `flush_active` hasta capturar ese rojo.

### L1 — Upsert fail-closed en `maybe_detach` (AC-1, AC-2)

Orden locked:

```text
execution_id / correlation_id  (igual que hoy)
validate_execution_id
emit_detach_pec
crear detached.log
spawn_orphan
pid = child.id(); pgid = pid
ws_rel = .SddIA/workspaces/{process}/{execution_id}/
upsert_active_execution(repo, eid, active_execution_entry_extended(..., "running", stop_after, Some(pid), Some(pgid), false, None))
  Err → terminate_process_group; return Err  (sin ACK success)
ACK detached (execution_id, pid, log_path, orchestration)
```

`child_log_path` ya crea el workspace; el upsert puede reutilizar esa ruta relativa.

Vacuna: helper testeable (p. ej. `register_detach_execution`) en TempDir → `lookup_active_execution` hit con `status: running`, `pid`/`pgid`, `process_name`. `maybe_detach` invoca ese helper tras spawn. Prohibido spawnear el binario de test como si fuera `execute-process`.

### L2 — Flush residual con paridad executor (AC-3, AC-4)

1. Hacer compartible `flush_active` (D3).
2. En `run_generic`, tras bootstrap: `flush_active(..., "running", &stop_after)`.
3. Tras el bucle (y cortes PPR/accept-pr), calcular `final_active_status_from_reports(&phase_reports, cut_for_interrupt)` y flush de cierre. `cut_for_interrupt` = señal de proceso si residual ya la observa; si no, `false` más reports `interrupted`.
4. `execute-suite`: flush `running` tras bootstrap y `completed`/`failed` al cierre según `status_code`.

Vacuna TempDir: `residual_runner::run` (o `run_generic`) con `ProcessDef` mínimo (`workspace_template` + una fase sin delegados → `simulated`) → `lookup` hit; `process_name` y `workspace_path` relativos; F1-equivalente `lookup` ≠ `None`.

Vacuna preservación: sembrar entrada con `pid`/`pgid`; flush residual → esos campos siguen presentes.

### L3 — Vacunas y rebuild (AC-5)

| Vacuna | Oráculo |
|--------|---------|
| `aut335_detach_registers_running_with_pid` | helper/detach TempDir → lookup `running` + pid/pgid |
| `aut335_detach_upsert_fail_closed` | índice ilegible o id inválido → error; 0 ACK success |
| `aut335_residual_run_generic_indexes_execution` | run residual TempDir → lookup hit, paths relativos |
| `aut335_residual_flush_preserves_pid_pgid` | flush tras seed pid/pgid → campos intactos |
| `aut335_execution_status_lookup_after_residual` | lookup post-run ≠ `None` (mismo contrato que F1) |

Comandos (host autorizado; Cerbero MCP deniega `cargo`):

```text
sddia-qa run-cargo-test --json -- -p execute-process --lib aut335_
sddia-qa run-cargo-test --json -- -p execute-process --lib aut290_
sddia-qa run-cargo-test --json -- -p execute-process --lib aut279_
sddia-qa run-cargo-test --json -- -p sddia-qa --lib aut290_execution_status
```

Rebuild KA-TOR-01:

```text
cargo build --manifest-path SddIA/Cargo.toml --workspace
cargo build --release --manifest-path SddIA/Cargo.toml --workspace
sddia-qa verify-compiled-capsules --json
```

Humo post-rebuild (no sustituye vacunas; no usar ids históricos como gate):

```text
# corrida residual nueva en lab (foreground) o detach PPR con inputs mínimos de laboratorio
sddia-qa execution-status --json --execution-id <id de esa corrida>
# success true; process_name coherente; 0 NOT_FOUND
```

## Criterios de aceptación

| ID | Criterio | Oráculo mecánico |
|----|----------|------------------|
| **AC-1** | Tras ACK de cli-detach, `execution_id` del ACK existe en `active-executions.json` con `status: running` y `pid`/`pgid`. | Vacuna `aut335_detach_registers_running_with_pid`. Ola 0: `maybe_detach` sin upsert; F1 PPR → `NOT_FOUND`. |
| **AC-2** | Fallo de upsert en detach → fail-closed (sin ACK `success: true`); hijo terminado best-effort. | Vacuna `aut335_detach_upsert_fail_closed`. |
| **AC-3** | `residual_runner::run_generic` (incluye PPR) indexa al bootstrap y actualiza al cierre; `lookup` deja de ser `None`. Paths de ledger relativos. | Vacuna `aut335_residual_run_generic_indexes_execution` + `aut335_execution_status_lookup_after_residual`. Ola 0: residual sin upsert; accept-pr histórico `NOT_FOUND`. |
| **AC-4** | Flush residual preserva `pid`/`pgid` del padre detach y respeta ledger `cancelled`. | Vacuna `aut335_residual_flush_preserves_pid_pgid`; paridad con `executor::flush_active`. |
| **AC-5** | Vacunas `aut335_` verdes; regresión `aut290_*` / `aut279_*`; rebuild `execute-process`; KA-TOR-01; cero `docs/todos/`; `sddia-qa execution-status` sin cambio de contrato. | `run-cargo-test` filtros D9; porcelain git-manager; `verify-compiled-capsules --json`. |

## Fuera de alcance

- Backfill de workspaces PPR/accept-pr ya materializados.
- Indexar handlers tempranos residuales sin workspace (`route-*`, Radamanto, telemetría, `llm-interaction-audit`).
- Write-ahead de `phase_reports.json` en residual (hueco distinto de MAN-34).
- Convertir `--detach` en `--async` o eliminar la allowlist.
- Mutar `execution_status.rs` / flags de lifecycle (AUT-330 ya cerró `blocked`).
- Cambiar el lector `runtime-concurrency-status`.
- Semillas Kaizen bajo `docs/todos/`.
- Reescribir `{persist}/_agent_handoff.md`.
- Bypass `SDDIA_SKIP_HOOKS` / `SDDIA_LAB_ALLOW_DIRTY` / `SDDIA_LAB_SKIP_DIFF_SEAL*`.

## Touchpoints (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/cli_detach.rs` | D1–D2 upsert fail-closed + vacunas `aut335_` |
| `SddIA/engine/execute-process/src/engine/residual_runner.rs` | D3–D5 flush en `run_generic` y `execute-suite` + vacunas |
| `SddIA/engine/execute-process/src/engine/executor.rs` | `flush_active` / `final_active_status_from_reports` compartibles; semántica intacta |
| `SddIA/engine/execute-process/src/engine/execution_registry.rs` | sólo si el helper compartido se extrae aquí |
| `docs/fixes/aut-335/` | `oracle-red.log` en Ola 0; resto en fases posteriores |

**Conservar:** `cli_async.rs` boot async; allowlist PPR; PEC detach; `bootstrap_workspace` + `SDDIA_DETACHED_EXECUTION_ID`; `execution-status`; índice vivo (sin rewrite manual).

## Impacto en Documentación

- `impacts_doc: false`. El contrato vivo es el índice + F1 `execution-status` + esta spec. AUT-290 documentó el hueco del detach legado; no se reescribe esa spec.

## Remisiones

| Ítem | Destino |
|------|---------|
| Semilla | **AUT-335** |
| Canal 1 async / F1 status | **AUT-290** |
| Hidratación resume desde índice | **AUT-279** |
| Flags `blocked` en status | **AUT-330** |
| Write-ahead / índice MAN-34 | **docs/features/process-stop-after-and-execution-registry/** |
| Allowlist CLI detach | **docs/features/tekton-fire-and-forget/** |
| Tormenta binaria | `KA-TOR-01` |
| Oráculo primero | `KZ-PRM-01` / `features-documentation-pattern` |

## Nota canal Linear

Cuerpo del issue **AUT-335** no materializado vía adaptador Linear/MCP. Diseño anclado en semilla inyectada + `objectives.md` + evidencia de árbol + repro F1 en Diseño.

## Veredicto Dedalo

`dedalo_verdict: ok` — blueprint mecanizable (talla M); handoff a Tekton vía `plan.md`.
