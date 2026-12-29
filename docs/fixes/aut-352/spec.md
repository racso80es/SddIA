---
feature_name: aut-352
created: "2026-12-29"
process: bug-fix
phase: design
branch_name: fix/aut-352
persist_ref: docs/fixes/aut-352
pbi_ref: AUT-352
tracker_ref: AUT-352
execution_id: "43b68764-5bdc-41b0-9df3-3fd3ce78e126"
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
  - AUT-312
  - AUT-321
  - AUT-330
  - AUT-230
  - AUT-332
  - AUT-344
  - KALMA2-AUD-4b9de6
impacts_doc: false
dedalo_verdict: ok
---

# Spec — AUT-352: resume CLI (`--inputs-file` / `--help`) y `PROVIDER_TIMEOUT` reanudable

Entrada: `objectives.md` (misión inyectada, cuerpo truncado en «provocando I») + semilla de runtime **AUT-352** + canal tracker `.SddIA/state/tracker-outbound/AUT-352.jsonl`. PersistKind::Fix → `docs/fixes/aut-352` (`sw_cycle_persist` `resolve_persist_ref` kind `bug-fix` slug `aut-352` → `canonical: docs/fixes/aut-352`, `legacy_alias: false`).
Este `spec.md` más `plan.md` son el contrato de Tekton. Hay blueprint porque el arreglo cubre parseo CLI de ciclo de vida, hidratación de `execution_id` desde `--inputs-file`, usage `--help`/`-h`, mapeo de timeout de proveedor a `interrupted` reanudable, vacunas `--lib` y rebuild KA-TOR-01 de `execute-process`.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — rama `fix/aut-352`, `persist_ref`, `execution_id`, misión truncada. Completar con semilla. |
| Semilla runtime AUT-352 | OK — (1) `sddia-run.sh --resume-execution --inputs-file` → `INVALID_INPUT` y `execute-process --help` omite `--resume-execution`; (2) `PROVIDER_TIMEOUT` (`ERR_PROVIDER_TIMEOUT` en `agent_runtime.rs:38,1562-1563`) se persiste `failed` terminal en lugar de `interrupted` (`resumable: true`), con `ILLEGAL_STATE_TRANSITION` al reanudar (`cli_async.rs:232,317`). |
| Canal Linear AUT-352 | `.SddIA/state/tracker-outbound/AUT-352.jsonl` registra refine (2026-12-29T17:30Z) y lifecycle `bug-fix` (17:33Z). Cuerpo del issue **no** materializado como fichero local `AUT-352`. |
| MCP `sw_cycle_persist` | `persist_ref: docs/fixes/aut-352`, `legacy_alias: false`. |
| MCP `git_status` | `?? docs/fixes/aut-352/` |
| `SddIA/core/cumulo.paths.json` | OK — `fixPath=docs/fixes`. |
| `.SddIA/project.md` | OK — `tracker.provider: linear`. |
| `sddia-run.sh` | OK — wrapper `exec` del orquestador; cero parseo de `--resume-execution` / `--help`. |
| `main.rs` | OK — si argv contiene `--cancel-execution` \| `--resume-execution` \| `--async`, despacha `try_run_lifecycle_cli`. `parse_args` no conoce esos flags ni `--help`/`-h` (`argumento desconocido`). |
| `cli_async.rs` `run_resume` | OK — exige `flags.execution_id` **antes** de `load_overlay_inputs`. Allowlist resume: `awaiting_agents` \| `interrupted` \| `blocked`. `run_cancel` trata `failed` como terminal (PBI L232). |
| `cli_async.rs` `load_overlay_inputs` | OK — `flag_value` toma el token siguiente; `--inputs-file` sin ruta se ignora y cae a `{}`. Sin strip de valor faltante tipo AUT-332. |
| Workspace de esta ejecución | OK — `async_inputs.json` contiene `execution_id: 43b68764-5bdc-41b0-9df3-3fd3ce78e126`. |
| Repro CLI (ELF vía `./sddia-run.sh --process entity-manager`, Cerbero MCP) | OK — `--help` → `argumento desconocido: --help`. `-h` → `argumento desconocido: -h`. `--resume-execution --inputs-file` → `INVALID_INPUT` `falta --execution-id`. `--resume-execution --inputs-file <async_inputs.json de esta corrida>` (el JSON **sí** trae `execution_id`) → **el mismo** `INVALID_INPUT` `falta --execution-id`. `--resume-execution --execution-id 43b68764-… --inputs-file` (sin ruta) → llega al lookup y `ILLEGAL_STATE_TRANSITION` `current_status: running` (el flag `--inputs-file` huérfano no se validó). |
| F1 esta ejecución | OK — `execution-status` `status: running`, `lifecycle.resumable: false`, `process_alive: false`, `death_reason: process_not_alive`. |
| `agent_runtime.rs` | OK — L38 `ERR_PROVIDER_TIMEOUT`. Stdin timeout L1560-1563 → `("failed", PROVIDER_TIMEOUT)`. Wait timeout L1587-1596 → `status: "failed"` + `PROVIDER_TIMEOUT`. Normalize JSON L1706-1710 **no** admite `interrupted` (cae a `failed`). `error_code` L1746-1750 solo se clasifica si `failed` \| `blocked`. `finish_agent_entry` L933-941: fail-soft PPR solo si `status == failed`. |
| `executor.rs` | OK — `entry_is_interrupted` + corte de cola + `flush` `interrupted`. `final_active_status_from_reports`: interrupted > failed. `apply_interrupt_to_entry` reescribe `error_code` a `PROCESS_INTERRUPTED` **solo** si la entrada aún no está `interrupted`. |
| `execution_status.rs` | OK — `failed` terminal, `resumable: false`. `interrupted` → `resumable: true`. Lector AUT-330 intacto. |
| L-TIMEOUT histórico | `docs/features/kalma2-phase-barrier-timeout-persist/spec.md`: timeout Python → `failed`, fuera de allowlist soft. AUT-352 **sustituye** la persistencia de ledger: timeout de proveedor pasa a `interrupted` reanudable; timeout **sigue** sin ser soft. |
| Python Cursor | `TimeoutExpired` → `(False, out, timeout…)`; comentario L2317 «Timeout = failed»; `test_kalma2_runtime_timeout.py` afirma que timeout no es soft. |
| Oráculos de Diseño | `aut352_` → 0 tests. `aut290_resume` → 1 passed. `aut312_` → 6 passed. `aut321_` → 1 passed. `aut330_` (`sddia-qa --lib`) → 3 passed. `aut344_run_resume` → 1 passed. `sddia_run_wrapper` → 10 passed. `aut230_sig2` aislado → 1 passed. Suite `aut230_` en paralelo al ciclo vivo → flake 6/2 (flag atómico; **no** es el rojo AUT-352). KA-TOR-01 `success: true`, `stale_count: 0`, 42/42. |

