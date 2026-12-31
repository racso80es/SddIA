---
feature_name: aut-366
created: "2026-12-31"
updated: "2026-12-31"
process: feature
purpose: Especificación técnica — refine-item emite su registro al ledger diario reutilizando el peaje y execution-status proyecta verdict/open_questions/brief del workspace refine-item (AUT-366)
base: main
scope: >-
  execute-process: enganche del tramo ledger del peaje (build_peaje_execution_telemetry +
  telemetry_execution_ledger) al cierre terminal de handlers::refine_item::run;
  sddia-qa: proyección aditiva RO verdict/open_questions/brief para process_name refine-item;
  centinelas null; DA-2; vacunas --lib aut366_; schema 1.0.0 intacto
branch_name: feat/aut-366
persist_ref: docs/features/aut-366
pbi_ref: AUT-366
tracker_ref: AUT-366
execution_id: "94ebb9e8-3a8b-4f0e-83f5-b1fd7429c90f"
refinement_execution_id: "ceaaf32d-88a0-432c-be00-99c3dc1e63c5"
norm_ref: features-documentation-pattern
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
mayeuta_verdict: ok
laudo: aut-366-refine-item-telemetry-and-status-projection-additive
dedalo_verdict: ok
depends_on:
  - AUT-336
effort_est: S
value_class: OBSERVABILIDAD
---

# Especificación técnica — aut-366 (`AUT-366`)

Entrada: `objectives.md` + `clarify.md` (laudos L-*, AC-1…AC-7) + cuerpo canónico `item.refined.md` del refine `ceaaf32d-88a0-432c-be00-99c3dc1e63c5` (verdict `refined`, `open_questions: []`). Dependencia en árbol: **AUT-336** (proyección aditiva `verdict`/`blocked_phase`/`blocking_findings`, ya en `main`). PersistKind::Feature → `docs/features/aut-366`.

Esta spec cierra las tres decisiones que Mayeuta delegó a Dedalo (punto de enganche del peaje, semántica exacta de **L-PARITY**, versión del `$id` — **L-SCHEMA**) y fija contrato, algoritmo, vacunas y límites. **No** reabre el laudo. Hay blueprint (`plan.md`) porque la forja toca dos crates (`execute-process`, `sddia-qa`), exige Ola 0 y rebuild KA-TOR-01.

## 0. Inventario de evidencia (revalidado Dedalo, 2026-12-31)

