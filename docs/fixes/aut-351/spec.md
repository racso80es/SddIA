---
feature_name: aut-351
created: "2026-12-29"
process: bug-fix
phase: design
branch_name: fix/aut-351
persist_ref: docs/fixes/aut-351
pbi_ref: AUT-351
tracker_ref: AUT-351
execution_id: "d460862a-1850-4a1a-8963-5089d5da6764"
priority: high
effort_est: M
value_class: BLINDAJE
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - AUT-335
  - AUT-336
  - AUT-290
  - AUT-135
  - AUT-175
  - MAN-34
impacts_doc: false
dedalo_verdict: ok
---

# Spec — AUT-351: índice F1 de refine-item y delivery-close-cycle, propagación de blocking_findings al padre y envelope de error de refine-item

Entrada: `objectives.md` (misión inyectada) + semilla de runtime **AUT-351** + canal tracker `.SddIA/state/tracker-outbound/AUT-351.jsonl`. PersistKind::Fix → `docs/fixes/aut-351` (`sw_cycle_persist` `resolve_persist_ref` kind `bug-fix` slug `aut-351` → `canonical: docs/fixes/aut-351`, `legacy_alias: false`).
Este `spec.md` más `plan.md` son el contrato de Tekton. Hay blueprint porque el arreglo cubre dos handlers despachados en `run_process` (fuera de `executor` y de `residual_runner`), la cápsula padre de Cierre de entrega, el envelope de error de `refine-item`, vacunas `--lib` y rebuild KA-TOR-01 de `execute-process`.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — rama `fix/aut-351`, `persist_ref`, `execution_id`, misión completa. |
| Semilla runtime AUT-351 | OK — tres huecos: (1) registrar `refine-item` y `delivery-close-cycle` directo en índice F1; (2) propagar `blocking_findings` de hijos DCC al proceso padre; (3) preservar `execution_id` y `open_questions[]` completos en errores de `refine-item` (`run.rs:134`). |
| Canal Linear AUT-351 | `.SddIA/state/tracker-outbound/AUT-351.jsonl` registra refine (2026-12-29T16:40Z) y lifecycle `bug-fix` (16:43Z). Cuerpo del issue **no** materializado como fichero local `AUT-351`. |
| MCP `sw_cycle_persist` | `persist_ref: docs/fixes/aut-351`, `legacy_alias: false`. |
| MCP `git_status` | `?? docs/fixes/aut-351/` |
| `SddIA/core/cumulo.paths.json` | OK — `fixPath=docs/fixes`. |
| `.SddIA/project.md` | OK — `tracker.provider: linear`. |
| `engine/mod.rs` `run_process` | OK — `refine-item` → `handlers::refine_item::run`; `delivery-close-cycle` → `delivery_close::run`. Ambos retornan **antes** de `executor::handles` y de `residual_runner::run`. |
| AUT-335 | OK — indexó `cli-detach` y `residual_runner::run_generic`. D4 dejó fuera handlers tempranos sin workspace. `refine-item` y DCC tienen workspace propio y siguen fuera de ese flush. |
| Índice vivo `.SddIA/state/active-executions.json` | OK — 467 entradas: `feature` 255, `bug-fix` 136, `pull-request-review` 43, `refactorization` 16, `accept-pr` 16, `event-creator` 1. **Cero** `refine-item`. **Cero** `delivery-close-cycle`. |
| Repro F1 (ELF `SddIA/target/release/sddia-qa`) | OK — `execution-status --json --execution-id 2c196db6-26f5-4753-8f16-a29b27108877` (`refine-item` AUT-336, workspace con `verdict.json`) → `NOT_FOUND`. `e9cae919-30c4-4a7b-a9e9-7d88f98459dd` (DCC AUT-349, telemetría `completed`) → `NOT_FOUND`. Control: `d460862a-1850-4a1a-8963-5089d5da6764` (`bug-fix` vía executor) → `success: true`. |
| `refine_item/run.rs` | OK — L327 asigna `execution_id` y crea workspace. L132-138 `mayeuta_failure` emite fractura y `return Err(detail)` (L134 formatea el detalle). `main` mapea `Err` a `OrchestratorEnvelope::failure` con `data: None`. `envelope_status` sí incluye `execution_id` y `open_questions` en caminos `Ok`. |
| `delivery_close.rs` `run` | OK — `bootstrap_workspace` + bucle de fases + envelope. Cero `flush_active_execution`. Cero `blocking_findings` en `data`. `apply_failed_phase_fields` sí rellena `failed_phase*`. |
| `phase_capsules.rs` `capsule_feature_invoke_delivery_close` | OK — usa `invoke_process_full`. Éxito y fail-soft copian `data`. Hard-fail L2337 `return Err(err)`: el padre recibe sólo la cadena. Executor L989-991 escribe `status: failed` + `error` y descarta `blocking_findings`. |
| AUT-336 | OK — F1 proyecta `blocking_findings` desde workspace indexado. Sin entrada F1, DCC bloqueado no es diagnosticable por `execution-status`. |
| Oráculos de Diseño | `SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut335_` → 8 passed; `aut351_` → 0 tests. |