Carga Dedalo: `cumulo.paths.json` leído (SSOT topológico); `features-documentation-pattern` v1.3.0 + proceso `bug-fix` v1.4.4 como pack activo; RBAC Tekton (`ecosystem-evolution`, `filesystem-ops`, `source-control`, `system-operations`) cubre `skill:filesystem-manager`, `skill:git-manager` y `skill:shell-executor`. Requisitos mecanizables: no escala a Mayeuta.

## Problema

### Defecto 1 — resume por `--inputs-file` y usage ciego

El operador reanuda con la misma forma que el boot async (`--inputs-file` con el JSON de la corrida). `sddia-run.sh` solo hace `exec`. El lifecycle de `execute-process` entra en `run_resume` y aborta si falta el flag CLI `--execution-id`, **sin leer** el fichero:

```text
./sddia-run.sh --resume-execution --inputs-file <async_inputs.json>
  → parse_lifecycle_flags: execution_id = None
  → run_resume: INVALID_INPUT "falta --execution-id"
  → load_overlay_inputs NUNCA corre
```

El JSON de esta ejecución ya declara `execution_id`. El AUT-290 documentó resume como `--resume-execution --execution-id <ID> [--inputs-file]`; el PBI exige que `--inputs-file` baste cuando el JSON aporta el id.

