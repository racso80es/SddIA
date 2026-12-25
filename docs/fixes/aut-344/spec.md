---
feature_name: aut-344
created: "2026-12-25"
process: bug-fix
phase: design
branch_name: fix/aut-344
persist_ref: docs/fixes/aut-344
pbi_ref: AUT-344
tracker_ref: AUT-344
execution_id: "0551f3c4-4c4f-463a-88f5-cb00961e0e86"
priority: high
effort_est: M
value_class: BLINDAJE
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - AUT-237
  - AUT-279
  - AUT-288
  - AUT-290
  - AUT-75
  - AUT-39
impacts_doc: false
dedalo_verdict: ok
---

# Spec — AUT-344: `project_slug` en resume síncrono y freno de DCC si `NO_APTO`

Entrada: `objectives.md` (misión inyectada, cuerpo truncado) + semilla de runtime **AUT-344** + canal tracker `.SddIA/state/tracker-outbound/AUT-344.jsonl`. PersistKind::Fix → `docs/fixes/aut-344` (`sw_cycle_persist` `resolve_persist_ref` kind `bug-fix` slug `aut-344` → `canonical: docs/fixes/aut-344`, `legacy_alias: false`).
Este `spec.md` más `plan.md` son el contrato de Tekton. Hay blueprint porque el arreglo cubre persistencia/hidratación de `project_slug`, waiver de semillas en resume, freno de `delivery_close` y vacunas `--lib` + rebuild KA-TOR-01 de `execute-process`.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — rama `fix/aut-344`, `persist_ref`, `execution_id`, misión truncada en «Dos defectos en execute-process:». Completar con semilla. |
| Semilla runtime AUT-344 | OK — (1) `cli_async::run_resume` / `project_slug` / resume síncrono / `resume_exempt_required_keys`; (2) `lifecycle_phase_action.rs` + `ValidationNoApto` + freno de `delivery_close`. |
| Canal Linear AUT-344 | `.SddIA/state/tracker-outbound/AUT-344.jsonl` registra refine/lifecycle. Cuerpo del issue **no** materializado como fichero local. |
| Índice `.SddIA/state/active-executions.json` | OK — 420 entradas; **0** con clave `project_slug`. Esta ejecución `0551f3c4-…` es síncrona (`process_name=bug-fix`, `persist_ref=docs/fixes/aut-344`, sin `async`/`pid`). |
| Workspace de esta ejecución | OK — solo `heartbeat.json` + `phase_reports.json`. **Sin** `async_inputs.json` (el snapshot de inputs solo lo escribe `--async`). |
| `cli_async.rs` `run_resume` | OK — carga `async_inputs.json` si existe; si no, `{}`; inyecta `resume`+`execution_id`; hidrata solo `persist_ref`; luego `run_process`. |
| `execution_registry.rs` | OK — `resume_exempt_required_keys` solo `bug-fix` → `["bug_summary"]`; `flush_active_execution` copia `persist_ref` y **no** `project_slug`. |
| `executor.rs` / `residual_runner.rs` `run_generic` | OK — hydrate `persist_ref` → defaults → `resume_exempt_required_keys` → `validate_process_inputs_ex`. |
| `resolver.rs` DEFAULTABLE | OK — `project_slug` es DEFAULTABLE (AUT-288). `feature_name`, `refactor_goal` y `refined_constraints` **no** lo son. |
| `agent_runtime.rs` + `kalma2-agent-runtime-cursor.py` | OK — MCP (`mcp_servers` / aduana Workspace 1×N) exige `project_root`, que en fallback sale de `inputs.project_slug` + `project_binding::bind`. Sin slug y sin `state.project_root` → payload sin MCP (`use_mcp=False`). |
| `lifecycle_phase_action.rs` | OK — `maybe_apply_validation_from_validacion`: `global != APTO` → `ValidationNoApto` (issue a In Progress). **No** detiene el bucle de fases. |
| `phase_capsules.rs` | OK — `capsule_feature_pbi_archive` con `global != APTO` devuelve `status: executed` + `skipped`. `capsule_feature_invoke_delivery_close` solo exige que exista `validacion.md`; **no** exige `APTO`. |
| `delivery-close-cycle.md` | OK — orden: Snapshot final → … → Materializar evolution → … → **Sello diff validacion**. El sello (`validacion_ready_for_seal`) exige `APTO` **después** de commits snapshot/evolution. |
| MCP `git_status` | `?? docs/fixes/aut-344/` |
| MCP `sw_cycle_persist` | `persist_ref: docs/fixes/aut-344`, `legacy_alias: false`. |
| `SddIA/core/cumulo.paths.json` | OK — `fixPath=docs/fixes`. |
| Oráculos de Diseño | `SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib` filtros `aut237_` (6 passed), `aut279_` (4 passed), `aut288_` (1 passed), `aut75_argos` (2 passed), `aut290_resume` (1 passed). Cero vacuna `aut344_`. |