Carga Dedalo: `cumulo.paths.json` leído (SSOT topológico); `features-documentation-pattern` v1.3.0 + proceso `bug-fix` v1.4.4 como pack activo; RBAC Tekton (`ecosystem-evolution`, `filesystem-ops`, `source-control`, `system-operations`) cubre `skill:filesystem-manager`, `skill:git-manager` y `skill:shell-executor`. Requisitos mecanizables: no escala a Mayeuta.

## Problema

`sddia-qa execution-status` lee exclusivamente `.SddIA/state/active-executions.json`. AUT-335 cubrió detach y residual. `run_process` sigue despachando `refine-item` y `delivery-close-cycle` por handlers dedicados que **nunca** llaman `flush_active_execution`.

```text
CLI --process refine-item | delivery-close-cycle
  → run_process
  → handlers::refine_item::run  |  delivery_close::run
  → workspace sí, índice F1 no

F1: execution-status --execution-id <id>
  → lookup miss → NOT_FOUND
```

El padre `feature` / `bug-fix` / `refactorization` invoca DCC como hijo. Si el hijo termina `blocked`/`failed` causal, `capsule_feature_invoke_delivery_close` reduce el envelope a `Err(error_string)`. El proceso padre pierde `blocking_findings`, `blocked_phase` y el `execution_id` del hijo. F1 del padre queda `blocked`/`failed` sin hallazgos del cierre.

En `refine-item`, un fallo de Mayeuta (`blocked`/`failed`) sale por `mayeuta_failure` → `Err(detail)`. El CLI emite `OrchestratorEnvelope::failure`: `data` ausente, sin `execution_id` y sin `open_questions[]`. El operador no puede reanudar ni leer las preguntas abiertas. El mismo patrón aplica a otros `Err` posteriores a la asignación de `execution_id` (`?` de fetch, `read_verdict`, sello tracker, `emit_refined`).

## Reproducción (locked)

1. `fs_read` de `engine/mod.rs`: `refine-item` y `delivery-close-cycle` retornan antes de residual/executor.
2. `fs_read` de `refine_item/run.rs` L132-138 y L327-333: workspace sí; cero `flush_active_execution`; L134 `Err`.
3. `fs_read` de `delivery_close.rs` `run`: `bootstrap_workspace` sin flush F1; `data` sin `blocking_findings`.
4. `fs_read` de `phase_capsules.rs` L2310-2337: hard-fail → `Err(err)`.
5. Índice vivo: 0 `process_name: refine-item`; 0 `process_name: delivery-close-cycle`.
6. F1 sobre `2c196db6-26f5-4753-8f16-a29b27108877` → `NOT_FOUND`.
7. F1 sobre `e9cae919-30c4-4a7b-a9e9-7d88f98459dd` → `NOT_FOUND`.
8. Control F1 sobre el `bug-fix` actual → `success: true`.
9. TempDir: `mayeuta_failure` / `run` con Mayeuta `failed` → envelope CLI sin `data.execution_id` ni `data.open_questions`.
10. Fixture padre: hijo DCC `blocked` con `friction_id` → fase padre `Cierre de entrega` sólo con `error` string.

Ola 0 captura este rojo **antes** de mutar producto.

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| Despacho | `run_process` saca `refine-item` y DCC del motor que ya indexa (executor/residual) |
| Escritor F1 | `flush_active_execution` vive en executor, residual y detach; esos dos handlers no lo invocan |
| Lector F1 | miss = `NOT_FOUND`; el lector AUT-336 es correcto |
| Hijo DCC | envelope rico (`execution_report.phases`, `failed_phase*`); el padre hard-fail tira `data` |
| Padre | `Err(e)` del execute_feature_phase → fase con `error` string |
| Error refine | `mayeuta_failure` y `?` posteriores → `Err(String)` → `failure()` sin `data` |
| Preguntas | `envelope_status` ya serializa `open_questions` completo; el camino error no pasa por ahí |

## Directrices (D1–D12)