`--help` / `-h` no existen: `parse_args` responde `argumento desconocido`. El usage, si se inventara, omitiría `--resume-execution` porque ese flag ni siquiera está en `parse_args` (vive solo en el intercept de lifecycle).

Hueco colateral verificado: `--inputs-file` sin ruta, con `--execution-id` presente, no falla fail-closed; `flag_value` devuelve `None` y el overlay queda `{}`.

### Defecto 2 — timeout de proveedor cierra el ledger como `failed`

Cuando el CLI del agente agota stdin o wait, `agent_runtime` emite `status: failed` + `error_code: PROVIDER_TIMEOUT`. El executor trata `failed` no fail-soft como terminal. F1 proyecta `resumable: false`. `--resume-execution` cae en el gate L317 → `ILLEGAL_STATE_TRANSITION` «estado no reanudable». `run_cancel` L232 ya considera `failed` terminal (correcto para cancel; el problema es haber llegado a `failed`).

La señal POSIX (`PROCESS_INTERRUPTED`) ya persiste `interrupted` y es reanudable (AUT-312). El timeout de proveedor es la misma clase operativa: la fase no terminó; el operador debe poder reentrar.

El runtime Python sigue emitiendo JSON `status: failed` ante timeout. Rust es SSOT: debe remapear `failed` + timeout → `interrupted` + `PROVIDER_TIMEOUT`. Hoy `interrupted` en JSON ni siquiera está en la allowlist de normalize.

## Reproducción (locked)

### D1

1. `fs_read` de `sddia-run.sh`: `exec` del binario; cero flags propios.
2. `fs_read` de `main.rs`: intercept lifecycle; `parse_args` sin `--help` ni `--resume-execution`.
3. `fs_read` de `cli_async.rs` `run_resume`: `flags.execution_id` obligatorio **antes** de overlay.
4. CLI: `./sddia-run.sh --process entity-manager --help` → `argumento desconocido: --help`.
5. CLI: `--resume-execution --inputs-file` → `INVALID_INPUT` `falta --execution-id`.
6. CLI: `--resume-execution --inputs-file .SddIA/workspaces/bug-fix/43b68764-5bdc-41b0-9df3-3fd3ce78e126/async_inputs.json` → el mismo `INVALID_INPUT`, pese a `execution_id` en el JSON.
7. CLI: `--resume-execution --execution-id <eid> --inputs-file` (sin ruta) → no `INVALID_INPUT` de valor faltante; hoy `ILLEGAL_STATE_TRANSITION` porque esta corrida está `running`.

### D2

1. `fs_read` `agent_runtime.rs` L38, L1560-1563, L1587-1596: timeout → `failed` + `PROVIDER_TIMEOUT`.
2. `fs_read` normalize L1706-1710: `interrupted` no está en el match.
3. `fs_read` `execution_status.rs` `lifecycle_flags`: `failed` → `resumable: false`; `interrupted` → `true`.
4. `fs_read` `cli_async.rs` gate resume: `failed` → `ILLEGAL_STATE_TRANSITION`.
5. TempDir: mock CLI que no termina en `timeout_secs` → fase `failed` y ledger `failed` (oráculo rojo de Ola 0). **Diseño no ejecutó** un timeout live de agente; el diagnóstico D2 es de código + mapping, no de una corrida de proveedor.

Ola 0 captura este rojo **antes** de mutar producto.

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| Wrapper | `sddia-run.sh` no interpreta resume; el defecto es del orquestador |
| `run_resume` | `execution_id` solo desde flag CLI; overlay después del abort |
| `load_overlay_inputs` | `--inputs-file` sin valor se ignora |
| `parse_args` / `main` | `--help`/`-h` desconocidos; usage no lista flags de lifecycle |
| Stdin/wait timeout | mapping literal `failed` + `PROVIDER_TIMEOUT` |
| JSON proveedor | `failed` + mensaje/código timeout permanece `failed`; `interrupted` JSON se degrada a `failed` |
| Ledger / F1 | `failed` terminal, `resumable: false` |
| Gate resume | allowlist correcta; el estado persistido es el que está mal |
| L-TIMEOUT 2026-08 | timeout ≠ soft (se conserva); persistencia `failed` queda derogada por AUT-352 |

