---
feature_name: aut-345
created: "2026-12-25"
process: bug-fix
phase: design
branch_name: fix/aut-345
persist_ref: docs/fixes/aut-345
pbi_ref: AUT-345
tracker_ref: AUT-345
execution_id: "5fb312ce-c3c4-475f-9c58-6113efe01e46"
priority: high
effort_est: M
value_class: BLINDAJE
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - AUT-178
  - AUT-182
  - AUT-190
  - AUT-267
  - AUT-290
  - AUT-335
  - AUT-336
  - merge-thermo-03-delta-profile
  - merge-thermo-04-attestation
impacts_doc: false
dedalo_verdict: ok
---

# Spec — AUT-345: reclasificar `qa_profile` en el watcher y cerrar cli-detach B1/B2

Entrada: `objectives.md` (misión inyectada) + semilla de runtime **AUT-345** + canal tracker `.SddIA/state/tracker-outbound/AUT-345.jsonl`. PersistKind::Fix → `docs/fixes/aut-345` (`sw_cycle_persist` `resolve_persist_ref` kind `bug-fix` slug `aut-345` → `canonical: docs/fixes/aut-345`, `legacy_alias: false`).
Este `spec.md` más `plan.md` son el contrato de Tekton. Hay blueprint porque el arreglo cubre despacho PPR, cinturón de atestación, clasificación pre-push, identidad detach, cierre pre-fase y lector `execution-status`, más vacunas `--lib` y rebuild KA-TOR-01 de `execute-process` y `sddia-qa`.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — rama `fix/aut-345`, `persist_ref`, `execution_id`, misión completa. |
| Semilla runtime AUT-345 | OK — (1) clasificación `qa_profile: docs-only` en `eda-bus-watcher` sobre delta activo; (2) cli-detach B1 `correlation_id`; (3) B2 `failed` pre-fase en `main.rs` tras ACK; (4) `death_reason` sanitizado 0 DA-2 si `status == "running" && !process_alive`. |
| Canal Linear AUT-345 | `.SddIA/state/tracker-outbound/AUT-345.jsonl` registra refine/lifecycle. Cuerpo del issue **no** materializado como fichero local. |
| MCP `sw_cycle_persist` | `persist_ref: docs/fixes/aut-345`, `legacy_alias: false`. |
| MCP `git_status` | `?? docs/fixes/aut-345/` |
| `SddIA/core/cumulo.paths.json` | OK — `fixPath=docs/fixes`. |
| `route_domain_core.rs` despacho `pull-request-review` | OK — `author: "eda-bus-watcher"`; copia `qa_profile` del payload si existe; **no** clasifica el delta de la rama; `code_diff` fijo `origin/main...HEAD`. |
| `qa_profile.rs` | OK — consume perfil; no clasifica. |
| `pull_request_review.rs` | OK — triaje documental determinista solo si inputs ya son `docs-only`; sella `state.qa_profile=docs-only`. |
| `qa_attestation.rs` | OK — `try_write_from_ppr` toma `state`/`inputs` o default `full`; `validate_attestation_value` bloquea `docs-only` + `delta_class=active` (`qa_attestation_profile_blocked`). `resolve_delta_class` fail-closed `active` si falta. |
| `pre_push_gate.sh` + `hook_common.sh` | OK — `path_is_passive`: `docs/*` pasivo; `README.md` activo; `*.md` raíz pasivo salvo `SddIA/` y `.SddIA/`. `delta_class_for_paths` vacío → `passive`. PR OPEN usa `remote_sha..local_sha` (incremental). |
| `.SddIA/proofs/hook-timings/hook-timings.jsonl` | OK — `2026-12-25T07:44:30Z` `refactor/aut341-sddia-run-invoke-dispatch` `delta_class: passive`; `07:44:53Z` mismo branch `passive` + `attestation_hit: true`. |
| PPR `19234e8d-9c2f-44ec-bee6-fa64c1f870a8` | OK — `ppr-documental-deterministic`, fases agente `qa-profile-skip`, handoff `qa_profile_docs_only`, `status_code: 0`, ledger `completed`. Rama con código (`sddia-run.sh`, `execute-process`, scripts). |
| PPR `a6d3c2b2-411e-4671-a2a6-0c17542253a0` | OK — mismo perfil `docs-only`; triaje documental falló por `verify_diff_digest`. |
| PPR Presented `138ffd50-…` aut-344 | OK — payload Presented **sin** `qa_profile`; Local_QA de ese ciclo sí trajo `full`. El hueco vivo más reciente es el Local_QA `docs-only` de AUT-341. |
| `cli_detach.rs` | OK — PEC/ACK usan `correlation_id` (fallback `execution_id`); hijo reparsea argv; env solo `SDDIA_DETACHED_EXECUTION_ID`; registro `running`+pid **antes** del ACK. |
| `workspace.rs` `bootstrap_workspace` | OK — honra `SDDIA_DETACHED_EXECUTION_ID`; **no** lee correlación. |
| `main.rs` | OK — `catch_unwind(run_main)` emite envelope de fallo; **no** marca ledger `failed` si el hijo detach aborta tras el ACK. `maybe_detach` vive en `engine/mod.rs` `run_process`. |
| `execution_registry.rs` | OK — sin `death_reason` ni `correlation_id`. |
| `execution_status.rs` | OK — `process_alive`; diagnóstico AUT-336 solo `blocked`/`failed`; running proyecta centinelas aunque el proceso esté muerto. Vacuna `aut336_detached_log_ignored` prohíbe leer `detached.log`. |
| F1 vivo `727f8de1-4875-4cb3-a7e7-f11cf64cc9a0` | OK — `status: running`, `process_alive: false`, **sin** clave `death_reason`; centinelas AUT-336 intactos. |
| Oráculos de Diseño | `sddia-qa run-cargo-test --json -- -p execute-process --lib aut335_` → 8 passed; `aut178_` → 5 passed; `-p sddia-qa --lib aut336_` → 11 passed. Cero vacuna `aut345_`. |

