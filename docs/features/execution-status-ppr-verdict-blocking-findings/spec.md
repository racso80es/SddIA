---
feature_name: execution-status-ppr-verdict-blocking-findings
created: "2026-12-23"
updated: "2026-12-23"
process: feature
purpose: Especificación técnica — proyectar verdict, blocked_phase y blocking_findings en execution-status para PPR blocked/failed sin contrabando de sustrato (AUT-336)
base: main
scope: >-
  Proyección aditiva RO en sddia-qa execution-status --json --execution-id;
  fuente = execution_report.json / phase_reports.json ± verdict.json ReviewVerdictDto;
  centinelas null/[]; DA-2; vacunas --lib aut336_; schema 1.0.0 intacto
branch_name: feat/execution-status-ppr-verdict-blocking-findings
persist_ref: docs/features/execution-status-ppr-verdict-blocking-findings
pbi_ref: AUT-336
tracker_ref: AUT-336
document_id: PBI-CORE-QA-PPR-BLOCKING-FINDINGS
execution_id: "11980d40-d770-4e6f-9fe2-7b04f4035b53"
refinement_execution_id: "2c196db6-26f5-4753-8f16-a29b27108877"
norm_ref: features-documentation-pattern
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
mayeuta_verdict: ok
laudo: execution-status-ppr-verdict-blocking-findings-additive-da2
dedalo_verdict: ok
depends_on:
  - AUT-335
effort_est: S
value_class: CAPACIDAD
---

# Especificación técnica — execution-status-ppr-verdict-blocking-findings (`AUT-336`)

Entrada: `objectives.md` + `clarify.md` (laudos L-*) + semilla **PBI-CORE-QA-PPR-BLOCKING-FINDINGS** / canal **AUT-336** (refine `2c196db6-26f5-4753-8f16-a29b27108877`, verdict `refined`). Dependencia en árbol: **AUT-335** APTO (`docs/fixes/aut-335/validacion.md`). PersistKind::Feature → `docs/features/execution-status-ppr-verdict-blocking-findings`.

Esta spec fija superficie CLI, orden de lectura, mapeo de hallazgos, centinelas, DA-2, vacunas y límites. **No** reabre el laudo Mayeuta. Hay blueprint (`plan.md`) porque la forja tiene Ola 0, mutación de `execution_status.rs`, vacunas `--lib` y rebuild KA-TOR-01 de `sddia-qa`.

## 0. Inventario de evidencia (pre-blueprint, revalidado Dedalo)

| Hecho | Evidencia viva |
|-------|----------------|
| Payload actual | `SddIA/tools/sddia-qa/src/execution_status.rs` L105–L119 emite `schema_version`, `success`, `execution_id`, `entry` sanitizado, `lifecycle`, `output_schema.$id` = `sddia.qa.execution-status.output/1.0.0`. **Sin** `verdict` / `blocked_phase` / `blocking_findings`. |
| CLI rector | `SddIA/target/release/sddia-qa execution-status --json --execution-id 007d8393-a74b-43f0-85e0-ed771efcd3cd` (Diseño 2026-12-23) → `success: true`, `entry.process_name: pull-request-review`, `entry.status: blocked`, `workspace_path` relativo, `lifecycle.resumable: true`. 0 claves de diagnóstico. |
| Workspace PPR rector | `fs_list` `.SddIA/workspaces/pull-request-review/007d8393-a74b-43f0-85e0-ed771efcd3cd` → solo `execution_report.json`. **Sin** `verdict.json`. |
| Fase bloqueada | `execution_report.json`: `phase_name: Pre-check CI remoto`, `status: blocked`, `friction_id: remote_ci_checks_pending`; fases posteriores `skipped` con `reason: remote_ci_precheck_blocked`. |
| DTO post-F5 | `SddIA/contracts/sddia.agent.review-verdict.schema.json` (`$id: sddia.agent.review-verdict`); ejemplos `ffe0def6…/verdict.json`, `0071dfff…/verdict.json` con `verdict` + `blocking_findings[]`. Esos ids históricos pueden estar fuera del índice (`NOT_FOUND`); el oráculo de aceptación usa TempDir. |
| `phase_reports.json` | Array de objetos con `phase_name` / `phase_id` / `status` (feature `11980d40…`; `load_phase_reports` exige array). |
| DA-2 vigente | `sanitize_value` (`runtime_concurrency_status.rs`) sobre `entry` + guarda `json_has_absolute_host_paths` sobre el JSON emitido. |
| Lookup | `lookup_active_execution` lee `.SddIA/state/active-executions.json`; miss → `NOT_FOUND`. |
| Contraste | `runtime-proofs-status` proyecta `verdict` solo desde `qa-attestation/1.0`. |
| Lifecycle AUT-330 | `blocked`: `resumable: true`, `is_terminal: false`, `cancellable: false`. Intactos. |
| Ancla | HEAD rama / `main` `f43028b047c1b5abcadaba25088c9cd3125da416` (clarify); porcelain Diseño: `?? docs/audits/AUT-336.md`, `?? docs/features/execution-status-ppr-verdict-blocking-findings/`. |
| Talla | Semilla **S**; crate único `sddia-qa`. |