| Hecho | Evidencia viva |
|-------|----------------|
| Despacho | `SddIA/engine/execute-process/src/engine/mod.rs` L293–L295: `if canonical == "refine-item" { return handlers::refine_item::run(repo, process_inputs); }` — retorno directo, sin peaje. |
| Cierre del handler | `handlers/refine_item/run.rs` `pub fn run` (L479–L540): `flush_refine_index(…, "running")` → `run_refine_body` → `persist_refine_reports(&ws, &envelope)` → `flush_refine_index(…, refine_f1_status(&envelope))` → `Ok(envelope)`. Sin `Instant`, sin telemetría. |
| Estados F1 | `refine_f1_status` (run.rs L242–L258): `!success` → `failed`; `data.status` `refined` → `completed`, `awaiting_agents` → `awaiting_agents`, `needs_clarification`/`conflict`/`blocked` → `blocked`, resto → `completed`. |
| Fases de refine | `phases_for_terminal` (run.rs L58–L82): `Preparación`, `Refinamiento Mayeuta`, `Validación DoR`, `Sellado Argos`; entradas `{phase_name, status, handler}` **sin** `runtime_response`. `needs_clarification` deja la fase DoR con `status: "needs_clarification"` (test run.rs L1238). |
| Peaje canónico | `sddia_aduana::engine::thermodynamic::run` (reexport en `execute-process/src/engine/thermodynamic.rs`) L258–L283: si `!is_exempt(process)` y hay `execution_id` → `build_peaje_execution_telemetry(…)` → `maybe_persist_execution_telemetry_ledger` (puerto → `telemetry_execution_ledger::persist_execution_telemetry`); error → `result["execution_telemetry_ledger_error"]`, **no** altera `success`/`exit_code`. Además emite `Raw_Execution_Finished`, PEC `Process_Execution_Completed`, fricción en fallo y `llm_process_peaje`. |
| Llamadores del peaje | `executor.rs` L1719–L1730 y L57–L68, `delivery_close.rs` L1384–L1393: `data["thermodynamic_toll"] = thermodynamic::run(...)`; `duration_ms` desde `Instant` (`toll_start`). |
| Constructor | `sddia_aduana::engine::execution_telemetry_peaje::build_peaje_execution_telemetry(repo, event_id, process_name, state, inputs, exit_code, duration_ms, finished_at_utc) -> Option<ProcessExecutionTelemetryDto>` (pub). Requiere `state.execution_id`; `phase_reports` de `state`; `llm_usage` desde `phase_reports[].runtime_response.data.usage` (AUT-346: sin evidencia → sin `model`/`provider`). |
| `tracker_ref` | Puerto `resolve_tracker_ref_peaje` → `llm_interaction_audit::resolve_tracker_ref(inputs)`: claves `tracker_ref`, `item_ref`, `pbi_ref`, `issue_ref` en ese orden. `refine-item` siempre trae `item_ref` → `tracker_ref` resuelto. |
| `status` del DTO | `sddia-io/src/execution_telemetry_build.rs` `derive_process_execution_status` L160–L193: primera fase `failed` → `failed`; `blocked` → `blocked`; `awaiting_agents`/`simulated` → `awaiting_agents`; resto `completed`. |
| Ledger | `execute-process/src/engine/telemetry_execution_ledger.rs`: `persist_execution_telemetry(repo, eid, dto) -> Option<String>`; raíz desde `SddIA/core/cumulo.paths.json` `paths.telemetryRoot` (**sin** ese fichero → `None` y no escribe); día = `finished_at_utc[..10]`; colisión de `execution_id` con otro `process_name` → sufijo `-{process}`; escritura atómica; errores con `dir.display()` (ruta absoluta). |
| Lector QA | `sddia-qa/src/telemetry_execution.rs`: escanea `executions/<día>/` por `execution_id`; sin match → `NOT_FOUND`. |
| Ausencia en ledger | `clarify.md` D1: `ceaaf32d…` ausente en `.SddIA/telemetry/executions/2026-12-31`; semilla: `529c8ea7…` → `NOT_FOUND`. |
| `execution-status` | `sddia-qa/src/execution_status.rs`: `SCHEMA_ID = sddia.qa.execution-status.output/1.0.0`; `project_execution_diagnostics` (L216–L250) solo si `status ∈ {blocked, failed}`; `load_review_verdict` exige `schema == sddia.agent.review-verdict`; `success_payload` (L308–L345) emite `verdict`/`blocked_phase`/`blocking_findings`/`death_reason`; guarda `json_has_absolute_host_paths`. |
| Workspace refine | `.SddIA/workspaces/refine-item/ceaaf32d…/verdict.json` = `{"verdict":"refined","open_questions":[]}` (sin `schema`); `brief.json` = `{item_ref:"AUT-366", item_type:"kaizen", labels:[…], tracker_ref:"AUT-366", updated_at:…}`. |
| Precedente schema | AUT-336 `spec.md` **D-SCHEMA**: cambio aditivo mantuvo `1.0.0`; `aut290_manifest_io_contract_id` sigue verde. |
| Ancla Git | `git_status` (git-manager vía MCP, Diseño): `?? docs/audits/AUT-366.md`, `?? docs/features/aut-366/`. Rama `feat/aut-366` desde `main` (workspace-init). |

Carga Dedalo: `clarify.md` D6 (entradas) leído; restricciones no relajables asumidas. Requisitos mecanizables: no escala a Mayeuta.

## 1. Problema

`refine-item` es el único proceso de backlog con handler dedicado que cierra sin peaje: su ejecución no deja registro en `.SddIA/telemetry/executions/<día>/`, de modo que `sddia-qa telemetry-execution` devuelve `NOT_FOUND`. Y `execution-status` sobre un refine `completed` emite `verdict: null` (L-WHEN de AUT-336 + filtro `schema` de ReviewVerdictDto) y no expone `open_questions` ni el `brief`: el operador abre el workspace a mano.

## 2. Decisiones Dedalo

### 2.1 Lado `execute-process` (cierran L-PEAJE / L-CLOSED / L-PARITY)