Carga Dedalo: `cumulo.paths.json` leído (SSOT topológico); `features-documentation-pattern` v1.3.0 + proceso `bug-fix` v1.4.4 como pack activo; RBAC Tekton (`ecosystem-evolution`, `filesystem-ops`, `source-control`, `system-operations`) cubre `skill:filesystem-manager`, `skill:git-manager` y `skill:shell-executor`. Requisitos mecanizables: no escala a Mayeuta.

## Problema

### Defecto 1 — `docs-only` sobre delta activo bloquea `accept-pr`

El perfil `docs-only` es lícito solo si el delta de la rama frente a `origin/main` (o `main`) es **pasivo**. La aduana `qa-attestation/1.0` deniega `docs-only` cuando el delta es **activo**.

Hoy el productor del perfil y el despacho del watcher no comparten ese SSOT:

```text
pre-push PR OPEN
  delta_paths = remote_sha..local_sha     ← incremental, no origin/main...local_sha
  paths vacíos o solo docs/* → delta_class=passive → qa_profile=docs-only
  Local_QA_Requested { branch, qa_profile: docs-only }
        ↓
route-domain / eda-bus-watcher
  copia payload.qa_profile  (sin reclasificar la rama)
  code_diff = origin/main...HEAD   ← HEAD del watcher puede no ser la rama del PR
        ↓
PPR docs-only
  triaje documental determinista
  omite RBAC / veredicto LLM / handoff accept-pr
  escribe atestación qa_profile=docs-only
        ↓
accept-pr
  resolve_delta_class fail-closed active
  docs-only + active → qa_attestation_profile_blocked
```

Evidencia viva 2026-12-25: hook `refactor/aut341-…` `passive`; PPR `19234e8d` corrió `docs-only` hasta `completed` sobre una rama con código; PPR posterior `c9628267` sí ejecutó el camino `full` y fusionó. El primer Presented de esa rama (`9c4314de`) **no** era `docs-only` (pre-check CI remoto ejecutado): el perfil espurio entra por Local_QA / copia del watcher, no por el Presented inicial.

### Defecto 2 — cli-detach B1/B2 y cadáver `running`

**B1.** El padre resuelve `correlation_id` para PEC y ACK. El hijo recibe el argv original (sin `--detach`). Si los inputs no traían `correlation_id`, el hijo puede generar otro. `bootstrap_workspace` honra `SDDIA_DETACHED_EXECUTION_ID` y no hay homólogo de correlación.