Carga Dedalo: `SddIA/core/cumulo.paths.json` leído (SSOT topológico); `features-documentation-pattern` v1.3.0 + proceso `feature` como pack activo; RBAC Tekton (`ecosystem-evolution`, `filesystem-ops`, `source-control`, `system-operations`) cubre `skill:filesystem-manager`, `skill:git-manager` y `skill:shell-executor`. Requisitos mecanizables: no escala a Mayeuta.

## 1. Problema

Tras AUT-335 el PPR `cli-detach` queda indexado con `workspace_path` y estado `blocked`/`failed`. `execution-status` diagnostica identidad y lifecycle, pero el operador que necesita la causa del bloqueo abre a mano `.SddIA/workspaces/…` o `detached.log` (`CONTRABANDO_SUSTRATO`). `runtime-proofs-status` no cubre el hueco: attestation es post-aprobación.

Caso rector: PPR `007d8393…` `blocked` en `Pre-check CI remoto` **sin** DTO. El diagnóstico debe salir del reporte estructurado de fases.

## 2. Decisiones Dedalo (cierran L-SOURCE / L-PHASE / L-VERDICT / L-FINDINGS / L-SCHEMA)

| ID | Decisión |
|----|----------|
| **D-SCHEMA** | `$id` y `schema_version` permanecen `sddia.qa.execution-status.output/1.0.0` / `1.0.0`. Cambio **aditivo**. `qa_io_contracts_ssot("execution-status")` y el `$id` emitido siguen coincidiendo. Cero bump de manifiesto. |
| **D-KEYS** | El JSON de **éxito** incluye siempre las claves `verdict`, `blocked_phase` y `blocking_findings`. El JSON de error (`INVALID_INPUT` / `NOT_FOUND` / `STORE_ERROR` / `DA2_HOST_PATH_VIOLATION`) conserva la forma vigente, sin esas tres claves. |
| **D-WHEN** | Diagnóstico se calcula solo si `entry.status` ∈ {`blocked`,`failed`}. En cualquier otro estado: centinelas (`null` / `null` / `[]`). |
| **D-WS** | Resolver el directorio de lectura desde `entry.workspace_path` del **lookup** (antes de emitir): si es relativo, `repo.join`; si es absoluto y `strip_prefix(repo)` tiene éxito, usar esa ruta. Rechazar `..`, path vacío o escape del repo → centinelas (la consulta sigue `success: true`). El `entry` emitido sigue pasando por `sanitize_value`. |
| **D-FILES** | Solo lectura de `{ws}/execution_report.json`, `{ws}/phase_reports.json` y `{ws}/verdict.json`. Allowlist cerrada. `detached.log` queda fuera de la allowlist. |
| **D-REPORT** | Orden de reporte de fases: (1) `execution_report.json` si es objeto con `phases` array; (2) si no, `phase_reports.json` si es array (shape `load_phase_reports`). JSON inválido o shape distinto = fuente ausente. |
| **D-DTO** | `verdict.json` es ReviewVerdictDto válido si es objeto con `schema == "sddia.agent.review-verdict"`, `verdict` string no vacío y `blocking_findings` array. DTO inválido se trata como ausente. |
| **D-GATE** | Hay fuente estructurada si hay reporte de fases (D-REPORT) **o** DTO válido (D-DTO). Sin ninguna de las dos: centinelas. |
| **D-PHASE** | `blocked_phase` = de la fase elegida: `phase_name` string no vacío; si falta, `phase_id` string no vacío; si no hay fase elegible, `null`. Elegir la **primera** fase (orden del array) cuyo `status` coincide con `entry.status` (`blocked` o `failed`). Si ninguna coincide, la primera con `status` ∈ {`blocked`,`failed`}. Fases `skipped` no cuentan. |
| **D-VERDICT** | Si DTO válido: `verdict` = string del DTO. Si no: `null`. El reporte de fases no inventa un veredicto. |
| **D-FINDINGS** | Si DTO válido: `blocking_findings` = strings del array del DTO, en el mismo orden, omitiendo no-strings. Si no hay DTO y hay fase elegida: proyectar, en este orden y solo si el valor es string no vacío ya persistido: `friction_id:{valor}`, `reason:{valor}`, `message:{valor}`. Si no hay hallazgo aplicable: `[]`. Las fases `skipped` no aportan `reason`. Listas `remote_ci_checks`, `body_markdown` y el reporte completo quedan fuera del JSON. |
| **D-DA2** | Pasar `verdict`, `blocked_phase` y cada elemento de `blocking_findings` por `sanitize_value(repo, …)` y revalidar `json_has_absolute_host_paths` sobre el JSON emitido. Violación → error fail-closed vigente `DA2_HOST_PATH_VIOLATION`. |
| **D-RO** | 0 escrituras de índice, workspace, Git o `.SddIA/`. I/O o JSON ilegible → centinelas / fuente ausente; la consulta indexada sigue `success: true`. |
| **D-TEST** | Extraer `collect_execution_status(repo, eid) -> Result<Value, …>` (o helper equivalente testeable) para que `--lib` afirme el payload **sin** `process::exit`. Prefijo de vacunas `aut336_`. Conservar `aut290_*` / `aut330_*`. |
| **D-LIFE** | `lifecycle_flags` y flags AUT-330 intactos. |