| ID | Decisión |
|----|----------|
| **D-HOOK** | Enganche **dentro** de `handlers/refine_item/run.rs::run`, tras el `flush_refine_index` final y antes de `Ok(envelope)`. **No** en `engine/mod.rs` L293–L295. Razón: `run` es la única puerta de `refine-item` (también la usan reentradas/hijos detach) y es el único sitio con `refine_f1_status`, `ws` y `inputs_mut` (con `execution_id` inyectado). `engine/mod.rs` queda **sin diff**. |
| **D-LEG** | Se reutiliza el **tramo ledger** del peaje, el mismo par de llamadas que `thermodynamic::run` L261–L281: `execution_telemetry_peaje::build_peaje_execution_telemetry` + `telemetry_execution_ledger::persist_execution_telemetry` (equivalente al puerto `persist_execution_telemetry_ledger`). **No** se invoca `thermodynamic::run` completo: emitiría `Raw_Execution_Finished`, PEC `Process_Execution_Completed`, fricción y `llm_process_peaje` para `refine-item` — eventos con consumidores reactivos (humanizador Kalma2, rollups) que hoy no los reciben; eso es comportamiento nuevo no pedido por **L-MISSION** (solo ledger). Sin handler ni proceso nuevo (**L-PEAJE**). |
| **D-SEAM** | Nueva fn privada testeable en `run.rs`: `fn emit_refine_ledger(repo: &Path, inputs: &Value, execution_id: &str, ws: &Path, envelope: &OrchestratorEnvelope, final_status: &str, duration_ms: i64) -> RefineLedgerOutcome` con `enum RefineLedgerOutcome { Skipped, Written, Error(String) }`. `run` solo la llama y proyecta el resultado (D-ERR). |
| **D-WHEN-LEDGER** | Emitir solo si `final_status ∈ {completed, blocked, failed}` (**L-CLOSED**). `awaiting_agents` → `Skipped` (no es cierre; la reentrada que cierre emitirá). Solo ejecuciones que llegaron a `flush_refine_index(…, "running")` (workspace creado e indexado): los retornos tempranos de `run` por `item_ref` ausente, `project_slug` ausente/erróneo o fallo de `create_dir_all` **no** emiten — no son ejecuciones del índice y AC-1 se mide contra ejecuciones indexadas. |
| **D-STATE** | `state` pasado al constructor: `{"execution_id": execution_id, "workspace_path": refine_ws_rel(repo, ws, execution_id), "phase_reports": envelope.execution_report.phases (o [])}`. `inputs` = `inputs_mut` (contiene `item_ref` → `tracker_ref`; `correlation_id` si vino). `exit_code` = `envelope.exit_code`. `event_id` = `Uuid::new_v4()`. `finished_at_utc` = `Utc::now().format("%Y-%m-%dT%H:%M:%SZ")`. `process_name` = `PROCESS` (`"refine-item"`). |
| **D-DURATION** | `let started = std::time::Instant::now();` como primera sentencia de `run`; `duration_ms = started.elapsed().as_millis() as i64`. Mide la invocación (en reentrada, solo el tramo de reentrada) — igual que `toll_start` en `executor.rs`. |
| **D-LEDGER-STATUS** | `status` del registro = el que deriva `sddia-io` de las fases (paridad pura, **L-PARITY**). Consecuencia conocida y aceptada: `needs_clarification`/`conflict` (fase DoR con ese literal) se registran `completed` en el ledger aunque el índice diga `blocked`; `blocked` por erosión de evidencia (fase DoR `blocked`) → `blocked`; `failed` (Mayeuta `failed`) → `failed`. No se reescriben fases ni se inyecta `argos_verdict` (sería política nueva). La verdad de lifecycle de refine sigue siendo el índice + `execution-status` (§2.2). |
| **D-LLM** | `llm_usage` sale tal cual del constructor. Hoy las fases de refine no llevan `runtime_response` → `llm_usage` sin tokens ni `model`/`provider` (AUT-346: sin evidencia → omitir). No se cablea el `runtime_response` de Mayeuta a las fases (fuera de alcance; ver §8). |
| **D-ERR** (**L-PARITY**) | Fail-soft idéntico al peaje: `Error(e)` **no** cambia `success`, `status_code`, `exit_code`, `error` ni el estado F1 del índice. Se proyecta `data.execution_telemetry_ledger_error` (misma clave que `thermodynamic_toll.execution_telemetry_ledger_error`) con el texto relativizado: eliminar el prefijo `"{repo}/"` (DA-2; `persist_execution_telemetry` incluye `dir.display()`). `Written`/`Skipped` → envelope **idéntico** al actual (0 claves nuevas). `build_peaje_execution_telemetry` → `None` ⇒ `Skipped`. |
| **D-ORDER** | El ledger se escribe **después** de `persist_refine_reports` y del flush final: el índice y `execution_report.json` no dependen del ledger. Sin reintentos. |