**B2.** Tras el ACK el índice queda `running`+pid. Si el hijo aborta (`parse`/`run_main`/panic) **antes** del primer flush de fase, el ledger permanece `running` con proceso muerto. `main.rs` solo emite el envelope de fallo.

**Lector.** `sddia-qa execution-status` sobre `727f8de1-…` devuelve `running` + `process_alive: false` + centinelas AUT-336 y **cero** `death_reason`. Canal 1 no explica la muerte.

## Reproducción (locked)

### D1

1. `fs_read` de `route_domain_core.rs` despacho PPR: copia `qa_profile_from_event_payload`; 0 clasificación de paths de la rama.
2. `fs_read` de `pre_push_gate.sh` `handle_pre_push_pr_open`: clasifica `delta_paths_for_push(remote_sha, local_sha)`.
3. `fs_read` de `hook_common.sh`: vacío → `passive`; `docs/*` pasivo.
4. Timing `2026-12-25T07:44:30Z` rama AUT-341 `delta_class: passive`.
5. Workspace PPR `19234e8d-…/execution_report.json`: handlers `ppr-documental-deterministic` + `qa-profile-skip` + `qa_profile_docs_only`.
6. `qa_attestation.rs`: `docs-only` + `active` → error de perfil.

### D2

1. `cli_detach.rs` `maybe_detach`: env de ejecución sí; env/argv de `correlation_id` no.
2. `workspace.rs`: solo `SDDIA_DETACHED_EXECUTION_ID`.
3. `main.rs` `catch_unwind`: envelope; 0 upsert `failed`.
4. `sddia-qa execution-status --json --execution-id 727f8de1-4875-4cb3-a7e7-f11cf64cc9a0` → `running` / `process_alive: false` / sin `death_reason`.

Ola 0 captura este rojo **antes** de mutar producto.

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| Productor hook | PR OPEN clasifica el diff incremental; vacío → `passive` → `docs-only` |
| Despacho watcher | Copia el perfil del payload; autor `eda-bus-watcher`; no mira paths de `payload.branch` vs `origin/main` |
| `code_diff` PPR | `origin/main...HEAD` ligado al HEAD actual, no a la rama del evento |
| PPR | Obedece inputs; sella `docs-only` y escribe atestación |
| accept-pr | Fail-closed `active`; `docs-only` ilegítimo bloquea fusión |
| Detach B1 | Identidad de correlación no viaja al hijo |
| Detach B2 | Aborto post-ACK pre-fase no cierra el ledger |
| execution-status | No expone causa de muerte del `running` cadáver |

## Directrices (D1–D16)