Mapa locked del caso rector `007d8393…` (post-forja, oráculo CLI o fixture equivalente):

```json
{
  "verdict": null,
  "blocked_phase": "Pre-check CI remoto",
  "blocking_findings": ["friction_id:remote_ci_checks_pending"]
}
```

## 3. Superficie y contrato JSON

Invocación canónica inalterada: `sddia-qa execution-status --json --execution-id <ID>`.

### 3.1 Éxito (`exitCode: 0`) — PPR blocked pre-F5 (caso rector)

```json
{
  "schema_version": "1.0.0",
  "success": true,
  "execution_id": "<ID>",
  "entry": { "process_name": "pull-request-review", "status": "blocked", "workspace_path": ".SddIA/workspaces/pull-request-review/<ID>" },
  "lifecycle": { "process_alive": false, "is_terminal": false, "resumable": true, "cancellable": false },
  "verdict": null,
  "blocked_phase": "Pre-check CI remoto",
  "blocking_findings": ["friction_id:remote_ci_checks_pending"],
  "output_schema": { "$id": "sddia.qa.execution-status.output/1.0.0" }
}
```

`entry` y `lifecycle` conservan el resto de campos vigentes (`persist_ref`, `stop_after`, `updated_at`, `pid`/`pgid` si existen).

### 3.2 Éxito — blocked/failed con DTO

`verdict` y `blocking_findings` salen del DTO. `blocked_phase` sale del reporte de fases si existe. Ejemplo de DTO `requiere_cambios`: `blocking_findings` copia las strings del DTO ya sanitizadas.

### 3.3 Centinelas (AC-2)