## Directrices (D1–D12)

| ID | Decisión |
|----|----------|
| **D1** | En `main`, `--help` o `-h` gana sobre lifecycle y `parse_args`. Usage a **stderr**, `exit 0`, stdout vacío de JSON. El texto **incluye** `--async`, `--resume-execution`, `--cancel-execution`, `--execution-id`, `--grace-ms`, `--inputs`, `--inputs-file`, `--process`. `sddia-run.sh` no cambia: reenvía argv. |
| **D2** | `run_resume` resuelve `execution_id` en este orden: (1) flag `--execution-id`; (2) si el flag falta, `execution_id` string trim no vacío del overlay `--inputs-file` / `--inputs`; (3) si ambos faltan → `INVALID_INPUT` `falta --execution-id`. Flag e overlay distintos: **gana el flag**. Overlay ilegible o JSON inválido → `INVALID_INPUT` (cargar overlay **antes** de abortar por id ausente, para poder hidratar). |
| **D3** | `--inputs-file` presente sin valor, o valor que empieza por `-` → `INVALID_INPUT` `--inputs-file requiere valor`. Reutilizar `cli_inputs::read_inputs_file` (BOM UTF-8 + fail-closed AUT-332). `--inputs` sin valor → `--inputs requiere valor`. Ambos flags a la vez en resume/async: fail-closed mutuo, mismo criterio AUT-332. |
| **D4** | `run_cancel` sigue exigiendo `--execution-id` de flag (fuera del PBI). Allowlist resume AUT-321 intacta. `failed` / `completed` / `running` / `cancelled` siguen `ILLEGAL_STATE_TRANSITION` en resume. |
| **D5** | Timeout de proveedor (stdin `ERR_PROVIDER_TIMEOUT`, `WaitChildOutcome::Timeout`, JSON `failed` cuyo código clasificado es `PROVIDER_TIMEOUT`, o JSON `status: interrupted`) → fase `status: interrupted`, `error_code: PROVIDER_TIMEOUT`. Conservar `error` / `timeout_secs`. **No** reescribir a `PROCESS_INTERRUPTED`. Quota y unavailable siguen `failed`. Timeout **no** entra en allowlist soft. |
| **D6** | Normalize JSON: admitir `interrupted` en el match (no degradarlo a `failed`). Tras clasificar código, si `PROVIDER_TIMEOUT` y status `failed` → remap D5. Clasificar `error_code` también cuando el status final es `interrupted` por timeout. |
| **D7** | Executor: si la fase ya llega `interrupted` por timeout, el corte L1516 se conserva; **prohibido** `apply_interrupt_to_entry` sobre esa entrada (borraría `PROVIDER_TIMEOUT`). Ledger final `interrupted`. `residual_runner` igual si despacha agente. `execution_status.rs` **no** se toca: `interrupted` ya es `resumable: true`. |
| **D8** | PPR fail-soft: `finish_agent_entry` hoy solo mira `status == failed`. Si timeout pasa a `interrupted`, ampliar el predicado: fases `pull-request-review` × {`Triaje documental`, `Cosecha Kaizen`} con `error_code == PROVIDER_TIMEOUT` siguen `fail_soft: true`. Esas fases **pueden** quedar `failed`+fail-soft (contrato PPR) o `interrupted`+fail-soft; el ledger PPR no debe volverse `interrupted` reanudable por un timeout de triaje documental. Procesos genéricos (`feature` / `bug-fix` / `refactorization`) **sí** persisten ledger `interrupted`. |
| **D9** | Python Cursor puede seguir emitiendo `failed` en timeout; Rust remapea (D5–D6). Si Tekton toca el Python, el único cambio permitido es emitir `interrupted` + código timeout; los tests «timeout no es soft» permanecen. Cero cambio de defaults de segundos. |
| **D10** | Vacunas `--lib` prefijo `aut352_`, TempDir, 0 red, 0 mutación del índice vivo. Nombres ≤ 128 B. Conservar `aut290_resume` (1), `aut312_` (6), `aut321_` (1), `aut330_` (3), `aut344_run_resume` (1), `sddia_run_wrapper` (10), `aut230_sig2` aislado (sigue afirmando `WaitChildOutcome::Timeout`, no el status de fase). |
| **D11** | Rebuild KA-TOR-01 de `execute-process` (debug + release). `sddia-qa` sin cambio de código. KZ-PRM-05: crate de binario residente → `cargo build --workspace` y `--release`. Cero genoma de proceso. Cero `docs/todos/`. `impacts_doc: false`. Git sólo `skill:git-manager`. |
| **D12** | Sin backfill de ejecuciones ya persistidas `failed` por timeout histórico. Sin relajar quota/unavailable. Sin timeout live como gate de Diseño. |