Carga Dedalo: `cumulo.paths.json` leído (SSOT topológico); `features-documentation-pattern` v1.3.0 + proceso `bug-fix` v1.4.4 como pack activo; RBAC Tekton (`ecosystem-evolution`, `filesystem-ops`, `source-control`, `system-operations`) cubre `skill:filesystem-manager`, `skill:git-manager` y `skill:shell-executor`. Requisitos mecanizables: no escala a Mayeuta.

## Problema

### Defecto 1 — resume síncrono pierde `project_slug` (MCP silencioso) y puede caer en `INPUT_VALIDATION`

`--resume-execution` entra por `cli_async::run_resume`. El snapshot de inputs solo existe si el arranque fue `--async` (`async_inputs.json`). Una ejecución **síncrona** (caso de esta corrida y de la mayoría de `bug-fix`/`feature`/`refactorization` lab) no escribe ese fichero. El resume queda así:

```text
--resume-execution --execution-id <eid síncrono>
  async_inputs.json ausente → inputs = {}
  overlay CLI opcional
  resume=true, execution_id=<eid>
  hydrate persist_ref desde índice          ← AUT-279 (sí)
  defaults derivan branch_name/base_branch
  project_slug NO está en el índice         ← hueco
  validate_process_inputs_ex
```

Efectos verificados en código:

1. **Pérdida silenciosa de MCP.** `project_slug` es DEFAULTABLE: la validación **pasa**. En la fase de agente, `agent_runtime` solo adjunta `mcp_servers` si resuelve `project_root`. El fallback es `inputs.project_slug` → `project_binding::bind`. Sin slug, y con `state` fresco en `run_generic` (el resume de `workspace_init` ya `executed` no re-bindea), el payload sale sin MCP. El runtime Cursor trata `use_mcp=False` y **no** monta `sddia-workspace-server`. El agente escribe fuera de la aduana 1×N.
2. **`INPUT_VALIDATION` en feature/refactorization.** `resume_exempt_required_keys` solo exime `bug_summary` en `bug-fix` con workspace inicializado. Resume síncrono de `feature` sin `feature_name`, o de `refactorization` sin `refactor_goal` / `refined_constraints`, falla `INPUT_VALIDATION` aunque el workspace y el índice existan.
3. El índice vivo confirma el hueco de persistencia: 420/420 entradas sin `project_slug`.

### Defecto 2 — Verificación `NO_APTO` sigue a `delivery_close` y commitea antes del sello

Tras Argos, `executor` llama `maybe_apply_validation_from_validacion`. Si `validacion.md` tiene `global: NO_APTO`, se aplica `LifecycleMilestone::ValidationNoApto` (tracker → In Progress). El bucle **continúa**:

```text
Verificación executed + validacion NO_APTO
  → lifecycle ValidationNoApto          (sello tracker OK)
  → Cierre documental: skip executed     (global != APTO; no bloquea)
  → Cierre de entrega: validacion.md existe → invoca delivery-close-cycle
       Snapshot final          ← commit
       Materializar evolution  ← commit
       …
       Sello diff validacion   ← AQUÍ exige APTO y bloquea (validacion_not_apto)
```

Los commits snapshot/evolution ocurren **antes** de `diff_seal`. El proceso padre no frena la transición a `delivery_close` cuando el hito es `ValidationNoApto`.