| ID | Decisión |
|----|----------|
| **D1** | `refine_item::run`: tras crear el workspace (L332-333), `flush_active_execution(..., "refine-item", Some(eid), Some(ws_rel), inputs, "running", &[])`. Al terminar, flush con estado F1 mapeado (D3). Reutilizar el helper AUT-335: preservar `pid`/`pgid`/`async`/`cancelled_at`; ledger `cancelled` no se pisa; upsert fail-soft `eprintln`. Paths de ledger relativos (DA-2). |
| **D2** | `delivery_close::run`: tras `normalize_dcc_execution_identity` + `bootstrap_workspace`, flush `running`. Al cierre, flush `final_active_status_from_reports(&phase_reports, cut_for_interrupt)`. `trunk_direct_close`: indexar con `execution_id` de inputs o UUID nuevo, workspace `.SddIA/workspaces/delivery-close-cycle/{eid}` (crear dir), flush `running` al entrar y `completed`/`failed` al salir. |
| **D3** | Mapa F1 de `refine-item`: `refined` → `completed`; `awaiting_agents` → `awaiting_agents`; `needs_clarification` / `conflict` / `blocked` → `blocked`; envelope `success: false` → `failed`. |
| **D4** | Persistir `{ws}/phase_reports.json` y `{ws}/execution_report.json` en DCC y en `refine-item` al cierre, para que F1 AUT-336 proyecte diagnóstico cuando el estado sea `blocked`/`failed`. Allowlist de lectura F1 intacta. |
| **D5** | Envelope DCC: cuando el veredicto no es success, `data.blocked_phase` y `data.blocking_findings` según AUT-336 D-PHASE / D-FINDINGS (sin DTO: `friction_id:{v}`, `reason:{v}`, `message:{v}`; si falta `message` y hay `error` string, `message:{error}`). Éxito → `blocked_phase: null`, `blocking_findings: []`. Incluir `execution_id` del hijo (ya previsto). |
| **D6** | `capsule_feature_invoke_delivery_close`: hard-fail **deja de** `return Err(err)`. Devuelve `Ok` de fase con `status` = `blocked` si el hijo causal está `blocked`, si no `failed`; copia `error`, `blocking_findings` (array completo, mismo orden), `blocked_phase`, `child_execution_id` = `data.execution_id` del hijo, `delivery_close` = `data`. Fail-soft conserva `fail_soft: true` y **también** copia `blocking_findings` si el hijo los trae. |
| **D7** | Tras copiar la fase padre, el envelope del proceso padre incluye `data.blocking_findings` y `data.blocked_phase` tomados de la fase `Cierre de entrega` cuando esa fase es causal. `copy_delivery_close_into_state` añade esas claves al copiar `data` del hijo. |
| **D8** | `mayeuta_failure` recibe `execution_id`, `ws`, `open_questions` y devuelve `Ok(envelope)` con `success: false`, `status_code/exit_code: 1`, `error` = detalle L134, `data.execution_id`, `data.workspace_path` relativo, `data.open_questions` = array **completo** (todas las strings no vacías, orden original, sin tope de longitud). Si aún no hay veredicto, `open_questions: []`. Fractura Mayeuta se conserva. |
| **D9** | Tras asignar `execution_id` en `run`, ningún error sale como `Err(String)` hacia `run_process`. Mapear a envelope D8. Extraer `open_questions` de `verdict.json` / `refine_output.json` si ya existen; si no, `[]`. Errores previos a `execution_id` (`item_ref` / `project_slug`) generan UUID, lo incluyen en `data` y `open_questions: []`. |
| **D10** | Caminos `Ok` actuales (`refined`, `needs_clarification`, `awaiting_agents`, `conflict`, `blocked` por erosión) conservan `success: true` y el `open_questions` vigente. AUT-135 `phases_for_terminal` intacto. AUT-175 inmutabilidad tracker intacta. |
| **D11** | Vacunas `--lib` prefijo `aut351_`, TempDir, 0 red, 0 mutación del índice vivo. Nombres ≤ 128 B. Conservar `aut335_*` (8), `aut135_*` / fases refine, `aut336_*` en `sddia-qa` (lector intacto). Cero backfill de ids históricos (`2c196db6…`, `e9cae919…` siguen `NOT_FOUND`). |
| **D12** | Rebuild KA-TOR-01 de `execute-process` (debug + release). `sddia-qa` no cambia de código. KZ-PRM-05: crate de binario residente → `cargo build --workspace` y `--release`. Cero genoma de proceso. Cero `docs/todos/`. `impacts_doc: false`. Git sólo `skill:git-manager`. |

Mapa locked post-fix:

| Entrada | Resultado |
|---------|-----------|
| `refine-item` en curso o cerrado | F1 hit; `process_name: refine-item`; `workspace_path` relativo |
| DCC hijo o standalone | F1 hit; `process_name: delivery-close-cycle` |
| DCC hijo blocked con `friction_id` | padre `Cierre de entrega` lleva `blocking_findings: ["friction_id:…"]` y `child_execution_id` |
| Mayeuta `failed`/`blocked` | envelope `success: false` con `data.execution_id` y `data.open_questions` (completos o `[]`) |
| F1 sobre id histórico refine/DCC | sigue `NOT_FOUND` |
| feature/bug-fix executor, residual, detach | sin cambio de contrato |

## Solución

### Ola 0 — oráculo en rojo (antes de mutar producto)

Tekton materializa `{persist_ref}/oracle-red.log` con evidencia **real**:

1. `fs_read` de `engine/mod.rs` despacho directo refine-item / DCC.
2. `fs_read` de `run.rs` L132-138 y `delivery_close.rs` `run` sin `flush_active_execution`.
3. `fs_read` de `phase_capsules.rs` L2337 `Err(err)`.
4. F1 `NOT_FOUND` de `2c196db6-26f5-4753-8f16-a29b27108877` y `e9cae919-30c4-4a7b-a9e9-7d88f98459dd`; índice 0+0; control bug-fix hit.
5. `aut335_` 8 passed; `aut351_` 0 tests.
6. Vacuna roja añadida **primero**: `aut351_refine_item_indexes_f1` (o aserción equivalente) falla sobre el binario actual.

Queda prohibido mutar handlers, DCC o la cápsula padre hasta capturar ese rojo. Añadir el test en rojo forma parte de Ola 0.

### L1 — Índice F1 directo (AC-1, AC-2)

Helper interno único (p. ej. en `execution_registry` o llamada directa a `flush_active_execution`) usado por ambos handlers. Orden refine-item:

```text
execution_id (inputs o UUID)
crear workspace
flush running
… cuerpo actual …
persist reports
flush estado D3
```

Orden DCC:

```text
normalize identity → bootstrap → flush running
… fases …
persist reports
flush final_active_status_from_reports
```

### L2 — Propagación blocking_findings (AC-3)

1. DCC rellena `data.blocking_findings` / `data.blocked_phase` (D5).
2. Padre copia esos campos a la fase y al envelope (D6–D7).
3. Hard-fail del hijo sigue haciendo fallar el padre (`aggregate_execution_terminal`); el padre ahora **sabe por qué**.

### L3 — Envelope de error refine-item (AC-4)

`mayeuta_failure` y el resto de errores post-`execution_id` emiten envelope con `data`. `OrchestratorEnvelope::failure` queda para panics / errores de parse CLI ajenos a este handler.

### L4 — Vacunas y rebuild (AC-5)

| Vacuna | Oráculo |
|--------|---------|
| `aut351_refine_item_indexes_f1` | TempDir `refine_item::run` (fixture mínimo o error temprano post-workspace) → `lookup_active_execution` hit, `process_name`, path relativo |
| `aut351_dcc_indexes_f1` | TempDir `delivery_close::run` con skips de lab → lookup hit |
| `aut351_dcc_envelope_emits_blocking_findings` | fases con `blocked` + `friction_id` → `data.blocking_findings` contiene `friction_id:…` |
| `aut351_parent_copies_child_blocking_findings` | helper de cápsula con envelope hijo blocked → fase padre con findings + `child_execution_id`; **no** `Err` |
| `aut351_mayeuta_failure_keeps_execution_id_and_questions` | Mayeuta failed; `verdict.json` con `open_questions: ["q1","q2"]` → envelope `data.execution_id` igual al input y `open_questions` idéntico y completo |
| `aut351_refine_error_without_verdict_questions_empty` | fallo Mayeuta sin verdict → `open_questions: []` y `execution_id` presente |
| regresión | `aut335_` (8) |

Comandos (host autorizado; Cerbero MCP permite `SddIA/target/release/sddia-qa`):

```text
SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut351_
SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut335_
```

Rebuild KA-TOR-01:

```text
cargo build --manifest-path SddIA/Cargo.toml --workspace
cargo build --release --manifest-path SddIA/Cargo.toml --workspace
SddIA/target/release/sddia-qa verify-compiled-capsules --json
```

Humo post-rebuild (no sustituye vacunas; no usar ids históricos como gate):

```text
# corrida nueva refine-item de laboratorio con execution_id conocido
SddIA/target/release/sddia-qa execution-status --json --execution-id <id de esa corrida>
# success true; process_name refine-item; 0 NOT_FOUND
```

## Criterios de aceptación