Cualquiera de: status fuera de {`blocked`,`failed`}; workspace irresoluble; sin reporte de fases y sin DTO válido; campo no aplicable.

```json
{
  "verdict": null,
  "blocked_phase": null,
  "blocking_findings": []
}
```

Si hay reporte con fase blocked/failed y **sin** DTO, `verdict` permanece `null` y `blocking_findings` puede ser no vacío (D-FINDINGS). Eso cierra L-FINDINGS frente a emitir `[]` cuando el reporte trae `friction_id`.

### 3.4 Error fail-closed (forma vigente)

`schema_version`, `success: false`, `execution_id`, `error_code`, `message`, `output_schema`. Sin las tres claves de diagnóstico.

## 4. Algoritmo (pseudocódigo locked)

```text
entry ← lookup_active_execution(repo, eid)           # miss → NOT_FOUND
status ← entry.status
sanitized_entry ← sanitize_value(repo, entry)
lifecycle ← lifecycle_flags(...)                    # AUT-330 intacto

verdict ← null; blocked_phase ← null; findings ← []
if status ∈ {blocked, failed}:
    ws ← resolve_ws(repo, entry.workspace_path)      # D-WS; fallo → centinelas
    phases ← load_execution_report_phases(ws) or load_phase_reports_array(ws)
    dto ← load_review_verdict(ws)                    # D-DTO
    if phases or dto:                                # D-GATE
        phase ← select_phase(phases, status)         # D-PHASE
        blocked_phase ← phase.phase_name or phase.phase_id or null
        if dto:
            verdict ← dto.verdict
            findings ← strings(dto.blocking_findings)
        else if phase:
            findings ← keyed(friction_id, reason, message)  # D-FINDINGS
    sanitize_value sobre verdict / blocked_phase / findings
emit success payload + DA-2 guard
```

Lecturas: solo los tres ficheros de D-FILES bajo `ws`. 0 `detached.log`.

## 5. Touchpoints (Tekton)

Frontera: crate `sddia-qa`. `execute-process` se consume (lookup); 0 cambios de índice/escritores. `sddia-io` intacto. 0 dependencias nuevas en `Cargo.toml`.

| Archivo | Cambio |
|---------|--------|
| `SddIA/tools/sddia-qa/src/execution_status.rs` | D-WHEN…D-TEST: resolución de workspace, carga allowlist, proyección, payload aditivo, helper testeable, vacunas `aut336_` |
| `docs/features/execution-status-ppr-verdict-blocking-findings/` | `oracle-red.log` en Ola 0; resto en fases posteriores |

**Conservar:** `lifecycle_flags`; `sanitize_value` / `json_has_absolute_host_paths`; `SCHEMA_ID`; `run` fail-closed (`--json`, `validate_execution_id`, `NOT_FOUND`); `main.rs` / `lib.rs` (slug ya registrado); `capabilities_manifest.rs` (`io_contracts` 1.0.0); `runtime_proofs_status.rs`; `runtime_concurrency_status.rs` (solo reuso de `sanitize_value`); índice AUT-335.

`usage()` no requiere flag nueva.

## 6. Criterios de aceptación ↔ oráculos mecánicos (KZ-PRM-01)