## Reproducción (locked)

### D1

1. Arrancar `bug-fix` (o `feature`) **síncrono** con `project_slug` no vacío (p. ej. `core` o un piloto registrado). Confirmar workspace **sin** `async_inputs.json` y entrada de índice **sin** `project_slug`.
2. Dejar la ejecución en estado reanudable (`awaiting_agents` \| `interrupted` \| `blocked`).
3. `execute-process --resume-execution --execution-id <eid>` **sin** reinyectar `project_slug`.
4. Observado hoy: inputs post-hydrate no contienen `project_slug`; fase de agente sin `mcp_servers`.
5. Resume síncrono de `feature` sin `feature_name` → `INPUT_VALIDATION` / `missing: ["feature_name"]`. Resume de `refactorization` sin semillas → missing `refactor_goal` y/o `refined_constraints`.

### D2

1. Ciclo genérico con `validacion.md` `global: NO_APTO` tras Verificación.
2. El motor aplica `ValidationNoApto` y sigue a Cierre documental (`skipped`/`executed`) y Cierre de entrega.
3. DCC ejecuta Snapshot final / Materializar evolution y solo entonces Sello diff bloquea.

Ola 0 captura este rojo **antes** de mutar producto.

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| `run_resume` | Snapshot de inputs solo si `async_inputs.json`; sync = `{}` + hydrate `persist_ref` |
| Índice activo | `active_execution_entry*` no declara `project_slug`; `flush_active_execution` no lo copia |
| `resume_exempt_required_keys` | Solo `bug-fix` / `bug_summary`; ciego a `feature` y `refactorization` |
| MCP | `mcp_servers` depende de `project_root` vía `project_slug`; pérdida = `use_mcp=False` sin error de validación |
| `ValidationNoApto` | Sella tracker; no arma barrera de fases |
| doc_closure | `global != APTO` → `executed`+`skipped` (no corta downstream) |
| invoke DCC | Solo exige fichero `validacion.md`; no exige `APTO` |
| DCC genoma | Snapshot y evolution **antes** de Sello diff |

## Directrices (D1–D12)

| ID | Decisión |
|----|----------|
| **D1** | Persistir `project_slug` usable (trim no vacío) en la entrada de `.SddIA/state/active-executions.json` en **todo** `flush_active_execution` / upsert de ejecuciones síncronas y asíncronas. Si el slug de inputs está en blanco, **preservar** el ya guardado en la entrada (no borrar). |
| **D2** | En ejecuciones síncronas, materializar snapshot de resume `{workspace}/async_inputs.json` (mismo nombre que ya lee `run_resume`) la primera vez que haya `workspace_path` + inputs objeto, **sin** pisar un snapshot async ya escrito. Incluir `project_slug` cuando exista. DA-2: el JSON de workspace no introduce rutas absolutas de host nuevas. |
| **D3** | Hidratar `project_slug` en resume: si `resume_requested` y el input está en blanco, copiar el slug usable del índice. Semántica `set_if_blank` (no pisar overlay CLI). Ausencia de id/entrada/slug = no-op. Fallo de lectura del índice = `Err`. |
| **D4** | Orden locked en `run_resume` **y** en ambos `run_generic` (`executor`, `residual_runner`): hydrate `persist_ref` (AUT-279, intacto) → hydrate `project_slug` → defaults → `resume_exempt_required_keys` → validate. |
| **D5** | Ampliar `resume_exempt_required_keys` con workspace inicializado (mismo predicado AUT-237): `bug-fix` → `["bug_summary"]`; `feature` → `["feature_name"]`; `refactorization` → `["refactor_goal", "refined_constraints"]`. Otros procesos: `[]`. Sin resume o sin evidencia de init: `[]` (fail-closed). |
| **D6** | Conservar AUT-237 / AUT-279 / AUT-288: `bug_summary` sigue waived solo con phase_reports no vacío; `persist_ref` hydrate no se reescribe; `project_slug` sigue DEFAULTABLE. |
| **D7** | Predicado único en `lifecycle_phase_action`: `validacion_blocks_delivery_close(repo, inputs)` verdadero cuando `validacion.md` existe y `global` trim uppercase ≠ `APTO` (incluye `NO_APTO`). Ausencia de fichero = false (el invoke DCC ya espera/`awaiting_agents` si falta el fichero). |
| **D8** | Tras Verificación en procesos con cascada documental (`feature` \| `bug-fix` \| `refactorization`), si D7: armar barrera `reason=validation_no_apto` y **no** ejecutar `Cierre de entrega`. `Cierre documental` puede seguir skipped/`executed` como hoy. Ledger terminal `blocked` (reanudable AUT-321). |
| **D9** | ~~Cinturón en `capsule_feature_invoke_delivery_close`~~ **[Adenda P7 2026-12-25 — descartado]** Sustituido por D7+D8 en `lifecycle_phase_action.rs` + `executor.rs` (barrera `validation_no_apto` / `validacion_not_apto` sin `invoke_process_full("delivery-close-cycle")`; cero snapshot/evolution; validado en vivo EXEC `0551f3c4-…`). |
| **D10** | `global: APTO` conserva el camino actual (doc_closure + DCC). `ValidationApto` no arma barrera. `SDDIA_LAB_SKIP_DELIVERY_CLOSE` se conserva. |
| **D11** | Vacunas `--lib` prefijo `aut344_`, TempDir, 0 red, 0 mutación del repo real. Conservar `aut237_*`, `aut279_*`, `aut288_*`, `aut75_argos_*`, `aut290_resume_*`. Nombres de fichero ≤ 128 B. |
| **D12** | Rebuild KA-TOR-01 de `execute-process` (debug + release). Cero mutación de genoma de proceso. Cero `docs/todos/`. `impacts_doc: false`. |