### 2.2 Lado `sddia-qa execution-status` (cierran L-WHEN-RI / L-SOURCE-RI / L-OQ / L-BRIEF / L-SCHEMA)

| ID | Decisión |
|----|----------|
| **D-SCHEMA** | `$id` y `schema_version` permanecen `sddia.qa.execution-status.output/1.0.0` / `1.0.0`. Cambio **aditivo** (precedente AUT-336 D-SCHEMA). `capabilities_manifest.rs` / `io_contracts` **sin diff**; `aut290_manifest_io_contract_id` sigue verde. |
| **D-KEYS** | El JSON de **éxito** incluye siempre `open_questions` y `brief` (además de `verdict`, `blocked_phase`, `blocking_findings`, `death_reason`). Orden de inserción: tras `blocking_findings`. El JSON de error (`emit_error`) conserva su forma (sin estas claves). |
| **D-DETECT** | `is_refine_item(entry)` ⇔ `entry.process_name == "refine-item"` (string exacto del índice). Sin inspección de forma de `verdict.json` (**L-SOURCE-RI**). `refine-pbi`/`refine-hu` no cuentan. |
| **D-WHEN-RI** | Para refine-item la proyección RI se calcula en **cualquier** `entry.status` (incl. `running`, `awaiting_agents`) si el workspace resuelve con `resolve_workspace_dir` (D-WS de AUT-336, reutilizado). Para el resto de procesos: L-WHEN de AUT-336 intacto. |
| **D-FILES-RI** | Lectura RO adicional, solo para refine-item: `{ws}/verdict.json` y `{ws}/brief.json`. Nada más (`item.md`, `item.refined.md`, `transcript.md`, `agent_stream.ndjson`, `refine_output.json`, `refine_input.json` fuera — **L-MIN**). |
| **D-RV** | `load_refine_verdict(ws) -> Option<RefineVerdictView{verdict: String, open_questions: Vec<String>}>`: válido ⇔ JSON objeto **con** `verdict` string con `trim()` no vacío **y** `open_questions` array. Elementos no-string del array se omiten. Cualquier otra forma, I/O o JSON inválido ⇒ `None`. `load_review_verdict` y `REVIEW_VERDICT_SCHEMA` **sin diff**. |
| **D-VERDICT-RI** | refine-item: `verdict` = `sanitize(view.verdict)` si `D-RV` válido; si no, `null` — **en cualquier estado**, sobrescribiendo el `verdict` que devuelva `project_execution_diagnostics` (para refine nunca hay DTO válido; la sobrescritura hace la regla determinista). |
| **D-OQ** | refine-item con `D-RV` válido: `open_questions` = `sanitize_str_list(view.open_questions)` (puede ser `[]`). En cualquier otro caso (otro proceso, sin workspace, `D-RV` inválido): `null`. |
| **D-BRIEF** | refine-item con `D-RV` válido: leer `brief.json`; si es objeto, construir `{item_ref?, item_type?, tracker_ref?}` con solo esas claves cuando son string `trim()` no vacío, cada valor sanitizado. Si `brief.json` falta/es inválido/no es objeto, o no aporta ninguna de las tres claves ⇒ `null`. `labels`, `updated_at` y cualquier otra clave fuera. **Gate:** si `D-RV` es inválido ⇒ `brief: null` aunque `brief.json` sea válido (AC-3). |
| **D-FINDINGS-RI** | `blocked_phase` / `blocking_findings` para refine-item = resultado sin cambios de `project_execution_diagnostics` (AUT-336): `blocked`/`failed` → derivados de fases; resto → `null` / `[]`. |
| **D-DA2** | `verdict`, cada `open_questions[i]` y cada valor de `brief` pasan por `sanitize_owned`/`sanitize_value`; la guarda final `json_has_absolute_host_paths` sobre el body completo se mantiene (violación → `Da2Violation` fail-closed vigente). |
| **D-RO** | 0 escrituras. Fallos de lectura ⇒ centinelas; la consulta indexada sigue `success: true`. |
| **D-TEST** | Reutilizar `collect_execution_status` / helpers de test existentes (`seed_indexed`, `collect_ok`). Prefijo de vacunas `aut366_`. |