| AC | Criterio | Oráculo mecánico | Expectativa verde |
|----|----------|------------------|-------------------|
| **AC-1** | `execution-status --json --execution-id` sobre ejecución `blocked`/`failed` con reporte estructurado incluye `verdict`, `blocked_phase` y `blocking_findings` además de `entry` y `lifecycle`. | Vacunas `aut336_ppr_blocked_without_dto`, `aut336_ppr_blocked_with_dto`, `aut336_failed_projects_phase_findings`; CLI post-rebuild sobre fixture o PPR indexado. | Tres claves presentes; caso rector: `blocked_phase` + `friction_id:…`. |
| **AC-2** | Sin reporte estructurado o campo no aplicable → `verdict`/`blocked_phase` = `null` y `blocking_findings` = `[]`. | `aut336_missing_report_sentinels`, `aut336_running_status_sentinels`, `aut336_success_always_has_three_keys`. | Centinelas exactos. |
| **AC-3** | JSON de salida con 0 rutas absolutas de host. | `aut336_da2_sanitizes_projected_findings` + `json_has_absolute_host_paths` sobre stdout. | `false`. |
| **AC-4** | Diagnosticar PPR `blocked`/`failed` no exige lectura manual de `.SddIA/workspaces/` ni `detached.log`. | `aut336_detached_log_ignored` (workspace con `detached.log` trampa); CLI `execution-status` basta. | Payload de diagnóstico; stdout sin contenido del log trampa. |
| **AC-5** | Tests `--lib` cubren proyección con y sin `verdict.json` e invariante DA-2; regresión `aut290_*` / `aut330_*` intacta. | `sddia-qa run-cargo-test --json -- -p sddia-qa --lib aut336_`; mismos runner con `aut290_execution_status` y `aut330_`. | Verde. |
| **AC-6** | Cápsulas: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; sin conteo numérico mágico. | `sddia-qa verify-compiled-capsules --json` post-seal. | Igualdad + ceros + `success: true`. |

**Ola 0:** capturar `oracle-red.log` bajo `persist_ref` **antes** de mutar `execution_status.rs`: `fs_read` del payload L105–L119 sin las tres claves; stdout CLI vivo de `007d8393…` (Diseño: `status: blocked` sin diagnóstico); workspace rector con solo `execution_report.json`.

### 6.1 Vacunas `--lib` (TempDir, nombres ≤ 128 B)

| Vacuna | Oráculo |
|--------|---------|
| `aut336_ppr_blocked_without_dto` | Ledger PPR `blocked` + `execution_report.json` con fase `Pre-check CI remoto` / `blocked` / `friction_id`; sin `verdict.json` → `verdict: null`, `blocked_phase` = nombre, `blocking_findings` = `["friction_id:remote_ci_checks_pending"]`; `entry`+`lifecycle` presentes. |
| `aut336_ppr_blocked_with_dto` | Mismo ledger + `verdict.json` DTO (`schema`, `verdict: requiere_cambios`, `blocking_findings: ["AC-1: NO_APTO"]`) → `verdict` y findings del DTO; `blocked_phase` del reporte; stdout **sin** `body_markdown`. |
| `aut336_failed_projects_phase_findings` | Ledger `failed` + fase `status: failed` con `message` → `blocked_phase` y `message:…`. |
| `aut336_phase_reports_array_shape` | Sin `execution_report.json`; `phase_reports.json` array con fase `blocked` + `friction_id` → proyección D-REPORT (2). |
| `aut336_missing_report_sentinels` | Ledger `blocked` sin los tres ficheros → centinelas. |
| `aut336_running_status_sentinels` | Ledger `running` aunque exista reporte → centinelas. |
| `aut336_success_always_has_three_keys` | Éxito `completed`/`blocked` afirma presencia de las tres claves. |
| `aut336_da2_sanitizes_projected_findings` | Finding o `message` con ruta absoluta de host bajo TempDir → JSON sin abs host. |
| `aut336_detached_log_ignored` | `detached.log` con token único y path absoluto; payload no contiene ese token. |
| `aut336_skipped_reason_not_projected` | Fase blocked con `friction_id`; fase skipped con `reason`; findings no incluyen el `reason` de skipped. |
| `aut336_path_escape_sentinels` | `workspace_path` con `..` → centinelas; `success: true`. |

Helper de test: sembrar índice con `upsert_active_execution` + `active_execution_entry_extended`; escribir workspace relativo; invocar el helper de payload (D-TEST). 0 red. 0 mutación del índice vivo del piloto. Aserción `file_name.len() <= 128` B en ficheros creados.

## 7. Secuencia de compilación y sellado (Tekton)

Host autorizado (Cerbero MCP puede denegar `cargo`):