Mapa locked post-fix:

| Entrada | Resultado |
|---------|-----------|
| Sync + `project_slug=core` → resume sin overlay | slug hidratado; snapshot o índice; MCP resoluble |
| Overlay CLI con slug distinto | overlay gana (`set_if_blank`) |
| Resume feature sin `feature_name`, workspace init | validación pasa |
| Resume feature sin init | `INPUT_VALIDATION` |
| Verificación `NO_APTO` | `ValidationNoApto` + **0** invocación DCC + 0 snapshot/evolution |
| Verificación `APTO` | DCC igual que hoy |

## Solución

### Ola 0 — oráculo en rojo (antes de mutar producto)

Tekton materializa `{persist_ref}/oracle-red.log` con evidencia **real**:

1. `fs_read` de `cli_async.rs` `run_resume` (carga `async_inputs.json` / `{}`; hydrate solo `persist_ref`).
2. `fs_read` de `execution_registry.rs` (`resume_exempt_required_keys`, `flush_active_execution`, entry sin `project_slug`).
3. `fs_read` de `executor.rs` / `residual_runner.rs` precuela de `run_generic`.
4. `fs_read` de `lifecycle_phase_action.rs` `maybe_apply_validation_from_validacion` y de `phase_capsules.rs` invoke DCC / pbi_archive `global != APTO`.
5. Lectura de índice: 0 entradas con `project_slug`; esta ejecución sync sin `async_inputs.json`.
6. `sddia-qa run-cargo-test --json -- -p execute-process --lib` filtros `aut237_` `aut279_` `aut75_argos` → verdes actuales; ausencia de `aut344_`.

Queda prohibido mutar fuentes de producto hasta capturar ese rojo.

### L1 — Persistencia e hidratación de `project_slug` + snapshot sync (AC-1, AC-2)

En `execution_registry.rs`:

1. Extender entry / `flush_active_execution` con D1.
2. Helper de snapshot sync D2 (escritura atómica; no pisar fichero existente).
3. `hydrate_project_slug_from_active_execution` D3 (espejo de AUT-279).

En `cli_async.rs` `run_resume`: tras hydrate de `persist_ref`, llamar hydrate de `project_slug` (D4).

Vacuna: índice con slug + resume inputs blank → slug restaurado; overlay no se pisa.

### L2 — Precuela en ambos motores + waiver de semillas (AC-3, AC-4)