## 3. Contratos

### 3.1 Envelope `refine-item` (sin cambios salvo D-ERR)

Camino normal (`Written`/`Skipped`): envelope byte-idéntico al vigente. Fallo de ledger:

```json
{
  "success": true,
  "data": {
    "status": "refined",
    "execution_id": "<ID>",
    "workspace_path": ".SddIA/workspaces/refine-item/<ID>",
    "execution_telemetry_ledger_error": "ledger mkdir .SddIA/telemetry/executions/2026-12-31"
  }
}
```

### 3.2 Registro de ledger (forma del DTO vigente, sin cambios en `sddia-io`)

`.SddIA/telemetry/executions/<YYYY-MM-DD>/<execution_id>.json` (o `<execution_id>-refine-item.json` si colisiona con otro `process_name`) con, al menos, `execution_id`, `process_name: "refine-item"`, `tracker_ref` (desde `item_ref`), `status`, `duration_ms`, `exit_code`, `started_at_utc`, `finished_at_utc`, `phases`, `llm_usage`.

### 3.3 `execution-status` — refine-item `completed` con workspace (AC-2)

```json
{
  "schema_version": "1.0.0",
  "success": true,
  "execution_id": "<ID>",
  "entry": { "process_name": "refine-item", "status": "completed", "workspace_path": ".SddIA/workspaces/refine-item/<ID>" },
  "lifecycle": { "process_alive": false, "is_terminal": true, "resumable": false, "cancellable": false },
  "verdict": "refined",
  "blocked_phase": null,
  "blocking_findings": [],
  "open_questions": [],
  "brief": { "item_ref": "AUT-366", "item_type": "kaizen", "tracker_ref": "AUT-366" },
  "death_reason": null,
  "output_schema": { "$id": "sddia.qa.execution-status.output/1.0.0" }
}
```

### 3.4 Centinelas

| Caso | `verdict` | `open_questions` | `brief` | `blocked_phase` / `blocking_findings` |
|------|-----------|------------------|---------|---------------------------------------|
| refine-item sin workspace resoluble / sin `verdict.json` / `verdict.json` inválido (AC-3) | `null` | `null` | `null` | regla AUT-336 |
| refine-item, `verdict.json` válido, `brief.json` ausente/ inválido | string | array | `null` | regla AUT-336 |
| Proceso ≠ refine-item (AC-4) | regla AUT-336 | `null` | `null` | regla AUT-336 |

### 3.5 Error fail-closed

Forma vigente (`schema_version`, `success: false`, `execution_id`, `error_code`, `message`, `output_schema`). Sin claves de diagnóstico.

## 4. Algoritmos (pseudocódigo locked)

### 4.1 `refine_item::run`

```text
started ← Instant::now()
… (validaciones tempranas: return sin ledger)
flush_refine_index(…, "running")
envelope ← run_refine_body(…) | refine_error_envelope(…)
persist_refine_reports(ws, envelope)
final_status ← refine_f1_status(envelope)
flush_refine_index(…, final_status)
match emit_refine_ledger(repo, inputs_mut, eid, ws, envelope, final_status, started.elapsed_ms):
    Error(e) → envelope.data.execution_telemetry_ledger_error ← strip_repo_prefix(repo, e)
    Written | Skipped → (sin cambios)
return Ok(envelope)

emit_refine_ledger:
    if final_status ∉ {completed, blocked, failed} → Skipped
    state ← {execution_id, workspace_path: refine_ws_rel, phase_reports: envelope.execution_report.phases ?? []}
    dto ← build_peaje_execution_telemetry(repo, uuid4, "refine-item", state, inputs, envelope.exit_code, duration_ms, now_utc) ?? → Skipped
    persist_execution_telemetry(repo, eid, dto) → Some(e) ⇒ Error(e) | None ⇒ Written
```

### 4.2 `execution_status::success_payload`