Mapa locked post-fix:

| Entrada | Resultado |
|---------|-----------|
| `--help` / `-h` | usage stderr con `--resume-execution`; exit 0; ya no `argumento desconocido` |
| `--resume-execution --inputs-file` sin ruta | `INVALID_INPUT` `--inputs-file requiere valor` |
| `--resume-execution --inputs-file` con JSON que trae `execution_id` reanudable | hidrata id; **no** `falta --execution-id` |
| `--resume-execution` sin flag ni id en overlay | `INVALID_INPUT` `falta --execution-id` |
| flag e JSON con ids distintos | gana el flag |
| timeout stdin/wait/JSON en `bug-fix` | fase `interrupted` + `PROVIDER_TIMEOUT`; ledger `interrupted`; F1 `resumable: true`; resume no `ILLEGAL_STATE_TRANSITION` por estado |
| `PROCESS_INTERRUPTED` / SIGINT | sigue `interrupted` + `PROCESS_INTERRUPTED` |
| quota / unavailable | sigue `failed` |
| PPR Triaje timeout | fail-soft intacto; no convierte el PPR en resume genérico |
| `failed` real (no timeout) | resume sigue ilegal |

## Solución

### Ola 0 — oráculo en rojo (antes de mutar producto)

Tekton materializa `{persist_ref}/oracle-red.log` con evidencia **real**:

1. `fs_read` `main.rs` (`--help` ausente; intercept lifecycle) y `cli_async.rs` (`run_resume` exige flag; `load_overlay_inputs` permisivo).
2. CLI locked D1 puntos 4–7 (mismos envelopes).
3. `fs_read` `agent_runtime.rs` L1562-1563 y L1589 `failed`; normalize sin `interrupted`.
4. `aut352_` 0 tests; regresión citada verde; `aut230_sig2` aislado verde.
5. Vacuna roja añadida **primero**: `aut352_resume_hydrates_execution_id_from_inputs_file` (TempDir, ledger `interrupted`, argv sin `--execution-id`, JSON con id) falla hoy con `falta --execution-id`.
6. Vacuna roja `aut352_provider_timeout_maps_interrupted` (helper o mock wait) falla hoy: status `failed`.

Queda prohibido mutar `main.rs` / `cli_async.rs` / `agent_runtime.rs` hasta capturar ese rojo. Añadir los tests en rojo forma parte de Ola 0.

### L1 — CLI resume + help (AC-1, AC-2, AC-3)

1. Early `--help`/`-h` en `main` (D1).
2. `load_overlay_inputs` fail-closed D3; lectura vía `read_inputs_file`.
3. `run_resume` hidrata id D2; el resto del cuerpo (snapshot `async_inputs.json`, hydrate `persist_ref` / `project_slug`, `resume: true`) permanece.

### L2 — Timeout → `interrupted` (AC-4, AC-5)

1. Ramas stdin y wait D5.
2. Normalize + clasificación D6.
3. `finish_agent_entry` D8.
4. Executor/residual: conservar `PROVIDER_TIMEOUT` en fase ya `interrupted` (D7).