1. `cargo clippy --manifest-path SddIA/Cargo.toml -p sddia-qa --all-targets -- -D warnings`
2. `CARGO_TARGET_DIR=$PWD/SddIA/target cargo build --manifest-path SddIA/Cargo.toml -p sddia-qa`
3. `CARGO_TARGET_DIR=$PWD/SddIA/target cargo build --release --manifest-path SddIA/Cargo.toml -p sddia-qa` (**prohibido** `--workspace` como cierre de este PBI; KZ-PRM-05 se satisface con rebuild debug+release del crate tocado + KA-TOR-01)
4. `execute-process --seal-capsules --inputs '{"names":["sddia-qa"],"write_genome":false,"write_witness":true}'` (JSON inline)
5. `sddia-qa run-cargo-test --json -- -p sddia-qa --lib aut336_`
6. regresión `aut290_execution_status` y `aut330_`
7. `sddia-qa verify-compiled-capsules --json`
8. `sddia-qa capabilities-manifest --json` — `execution-status` sigue en slugs; `io_contracts` sigue `sddia.qa.execution-status.output/1.0.0`
9. Humo CLI: `execution-status --json --execution-id 007d8393-a74b-43f0-85e0-ed771efcd3cd` si el índice aún lo tiene `blocked`; si el PPR ya no está, las vacunas TempDir cierran AC-1…AC-4. No inventar éxito CLI.

## 8. Fuera de alcance (L-SCOPE)

- Extender `runtime-proofs-status` o reabrir attestation.
- Reabrir AUT-335 / indexación `cli-detach`.
- Mutar `pull-request-review` o `accept-pr`.
- Alterar flags `lifecycle` (AUT-330).
- Nuevo subcomando QA.
- Volcar `execution_report` / `body_markdown` / `remote_ci_checks`.
- Leer `detached.log`.
- Mutar índice, workspace o Git desde `execution-status`.
- Semillas Kaizen en `docs/todos/`.
- Reescribir `{persist}/_agent_handoff.md`.
- Bypass `SDDIA_SKIP_HOOKS` / `SDDIA_LAB_ALLOW_DIRTY` / `SDDIA_LAB_SKIP_DIFF_SEAL*`.

## 9. Impacto en Documentación

- Cascada de esta feature bajo `persist_ref`.
- Spec histórica AUT-290 §2.2 describe el payload pre-diagnóstico; no se reescribe (auditoría). El contrato vivo post-forja es esta spec + el JSON emitido.

## 10. Remisiones

| Ítem | Destino |
|------|---------|
| Clarificaciones | `clarify.md` (L-*) |
| Objetivos | `objectives.md` (O-QA-PPR-BLOCK, O1–O6, AC-1…AC-6) |
| Semilla | **PBI-CORE-QA-PPR-BLOCKING-FINDINGS** / refine `2c196db6-26f5-4753-8f16-a29b27108877` |
| Tracker | **AUT-336** → `.SddIA/state/tracker-outbound/AUT-336.jsonl` |
| Prerrequisito | `docs/fixes/aut-335/` (**AUT-335** APTO) |
| Canal 1 status | `docs/features/aut-290-canal-1-async-lifecycle/` |
| Flags `blocked` | `docs/fixes/aut-330/` |
| DTO | `SddIA/contracts/sddia.agent.review-verdict.schema.json` |
| Proceso | `SddIA/library/codexes/codex-software-engineering/process/feature.md` |
| Tormenta binaria | `KA-TOR-01` |
| Oráculo primero | `KZ-PRM-01` / `features-documentation-pattern` |

## 11. Ley de ejecución

- Git solo `skill:git-manager`.
- Persistencia piloto solo MCP `sddia-workspace-server` / cápsulas autorizadas.
- KM / `docs/todos/`: solo `agent:cumulo` o `Kaizen_Alert_Required`.
- Oráculo primero (`KZ-PRM-01`); baseline hermético Ola 0 (`KZ-PRM-03`) en `execution.md` por Tekton.
- Verdad objetiva: sin corrida autorizada → no inventar APTO.

## Veredicto Dedalo

`dedalo_verdict: ok` — blueprint mecanizable (talla S); handoff a Tekton vía `plan.md`.