```text
(verdict, blocked_phase, findings) ← project_execution_diagnostics(repo, entry, status)   # AUT-336 intacto
open_questions ← null; brief ← null
if entry.process_name == "refine-item":
    rv ← resolve_workspace_dir(repo, entry).and_then(load_refine_verdict)
    if rv:
        verdict ← sanitize(rv.verdict)
        open_questions ← sanitize_list(rv.open_questions)
        brief ← load_refine_brief(repo, ws)          # whitelist; null si vacío/ inválido
    else:
        verdict ← null
body ← {…, verdict, blocked_phase, blocking_findings: findings, open_questions, brief, death_reason, output_schema}
DA-2 guard sobre body
```

## 5. Touchpoints (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/handlers/refine_item/run.rs` | `Instant` en `run`; `RefineLedgerOutcome` + `emit_refine_ledger` (D-SEAM…D-ORDER); proyección D-ERR; vacunas `aut366_` en módulo `#[cfg(test)]` nuevo (`mod aut366_refine_ledger`). |
| `SddIA/tools/sddia-qa/src/execution_status.rs` | `RefineVerdictView`, `load_refine_verdict`, `load_refine_brief`, `is_refine_item`; integración en `success_payload` (D-DETECT…D-DA2); vacunas `aut366_`. |
| `docs/features/aut-366/` | `oracle-red.log` (Ola 0); `implementation.md` / `execution.md` en fases posteriores. |

**Sin diff (conservar):** `engine/mod.rs`; `thermodynamic.rs` (ambos crates); `execution_telemetry_peaje.rs`; `telemetry_execution_ledger.rs`; `sddia-io` (DTO, `derive_process_execution_status`); `phases_for_terminal` y literales de fase; `refine_f1_status`; `renamed.rs` (`refine-pbi`/`refine-hu`); `load_review_verdict`, `REVIEW_VERDICT_SCHEMA`, `project_execution_diagnostics`, `lifecycle_flags`, `project_death_reason`, `SCHEMA_ID`; `capabilities_manifest.rs`; `telemetry_execution.rs`; `runtime_proofs_status.rs`. 0 dependencias nuevas en `Cargo.toml` (`uuid`, `chrono`, `tempfile` ya presentes en `execute-process`).

## 6. Criterios de aceptación ↔ oráculos mecánicos (KZ-PRM-01)

| AC | Oráculo mecánico | Expectativa verde |
|----|------------------|-------------------|
| **AC-1** | Vacunas `aut366_refine_ledger_*` (§6.1). Humo post-despliegue: ejecutar un `refine-item` real y `sddia-qa telemetry-execution --execution-id <ID> --json`. | Registro presente con `execution_id`, `tracker_ref`, `status`, `duration_ms`; `success: true`. Si no hay refine real autorizado tras el rebuild, las vacunas TempDir cierran AC-1; **no** inventar humo CLI. |
| **AC-2** | `aut366_refine_completed_projects_verdict_oq_brief`; humo CLI `sddia-qa execution-status --json --execution-id ceaaf32d-88a0-432c-be00-99c3dc1e63c5` (indexado `completed`, workspace vivo). | `verdict: "refined"`, `open_questions: []`, `brief` = whitelist AUT-366. |
| **AC-3** | `aut366_refine_missing_ws_sentinels`, `aut366_refine_invalid_verdict_sentinels`. | Tres `null`. |
| **AC-4** | `aut366_non_refine_unchanged` + regresión `aut290_`, `aut330_`, `aut336_`, `aut345_`. | Verde; otros procesos con `open_questions: null`, `brief: null`. |
| **AC-5** | `aut366_refine_da2_sanitizes_projection`, `aut366_refine_ledger_error_fail_soft` + guarda en stdout. | 0 rutas absolutas de host. |
| **AC-6** | `RUSTFLAGS="-Dwarnings"` `--lib` en `execute-process` y `sddia-qa` (runner `sddia-qa run-cargo-test`). | Verde. |
| **AC-7** | `sddia-qa verify-compiled-capsules --json` post-seal; Barrera P7. | `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` (sin número mágico). |

### 6.1 Vacunas `--lib` (TempDir; nombres de fichero ≤ 128 B)

**`execute-process`** (`handlers/refine_item/run.rs`, `mod aut366_refine_ledger`; sembrar `SddIA/core/cumulo.paths.json` con `{"paths":{"telemetryRoot":".SddIA/telemetry/"}}` — sin él el ledger no escribe; localizar el registro escaneando `.SddIA/telemetry/executions/*/<eid>.json`, sin fijar fecha):