### L3 — Vacunas y rebuild (AC-6)

| Vacuna | Oráculo |
|--------|---------|
| `aut352_help_lists_resume_execution` | `--help`/`-h` → stderr contiene `--resume-execution`; no `argumento desconocido` |
| `aut352_resume_hydrates_execution_id_from_inputs_file` | TempDir ledger `interrupted`; argv resume + `--inputs-file` con id; **no** `falta --execution-id` |
| `aut352_resume_inputs_file_requires_path` | `--inputs-file` sin ruta → `INVALID_INPUT` `requiere valor` |
| `aut352_resume_missing_id_still_invalid` | sin flag y JSON sin `execution_id` → `falta --execution-id` |
| `aut352_resume_flag_wins_over_file_id` | flag A, file B → lookup de A |
| `aut352_provider_timeout_maps_interrupted` | timeout stdin o wait → `status interrupted` + `PROVIDER_TIMEOUT` |
| `aut352_provider_timeout_json_failed_remaps` | JSON `status: failed` + `timeout` → `interrupted` + `PROVIDER_TIMEOUT` |
| `aut352_quota_stays_failed` | quota → `failed` + `PROVIDER_QUOTA_EXCEEDED` |
| `aut352_timeout_ledger_resumable` | TempDir: fase timeout → `final_active_status_from_reports` = `interrupted`; `run_resume` no `ILLEGAL_STATE_TRANSITION` por estado |
| `aut352_ppr_timeout_keeps_fail_soft` | PPR Triaje + timeout → `fail_soft: true` |
| regresión | filtros D10 |

Comandos (host autorizado; Cerbero MCP permite `SddIA/target/release/sddia-qa`):

```text
SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut352_
SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut290_resume
SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut312_
SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut321_
SddIA/target/release/sddia-qa run-cargo-test --json -- -p sddia-qa --lib aut330_
SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib sddia_run_wrapper
SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut230_sig2
```

Rebuild KA-TOR-01:

```text
cargo build --manifest-path SddIA/Cargo.toml --workspace
cargo build --release --manifest-path SddIA/Cargo.toml --workspace
SddIA/target/release/sddia-qa verify-compiled-capsules --json
```

Humo post-rebuild (no sustituye vacunas):

```text
./sddia-run.sh --help
# stderr lista --resume-execution; exit 0
./sddia-run.sh --resume-execution --inputs-file <json con execution_id de ledger interrupted de laboratorio>
# no INVALID_INPUT falta --execution-id
```

## Criterios de aceptación

| ID | Criterio | Oráculo mecánico |
|----|----------|------------------|
| **AC-1** | `execute-process --help` y `-h` (y por tanto `sddia-run.sh --help`) imprimen usage con `--resume-execution` y salen 0. | Vacuna `aut352_help_lists_resume_execution`. Ola 0: hoy `argumento desconocido`. |
| **AC-2** | `--resume-execution --inputs-file <json>` usa `execution_id` del JSON si falta el flag. JSON reanudable deja de devolver `falta --execution-id`. | Vacuna `aut352_resume_hydrates_execution_id_from_inputs_file`. Ola 0: repro con `async_inputs.json` de `43b68764-…`. |
| **AC-3** | `--inputs-file` sin ruta → `INVALID_INPUT` `requiere valor`. Sin id en flag ni JSON → `falta --execution-id`. Flag gana al JSON. | Vacunas `aut352_resume_inputs_file_requires_path`, `aut352_resume_missing_id_still_invalid`, `aut352_resume_flag_wins_over_file_id`. |
| **AC-4** | Timeout de proveedor (stdin, wait, JSON failed+timeout) en proceso genérico → fase `interrupted` + `PROVIDER_TIMEOUT`; ledger `interrupted`; F1 `resumable: true`. | Vacunas `aut352_provider_timeout_maps_interrupted`, `aut352_provider_timeout_json_failed_remaps`, `aut352_timeout_ledger_resumable`. |
| **AC-5** | Quota/unavailable siguen `failed`. `PROCESS_INTERRUPTED` intacto. PPR Triaje/Cosecha timeout conserva fail-soft. Resume de `failed` no-timeout sigue ilegal. | Vacunas `aut352_quota_stays_failed`, `aut352_ppr_timeout_keeps_fail_soft`; regresión `aut312_` / `aut321_` / `aut330_`. |
| **AC-6** | Vacunas `aut352_` verdes; regresión D10; rebuild `execute-process`; KA-TOR-01; cero `docs/todos/`; wrapper `sddia-run.sh` intacto (10 tests). | filtros D10; porcelain git-manager; `verify-compiled-capsules --json`. |