| ID | Decisión |
|----|----------|
| **D1** | SSOT de clasificación para despacho PPR: paths de `git diff --name-only origin/main...<branch>` (fallback `main...<branch>`). **Prohibido** usar `HEAD` del watcher salvo que HEAD sea esa rama. Espejo de `path_is_passive` de `hook_common.sh`. |
| **D2** | Diff vacío, ref ausente o git fallido → `delta_class=active` (fail-closed). El vacío **no** es pasivo en el despacho. |
| **D3** | En `assemble` PPR (`author=eda-bus-watcher`): si D1/D2 dan `active`, `qa_profile` inyectado es **`full`**, aunque el payload traiga `docs-only`. Si el delta es `passive`, se admite `docs-only` (payload o inferido). Perfil ausente + pasivo → `docs-only`; ausente + activo → `full`. |
| **D4** | El override D3 aplica a `Local_QA_Requested` y a `PullRequest_Presented`. Presented sin perfil deja de caer en un default ciego: se clasifica la rama. |
| **D5** | Cinturón PPR: al inicio del proceso, si inputs dicen `docs-only` y el delta vivo de `pr_branch` es `active`, **elevar** a `full` antes de fases. No escribir atestación `docs-only` si el delta vivo es `active`. |
| **D6** | Cinturón `try_write_from_ppr`: si el perfil a sellar es `docs-only`, reclasificar la rama; si `active`, escribir `full` solo cuando el PPR corrió camino full; si el PPR fue `docs-only` sobre delta activo, **no** escribir atestación (fail-closed, paridad AUT-182). |
| **D7** | Alinear hook: `handle_pre_push_pr_open` y el present de rama nueva clasifican `origin/main...local_sha` (o `main...`), no el incremental `remote_sha..local_sha`. Vacío en hook → `active` (deja de mapear a `docs-only`). Conservar `path_is_passive`. |
| **D8** | B1: el padre detach inyecta `SDDIA_DETACHED_CORRELATION_ID` con el mismo `correlation_id` del PEC/ACK. El hijo (bootstrap / `run_process`) hidrata `correlation_id` si inputs vienen en blanco (`set_if_blank`). Overlay de inputs no vacío se conserva. Prohibido que el hijo genere un UUID distinto al del ACK. |
| **D9** | B1 aditivo: reescribir `--inputs` / `--inputs-file` del hijo para incluir `execution_id` y `correlation_id` ya resueltos, de modo que un reparse no dependa solo del env. |
| **D10** | B2: en el **hijo** (`SDDIA_DETACHED_EXECUTION_ID` presente), `main.rs` envuelve la corrida. Si `run_main` retorna `Err`, el envelope es fallo, o hay panic, **y** aún no hay flush de fase (`phase_reports` ausente o vacío) **y** el ledger sigue `running`, upsert `failed` + `death_reason` sanitizado. No pisar `cancelled` ni un terminal ya escrito por residual. |
| **D11** | `death_reason` persistido: texto corto, sin rutas absolutas de host, sin secretos. Fuente: mensaje de error / `panic interno del orquestador`. Tope 512 B. |
| **D12** | `execution-status`: si `status == "running" && !process_alive`, añadir clave `death_reason` (string sanitizado). Si no aplica el predicado, `death_reason: null`. Fuentes en orden: campo de índice; error de `execution_report.json`; literal `process_not_alive`. **Prohibido** leer `detached.log` (conservar `aut336_detached_log_ignored`). Conservar centinelas AUT-336 de `verdict` / `blocked_phase` / `blocking_findings` en running. DA-2: el JSON de éxito sigue fallando cerrado si hay paths absolutos de host. |
| **D13** | `success_payload` siempre incluye las tres claves AUT-336 **y** `death_reason` (aditivo). Schema id se conserva; el campo nuevo es opcional para lectores viejos. |
| **D14** | Conservar AUT-178 (skip imprenta `docs-only`), AUT-182 (no atestar si triaje falla), AUT-335 (registro pre-ACK), AUT-336 (proyección blocked/failed), allowlist detach PPR, PEC `awaiting_agents`. |
| **D15** | Vacunas `--lib` prefijo `aut345_`, TempDir, 0 red, 0 mutación del índice vivo. Conservar `aut335_*`, `aut336_*`, `aut178_*`. Nombres ≤ 128 B. |
| **D16** | Rebuild KA-TOR-01 de `execute-process` **y** `sddia-qa` (debug + release). Cero genoma de proceso. Cero `docs/todos/`. `impacts_doc: false`. |

Mapa locked post-fix:

| Entrada | Resultado |
|---------|-----------|
| Local_QA `docs-only` + rama con código vs `origin/main` | PPR `full`; atestación `full` |
| Delta realmente pasivo (`docs/*` solo) | `docs-only` sigue lícito |
| Payload `docs-only` + git no resoluble | `full` fail-closed |
| Detach sin `correlation_id` en CLI | hijo usa el mismo id del ACK |
| Hijo detach aborta pre-fase | ledger `failed`, no `running` eterno |
| Índice `running` + proceso muerto | `death_reason` presente, 0 DA-2 |

## Solución

### Ola 0 — oráculo en rojo (antes de mutar producto)

Tekton materializa `{persist_ref}/oracle-red.log` con evidencia **real**:

1. `fs_read` del despacho PPR en `route_domain_core.rs` (copia de perfil; 0 clasificación).
2. `fs_read` de `pre_push_gate.sh` / `hook_common.sh` (incremental PR OPEN; vacío → passive).
3. Timing AUT-341 `passive` + `execution_report` PPR `19234e8d` `docs-only`.
4. `fs_read` de `cli_detach.rs`, `workspace.rs`, `main.rs`, `execution_status.rs`.
5. F1 `727f8de1-…` sin `death_reason`.
6. Vacunas actuales `aut335_` / `aut336_` / `aut178_` verdes; 0 `aut345_`.

Queda prohibido mutar fuentes de producto hasta capturar ese rojo.