| Vacuna | Oráculo |
|--------|---------|
| `aut366_refine_ledger_completed_seam` | `emit_refine_ledger` con envelope de `envelope_status(…, "refined", …, phases_for_terminal("refined", WithStatus("executed"), Some("executed"), true), …)`, `final_status="completed"`, inputs `{item_ref: "AUT-366", execution_id}` → `Written`; registro con `process_name: refine-item`, `tracker_ref: AUT-366`, `status: completed`, `duration_ms ≥ 0`. |
| `aut366_refine_ledger_failed_via_run` | Arnés `aut351` (`seed_core_file_tracker` + `seed_mayeuta_agent` + `seed_reentry`) + cumulo → `run(...)` falla (Mayeuta sin runtime) → índice `failed` **y** registro con `status: failed`, `exit_code: 1`; envelope sin `execution_telemetry_ledger_error`. |
| `aut366_refine_ledger_skips_awaiting` | `final_status="awaiting_agents"` → `Skipped`; 0 ficheros bajo `executions/`. |
| `aut366_refine_ledger_error_fail_soft` | `telemetryRoot` apuntando a un **fichero** existente (mkdir falla) vía `run` del arnés `failed` → `success`/`exit_code` del envelope iguales al caso sin error; `data.execution_telemetry_ledger_error` presente y sin prefijo absoluto del TempDir. |

Si `build_peaje_execution_telemetry` exige puertos arrancados en test, invocar `ports_orchestrator::boot_aduana_ports()` al inicio de la vacuna (mismo arranque que `run_process`).

**`sddia-qa`** (`execution_status.rs`, módulo `tests` existente; `seed_indexed` + workspace relativo):

| Vacuna | Oráculo |
|--------|---------|
| `aut366_refine_completed_projects_verdict_oq_brief` | refine-item `completed`; `verdict.json` `{"verdict":"refined","open_questions":[]}`; `brief.json` con `labels`/`updated_at` → `verdict: "refined"`, `open_questions: []`, `brief` con exactamente las 3 claves; sin `labels`/`updated_at` en stdout. |
| `aut366_refine_running_projects_open_questions` | refine-item `running`; `verdict.json` `needs_clarification` + `["q1"]` → proyectado (D-WHEN-RI); `blocked_phase: null`, `blocking_findings: []`. |
| `aut366_refine_blocked_keeps_aut336_findings` | refine-item `blocked` + `execution_report.json` con fase `Validación DoR` `blocked` + `verdict.json` → `verdict` del refine, `blocked_phase: "Validación DoR"`. |
| `aut366_refine_missing_ws_sentinels` | `workspace_path` a dir inexistente → `verdict`/`open_questions`/`brief` = `null`. |
| `aut366_refine_invalid_verdict_sentinels` | `verdict.json` `{"verdict":""}` (y variante JSON roto) con `brief.json` válido → tres `null`. |
| `aut366_non_refine_unchanged` | `feature` `completed` con `verdict.json` refine-like → `verdict: null`, `open_questions: null`, `brief: null`; resto de claves AUT-336 iguales. |
| `aut366_refine_da2_sanitizes_projection` | `open_questions` y `brief.item_ref` con ruta absoluta bajo TempDir → body sin abs host (`json_has_absolute_host_paths == false`). |

## 7. Secuencia de compilación y sellado (Tekton, host autorizado)

1. `RUSTFLAGS="-Dwarnings"` + `cargo clippy --manifest-path SddIA/Cargo.toml -p execute-process -p sddia-qa --all-targets -- -D warnings`.
2. `CARGO_TARGET_DIR=$PWD/SddIA/target cargo build --manifest-path SddIA/Cargo.toml -p execute-process -p sddia-qa` y lo mismo con `--release`. **Prohibido** `--workspace` como cierre por defecto.
3. Seal JSON inline: `execute-process --seal-capsules --inputs '{"names":["execute-process","sddia-qa"],"write_genome":false,"write_witness":true}'`.
4. `sddia-qa verify-compiled-capsules --json`. Si `stale_count > 0` por crates que enlazan `execute-process`, rebuild debug+release y reseal **exactamente** los listados en la salida (sin número fijado de antemano), documentando la lista en `execution.md`; repetir hasta `stale_count: 0`, `missing_count: 0`, `binary_count == crate_count`.
5. `sddia-qa run-cargo-test --json -- -p execute-process --lib aut366_` y `-p sddia-qa --lib aut366_`.
6. Regresión `-p sddia-qa --lib` con filtros `aut290_`, `aut330_`, `aut336_`, `aut345_`; `-p execute-process --lib` con `aut351_` y `aut346_`.
7. `sddia-qa capabilities-manifest --json` → `io_contracts` `sddia.qa.execution-status.output/1.0.0`.
8. Humo CLI AC-2 sobre `ceaaf32d…` si sigue indexado; si no, vacunas cierran. Barrera P7.