## Fuera de alcance

- Backfill de ledgers ya `failed` por timeout.
- Cambiar `run_cancel` para hidratar id desde `--inputs-file`.
- Relajar quota / unavailable / REQUIRE_CLI.
- Convertir timeout en error soft.
- Reescribir genoma `bug-fix` / `feature`.
- Parseo propio de flags en `sddia-run.sh`.
- Semillas Kaizen bajo `docs/todos/`.
- Reescribir `{persist}/_agent_handoff.md`.
- Bypass `SDDIA_SKIP_HOOKS` / `SDDIA_LAB_ALLOW_DIRTY` / `SDDIA_LAB_SKIP_PPR_ATTESTATION_ACCEPT`.

## Touchpoints (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/main.rs` | D1 `--help`/`-h` |
| `SddIA/engine/execute-process/src/engine/cli_async.rs` | D2–D4 + vacunas resume/help si viven aquí |
| `SddIA/engine/execute-process/src/engine/cli_inputs.rs` | solo si `load_overlay_inputs` reutiliza helpers; no romper AUT-332 |
| `SddIA/engine/execute-process/src/engine/agent_runtime.rs` | D5, D6, D8 + vacunas timeout |
| `SddIA/engine/execute-process/src/engine/executor.rs` | D7 solo si el corte reescribe `PROVIDER_TIMEOUT` |
| `SddIA/engine/execute-process/src/engine/residual_runner.rs` | D7 análogo si aplica |
| `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py` | D9 solo si se alinea el emit; si no, intacto |
| `docs/fixes/aut-352/` | `oracle-red.log` en Ola 0; resto en fases posteriores |

**Conservar:** allowlist resume AUT-321; skip/relaunch interrupted AUT-312; F1 `aut330_`; hidratación `persist_ref`/`project_slug` AUT-279/344; `WaitChildOutcome::Timeout` AUT-230; fail-soft PPR; wrapper 10 tests; timeout ≠ soft.

## Impacto en Documentación

- `impacts_doc: false`. El contrato vivo es el CLI/runtime de `execute-process` + esta spec. AUT-290 usage queda cubierto por D1 sin editar el genoma.

## Remisiones

| Ítem | Destino |
|------|---------|
| Semilla | **AUT-352** |
| Canal 1 async/resume/cancel | **AUT-290** |
| Resume `interrupted` | **AUT-312** |
| Resume `blocked` | **AUT-321** |
| F1 `blocked`/`failed` terminal | **AUT-330** |
| Wait/stdin timeout AUT-230 | **AUT-230** |
| `--inputs-file` fail-closed | **AUT-332** |
| Hydrate resume | **AUT-344** |
| L-TIMEOUT histórico | `kalma2-phase-barrier-timeout-persist` |
| Tormenta binaria | `KA-TOR-01` |
| Oráculo primero | `KZ-PRM-01` / `features-documentation-pattern` |

## Nota canal Linear

Cuerpo del issue **AUT-352** no materializado como fichero local (ni `AUT-352` ni `item.refined.md` de este ciclo en persist). El canal único leído es `.SddIA/state/tracker-outbound/AUT-352.jsonl`. Diseño anclado en semilla inyectada + `objectives.md` + evidencia de árbol + repro CLI en Diseño. Timeout de proveedor **no** se reprodujo en vivo en esta fase.

## Veredicto Dedalo

`dedalo_verdict: ok` — blueprint mecanizable (talla M); handoff a Tekton vía `plan.md`.