1. `executor::run_generic` y `residual_runner::run_generic`: hydrate slug **antes** de defaults (D4). Test estructural al estilo `aut279_ac4`.
2. Ampliar `resume_exempt_required_keys` (D5).

### L3 — Freno `ValidationNoApto` → no DCC (AC-5, AC-6)

1. Predicado D7 en `lifecycle_phase_action.rs`.
2. Barrera D8 en `executor.rs` tras Verificación (simulated y runtime).
3. ~~Cinturón D9 en `capsule_feature_invoke_delivery_close`~~ **[Adenda P7]** Barrera D8 en `executor.rs` (sin editar `phase_capsules.rs`).

Vacunas: `NO_APTO` → `Cierre de entrega` `blocked` / `validacion_not_apto` (vacunas `aut344_no_apto_sets_delivery_gate`, `aut344_validation_no_apto_barrier_blocks_delivery_close_phase`); `APTO` no arma barrera.

### L4 — Vacunas y rebuild (AC-7)

| Vacuna | Oráculo |
|--------|---------|
| `aut344_flush_persists_project_slug` | flush con slug → índice contiene `project_slug` |
| `aut344_flush_blank_slug_preserves_prior` | segundo flush sin slug no borra el previo |
| `aut344_hydrate_project_slug_on_resume` | resume + slug blank → hidrata; no pisa overlay |
| `aut344_sync_resume_snapshot_written` | flush sync escribe `async_inputs.json` con slug; no pisa snapshot previo |
| `aut344_resume_exempt_feature_and_refactor_seeds` | waiver D5 con workspace init; sin init = `[]` |
| `aut344_both_run_generic_hydrate_slug_before_defaults` | ambos `run_generic` hidratan slug antes de defaults |
| `aut344_no_apto_blocks_delivery_close_invoke` | `validacion.md` `NO_APTO` → invoke DCC `blocked` / `validacion_not_apto` / 0 child |
| `aut344_apto_does_not_block_delivery_gate` | `global: APTO` no dispara D7 |
| regresión | `aut237_*` `aut279_*` `aut288_*` `aut75_argos_*` |

Comandos (host autorizado; Cerbero MCP permite `SddIA/target/release/sddia-qa`):

```text
SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut344_
SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut237_
SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut279_
```

Rebuild KA-TOR-01:

```text
cargo build --manifest-path SddIA/Cargo.toml --workspace
cargo build --release --manifest-path SddIA/Cargo.toml --workspace
SddIA/target/release/sddia-qa verify-compiled-capsules --json
```

## Criterios de aceptación

| ID | Criterio | Oráculo mecánico |
|----|----------|------------------|
| **AC-1** | Toda ejecución (sync/async) que aporte `project_slug` lo persiste en `active-executions.json`. Flush posterior sin slug no lo borra. | Vacunas `aut344_flush_persists_project_slug`, `aut344_flush_blank_slug_preserves_prior`. Ola 0: 0/420 entradas con slug. |
| **AC-2** | `--resume-execution` de una corrida **síncrona** restaura `project_slug` (snapshot y/o índice) si el overlay no lo trae. Overlay no vacío se conserva. | Vacunas `aut344_hydrate_project_slug_on_resume`, `aut344_sync_resume_snapshot_written` + `run_resume` llama hydrate. |
| **AC-3** | Tras resume, inputs con slug permiten resolver `project_root` / bind; el payload de agente puede adjuntar MCP. Sin slug inventado si el índice no lo tiene. | Test de hydrate + bind TempDir con índice `.SddIA/projects/<slug>.md`; miss = slug sigue blank. |
| **AC-4** | Resume con workspace inicializado exime `bug_summary` \| `feature_name` \| `refactor_goal`+`refined_constraints` según proceso. Sin init, `INPUT_VALIDATION` fail-closed. Ambos `run_generic` hidratan slug antes de defaults. | Vacunas `aut344_resume_exempt_feature_and_refactor_seeds`, `aut344_both_run_generic_hydrate_slug_before_defaults` + regresión `aut237_*`. |
| **AC-5** | Verificación con `global: NO_APTO` aplica `ValidationNoApto` y **no** entra a `delivery-close-cycle` (ni snapshot ni evolution). Fricción `validacion_not_apto`. | Vacuna `aut344_no_apto_blocks_delivery_close_invoke` + test de barrera executor `validation_no_apto`. |
| **AC-6** | `global: APTO` no dispara el freno; DCC sigue el camino actual. `ValidationApto` intacto. | Vacuna `aut344_apto_does_not_block_delivery_gate` + `aut75_argos_apto_sets_validated`. |
| **AC-7** | Vacunas `aut344_` verdes; regresión citada; rebuild `execute-process`; KA-TOR-01; cero `docs/todos/`; genomas de proceso intactos. | `run-cargo-test` filtros D11; porcelain git-manager; `verify-compiled-capsules --json`. |