## 8. Fuera de alcance (L-SCOPE)

- Backfill histórico del ledger (21 refine-item previos, incl. `529c8ea7…`, `ceaaf32d…`).
- `refine-pbi` / `refine-hu`.
- Cambios a ReviewVerdictDto / `load_review_verdict`; relajar L-WHEN de AUT-336 para otros procesos.
- Emitir PEC / `Raw_Execution_Finished` / fricción / `llm_process_peaje` para refine-item (D-LEG).
- Cablear `runtime_response` de Mayeuta a las fases de refine para poblar `llm_usage` (D-LLM).
- Alinear `status` del ledger para `needs_clarification`/`conflict` (D-LEDGER-STATUS).
- `runtime-proofs-status`; mutar índice o workspaces desde `execution-status`; semillas en `docs/todos/`; reescribir `{persist}/_agent_handoff.md`.

Los dos puntos D-LLM y D-LEDGER-STATUS son candidatos Kaizen; su materialización corresponde solo a `agent:cumulo` (Cosecha Kaizen) o al evento `Kaizen_Alert_Required`. Dedalo no escribe en `docs/todos/`.

## 9. Riesgos

| Riesgo | Mitigación |
|--------|------------|
| Eventos reactivos inesperados por usar el peaje completo | D-LEG: solo tramo ledger |
| Fallo de ledger convierte refine en fallido | D-ERR fail-soft; vacuna `aut366_refine_ledger_error_fail_soft` |
| Ruta absoluta en `execution_telemetry_ledger_error` | Relativización D-ERR + vacuna |
| Ledger dice `completed` para `needs_clarification` | Documentado (D-LEDGER-STATUS); `execution-status` expone `verdict` real |
| Romper AUT-336 | D-FINDINGS-RI reutiliza `project_execution_diagnostics` sin diff; regresión `aut336_` |
| Volcado de `brief.json` completo | D-BRIEF whitelist + vacuna |
| Cápsulas stale por dependientes de `execute-process` | §7 paso 4 guiado por la salida de `verify-compiled-capsules` |
| Test de ledger sin `cumulo.paths.json` pasa en vacío | Sembrado obligatorio + aserción de fichero presente |

## 10. Remisiones

| Ítem | Destino |
|------|---------|
| Clarificaciones / objetivos | `clarify.md`, `objectives.md` |
| Semilla | `.SddIA/workspaces/refine-item/ceaaf32d-88a0-432c-be00-99c3dc1e63c5/item.refined.md` |
| Tracker | **AUT-366** → `.SddIA/state/tracker-outbound/AUT-366.jsonl` |
| Dependencia | `docs/features/execution-status-ppr-verdict-blocking-findings/` (**AUT-336**) |
| Peaje | `SddIA/engine/sddia-aduana/src/engine/thermodynamic.rs`, `…/execution_telemetry_peaje.rs` |
| DTO telemetría | `SddIA/sddia-io/src/execution_telemetry_build.rs` |
| Proceso | `SddIA/library/codexes/codex-software-engineering/process/feature.md` |

## 11. Ley de ejecución

- Git solo `skill:git-manager`.
- Persistencia del piloto solo MCP `sddia-workspace-server` / cápsulas autorizadas.
- KM / `docs/todos/`: solo `agent:cumulo` o `Kaizen_Alert_Required`.
- Oráculo primero (`KZ-PRM-01`); baseline hermético Ola 0 (`KZ-PRM-03`) en `execution.md` por Tekton.
- Verdad objetiva: sin corrida autorizada → no inventar APTO.

## Veredicto Dedalo

`dedalo_verdict: ok` — blueprint mecanizable (talla S, dos crates); handoff a Tekton vía `plan.md`.