### L1 — Clasificador SSOT y override en el watcher (AC-1, AC-2)

1. Extraer `path_is_passive` + `delta_class_for_branch(repo, branch)` en Rust (p. ej. `qa_profile.rs` o módulo hermano), paridad `hook_common.sh` salvo D2.
2. En despacho PPR, aplicar D3/D4 **después** de leer el payload y **antes** de invocar el proceso.
3. Vacuna TempDir: rama con path `SddIA/engine/x.rs` vs main + payload `docs-only` → inputs `full`.

### L2 — Cinturones PPR / atestación / hook (AC-3, AC-4)

1. PPR eleva perfil (D5).
2. `try_write_from_ppr` aplica D6.
3. Hook D7: mismo rango `origin/main...local_sha` y vacío → `active`.
4. Conservar `docs-only` real (solo `docs/features/x/spec.md`) → sigue `docs-only`.

### L3 — Detach B1/B2 (AC-5, AC-6)

1. Env + reescritura de inputs (D8/D9).
2. `bootstrap_workspace` hidrata correlación.
3. `main.rs` cierre pre-fase (D10/D11).

### L4 — `death_reason` en execution-status (AC-7)

1. D12/D13 en `execution_status.rs`.
2. Sanitizar con `sanitize_value` / `sanitize_owned` ya existentes.
3. No leer `detached.log`.

### L5 — Vacunas y rebuild (AC-8)

| Vacuna | Oráculo |
|--------|---------|
| `aut345_watcher_overrides_docs_only_on_active_delta` | payload `docs-only` + path activo → `full` |
| `aut345_watcher_keeps_docs_only_on_passive_delta` | solo `docs/*` → `docs-only` |
| `aut345_watcher_unresolved_delta_fail_closed_full` | ref ausente → `full` |
| `aut345_ppr_upgrades_docs_only_when_branch_active` | inputs `docs-only` + delta activo → no skip de fases agente |
| `aut345_attestation_refuses_docs_only_on_active` | write `docs-only` + activo → no sella `docs-only` |
| `aut345_detach_propagates_correlation_id` | ACK id ≡ env/inputs del hijo |
| `aut345_detach_child_marks_failed_pre_phase` | aborto simulado → ledger `failed` |
| `aut345_execution_status_death_reason_when_running_dead` | running + pid muerto → `death_reason` sanitizado |
| `aut345_execution_status_death_reason_null_when_alive_or_terminal` | running vivo o completed → `null` |
| regresión | `aut335_*` `aut336_*` `aut178_*` |

Comandos (host autorizado; Cerbero MCP permite `SddIA/target/release/sddia-qa`):