## Fuera de alcance

- Reordenar fases del genoma `delivery-close-cycle` (snapshot/evolution vs sello). El freno es **no entrar** a DCC si `NO_APTO`.
- Reescribir `validacion_ready_for_seal` (sigue siendo el cinturón interno de DCC si alguien lo invoca directo).
- Inferir `project_slug` vía `self_hosted_project_slug` en resume (el arreglo es persistir/hidratar el valor original, no adivinar).
- Persistir secretos o rehidratar el cuerpo PBI (AUT-283 vive en `workspace_init`).
- Cambiar el runtime Python Cursor salvo que un test demuestre que `use_mcp` ignora un slug ya hidratado (hoy no es el caso).
- Semillas Kaizen bajo `docs/todos/`.
- Reescribir `{persist}/_agent_handoff.md`.
- Bypass `SDDIA_SKIP_HOOKS` / `SDDIA_LAB_ALLOW_DIRTY` / `SDDIA_LAB_SKIP_DIFF_SEAL*`.

## Touchpoints (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/execution_registry.rs` | D1–D3, D5 + vacunas de índice/waiver |
| `SddIA/engine/execute-process/src/engine/cli_async.rs` | hydrate slug en `run_resume` |
| `SddIA/engine/execute-process/src/engine/executor.rs` | hydrate slug pre-defaults; barrera D8 |
| `SddIA/engine/execute-process/src/engine/residual_runner.rs` | hydrate slug pre-defaults |
| `SddIA/engine/execute-process/src/engine/lifecycle_phase_action.rs` | predicado D7 |
| `SddIA/engine/execute-process/src/engine/phase_capsules.rs` | ~~cinturón D9~~ **[Adenda P7]** no tocado; D8 sustituye |
| `docs/fixes/aut-344/` | `oracle-red.log` en Ola 0; resto en fases posteriores |

**Conservar:** `hydrate_persist_ref_from_active_execution`; waiver AUT-237 `bug_summary`; DEFAULTABLE `project_slug`; `aut75_argos_*`; orden de fases DCC; `validacion_ready_for_seal`; `SDDIA_LAB_SKIP_DELIVERY_CLOSE`.

## Impacto en Documentación

- `impacts_doc: false`. El contrato vivo es el motor `execute-process` + esta spec.

## Remisiones

| Ítem | Destino |
|------|---------|
| Semilla | **AUT-344** |
| Waiver `bug_summary` en resume | **AUT-237** |
| Hydrate `persist_ref` | **AUT-279** |
| `project_slug` DEFAULTABLE | **AUT-288** |
| CLI resume / índice | **AUT-290** |
| Hito `ValidationNoApto` | **AUT-75** |
| Sello diff exige APTO | **AUT-39** / `diff_seal.rs` |
| Tormenta binaria | `KA-TOR-01` |
| Oráculo primero | `KZ-PRM-01` / `features-documentation-pattern` |

## Nota canal Linear

Cuerpo del issue **AUT-344** no materializado vía adaptador Linear/MCP. Diseño anclado en semilla inyectada + `objectives.md` + evidencia de árbol + índice vivo + tests de regresión corridos en Diseño.

## Veredicto Dedalo

`dedalo_verdict: ok` — blueprint mecanizable (talla M); handoff a Tekton vía `plan.md`.