| ID | Criterio | Oráculo mecánico |
|----|----------|------------------|
| **AC-1** | Toda corrida `refine-item` con workspace materializado deja entrada F1 con `process_name: refine-item`, `workspace_path` relativo y estado D3. F1 deja de ser `NOT_FOUND` para esa corrida. | Vacuna `aut351_refine_item_indexes_f1`. Ola 0: F1 refine histórico `NOT_FOUND`; índice 0 refine-item. |
| **AC-2** | Toda corrida `delivery-close-cycle` (standalone, hijo o `trunk_direct`) deja entrada F1 análoga. | Vacuna `aut351_dcc_indexes_f1`. Ola 0: F1 DCC histórico `NOT_FOUND`; índice 0 DCC. |
| **AC-3** | Si el hijo DCC termina blocked/failed causal, el padre expone `blocking_findings` completos del hijo (y `blocked_phase` / `child_execution_id`) en la fase `Cierre de entrega` y en `data` del envelope padre. | Vacunas `aut351_dcc_envelope_emits_blocking_findings`, `aut351_parent_copies_child_blocking_findings`. |
| **AC-4** | Errores de `refine-item` (incluido Mayeuta L134) emiten envelope con `data.execution_id` y `data.open_questions` array completo. | Vacunas `aut351_mayeuta_failure_keeps_execution_id_and_questions`, `aut351_refine_error_without_verdict_questions_empty`. |
| **AC-5** | Vacunas `aut351_` verdes; regresión `aut335_` (8); rebuild `execute-process`; KA-TOR-01; cero `docs/todos/`; lector `execution-status` intacto. | filtros D11; porcelain git-manager; `verify-compiled-capsules --json`. |

## Fuera de alcance

- Backfill de workspaces históricos refine-item / DCC.
- Indexar el resto de handlers tempranos de `run_process` (kalma2, telegram, email, route-*, …).
- Cambiar el lector `execution_status.rs` / schema AUT-336.
- Relajar fail-soft padre L-FAILSOFT-PADRE ni gates DCC.
- Reescribir genoma `refine-item` / `delivery-close-cycle` / `bug-fix`.
- Semillas Kaizen bajo `docs/todos/`.
- Reescribir `{persist}/_agent_handoff.md`.
- Bypass `SDDIA_SKIP_HOOKS` / `SDDIA_LAB_ALLOW_DIRTY` / `SDDIA_LAB_SKIP_PPR_ATTESTATION_ACCEPT`.

## Touchpoints (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/handlers/refine_item/run.rs` | D1, D3, D4, D8–D10 + vacunas refine |
| `SddIA/engine/execute-process/src/engine/delivery_close.rs` | D2, D4, D5 + vacunas DCC |
| `SddIA/engine/execute-process/src/engine/phase_capsules.rs` | D6–D7 cápsula padre |
| `SddIA/engine/execute-process/src/engine/executor.rs` | sólo si hace falta proyectar findings de la fase DCC al `data` padre |
| `SddIA/engine/execute-process/src/engine/execution_registry.rs` | sólo si el mapa D3 o un helper de flush se extrae aquí |
| `docs/fixes/aut-351/` | `oracle-red.log` en Ola 0; resto en fases posteriores |

**Conservar:** flush executor/residual/detach AUT-335; lector F1 AUT-336; `normalize_dcc_execution_identity`; fail-soft DCC; AUT-135 fases refine; AUT-175; `invoke_process_full` (sigue siendo la vía del hijo).

## Impacto en Documentación

- `impacts_doc: false`. El contrato vivo es el índice F1 + envelopes de `execute-process` + esta spec.

## Remisiones

| Ítem | Destino |
|------|---------|
| Semilla | **AUT-351** |
| Índice residual/detach | **AUT-335** |
| Proyección F1 findings | **AUT-336** |
| Canal 1 status | **AUT-290** |
| Fases honestas refine-item | **AUT-135** |
| Clarification inmutable | **AUT-175** |
| Write-ahead / índice | **MAN-34** |
| Tormenta binaria | `KA-TOR-01` |
| Oráculo primero | `KZ-PRM-01` / `features-documentation-pattern` |

## Nota canal Linear

Cuerpo del issue **AUT-351** no materializado como fichero local (ni `AUT-351` ni `item.refined.md` de este ciclo en persist). El canal único leído es `.SddIA/state/tracker-outbound/AUT-351.jsonl`. Diseño anclado en semilla inyectada + `objectives.md` + evidencia de árbol + repro F1 en Diseño.

## Veredicto Dedalo

`dedalo_verdict: ok` — blueprint mecanizable (talla M); handoff a Tekton vía `plan.md`.