```text
SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut345_
SddIA/target/release/sddia-qa run-cargo-test --json -- -p sddia-qa --lib aut345_
SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut335_
SddIA/target/release/sddia-qa run-cargo-test --json -- -p sddia-qa --lib aut336_
SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut178_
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
| **AC-1** | El despacho `eda-bus-watcher` no inyecta `docs-only` si el delta de `payload.branch` vs `origin/main` es activo. | Vacuna `aut345_watcher_overrides_docs_only_on_active_delta`. Ola 0: copia ciega del payload; PPR `19234e8d` `docs-only`. |
| **AC-2** | Delta pasivo real sigue pudiendo despachar `docs-only`. Delta irresoluble → `full`. | Vacunas `aut345_watcher_keeps_docs_only_on_passive_delta`, `aut345_watcher_unresolved_delta_fail_closed_full`. |
| **AC-3** | PPR no corre triaje `docs-only` ni omite handoff si la rama es activa. | Vacuna `aut345_ppr_upgrades_docs_only_when_branch_active`. |
| **AC-4** | No se escribe atestación `docs-only` sobre delta activo. Hook PR OPEN clasifica `origin/main...local_sha`; vacío → `active`. | Vacuna `aut345_attestation_refuses_docs_only_on_active` + path-assert D7 en `pre_push_gate.sh`. |
| **AC-5** | El hijo detach usa el mismo `correlation_id` que el ACK/PEC. | Vacuna `aut345_detach_propagates_correlation_id`. |
| **AC-6** | Aborto del hijo detach tras ACK y antes de fase → índice `failed`, no `running`. | Vacuna `aut345_detach_child_marks_failed_pre_phase`. |
| **AC-7** | `execution-status` con `running && !process_alive` expone `death_reason` sanitizado (0 DA-2). Fuera de ese predicado, `null`. No lee `detached.log`. Centinelas AUT-336 en running se conservan. | Vacunas `aut345_execution_status_death_reason_*` + regresión `aut336_detached_log_ignored` / `aut336_running_status_sentinels`. Ola 0: `727f8de1-…` sin la clave. |
| **AC-8** | Vacunas `aut345_` verdes; regresión citada; rebuild `execute-process` y `sddia-qa`; KA-TOR-01; cero `docs/todos/`; genomas de proceso intactos. | `run-cargo-test` filtros D15; porcelain git-manager; `verify-compiled-capsules --json`. |

## Fuera de alcance

- Relajar el peaje accept-pr `docs-only`+`active` (sigue fail-closed).
- Backfill de atestaciones o PPR históricos (`19234e8d`, `a6d3c2b2`).
- Reescribir genomas `pull-request-review` / `delivery-close-cycle`.
- Convertir `--detach` en `--async` o ampliar la allowlist.
- Indexar `correlation_id` en `active-executions.json` (B1 viaja por env/inputs).
- Leer `detached.log` desde execution-status.
- Semillas Kaizen bajo `docs/todos/`.
- Reescribir `{persist}/_agent_handoff.md`.
- Bypass `SDDIA_SKIP_HOOKS` / `SDDIA_LAB_ALLOW_DIRTY` / `SDDIA_LAB_SKIP_DIFF_SEAL*` / `SDDIA_LAB_SKIP_PPR_ATTESTATION_ACCEPT`.

## Touchpoints (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/qa_profile.rs` | clasificador D1/D2 + vacunas de perfil |
| `SddIA/engine/execute-process/src/engine/route_domain_core.rs` | override D3/D4 en despacho PPR |
| `SddIA/engine/execute-process/src/engine/pull_request_review.rs` | cinturón D5 |
| `SddIA/engine/execute-process/src/engine/qa_attestation.rs` | cinturón D6 |
| `SddIA/scripts/qa/git-hooks/pre_push_gate.sh` | D7 rango vs `origin/main` |
| `SddIA/scripts/qa/git-hooks/hook_common.sh` | D7 vacío → `active` |
| `SddIA/engine/execute-process/src/engine/cli_detach.rs` | B1 env + rewrite inputs |
| `SddIA/engine/execute-process/src/engine/workspace.rs` | hidratar `correlation_id` detach |
| `SddIA/engine/execute-process/src/main.rs` | B2 failed pre-fase |
| `SddIA/engine/execute-process/src/engine/execution_registry.rs` | campo `death_reason` aditivo en upsert |
| `SddIA/tools/sddia-qa/src/execution_status.rs` | D12/D13 |
| `docs/fixes/aut-345/` | `oracle-red.log` en Ola 0; resto en fases posteriores |

**Conservar:** peaje accept-pr; skip AUT-178; no-atestación AUT-182; registro AUT-335; diagnóstico AUT-336; `path_is_passive`; allowlist PPR.

## Impacto en Documentación

- `impacts_doc: false`. El contrato vivo es el motor + hooks + `execution-status` + esta spec.

## Remisiones

| Ítem | Destino |
|------|---------|
| Semilla | **AUT-345** |
| Perfil docs-only / reseal | **AUT-178** |
| No atestar si triaje falla | **AUT-182** |
| Gate digest PPR | **AUT-190** |
| Author de atestación | **AUT-267** |
| Índice detach | **AUT-335** |
| Diagnóstico execution-status | **AUT-336** |
| Clasificación delta | **merge-thermo-03-delta-profile** |
| Atestación | **merge-thermo-04-attestation** |
| Tormenta binaria | `KA-TOR-01` |
| Oráculo primero | `KZ-PRM-01` / `features-documentation-pattern` |

## Nota canal Linear

Cuerpo del issue **AUT-345** no materializado vía adaptador Linear/MCP. Diseño anclado en semilla inyectada + `objectives.md` + evidencia de árbol + timings + workspaces PPR + F1 `execution-status`.

## Veredicto Dedalo

`dedalo_verdict: ok` — blueprint mecanizable (talla M); handoff a Tekton vía `plan.md`.
