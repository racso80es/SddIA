---
feature_name: aut-350
created: "2026-12-27"
process: bug-fix
phase: design
branch_name: fix/aut-350
persist_ref: docs/fixes/aut-350
pbi_ref: AUT-350
tracker_ref: AUT-350
execution_id: "b880ec55-d798-4ad4-8f96-3f2f6ce24457"
priority: high
effort_est: S
value_class: BLINDAJE
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - AUT-331
  - AUT-295
  - AUT-146
  - AUT-284
  - ppr-ci-gate-details-url
impacts_doc: false
dedalo_verdict: ok
---

# Spec — AUT-350: eximir `local_qa: true` del pre-check CI remoto pre-LLM

Entrada: `objectives.md` (misión inyectada, cuerpo truncado en «Eximir loca») + semilla de runtime **AUT-350** + canal tracker `.SddIA/state/tracker-outbound/AUT-350.jsonl`. PersistKind::Fix → `docs/fixes/aut-350` (`sw_cycle_persist` `resolve_persist_ref` kind `bug-fix` slug `aut-350` → `canonical: docs/fixes/aut-350`, `legacy_alias: false`).
Este `spec.md` más `plan.md` son el contrato de Tekton. Hay blueprint porque el arreglo cubre el peaje `ppr_remote_ci_pre_llm_precheck`, vacunas `--lib` de regresión y rebuild KA-TOR-01 de `execute-process`.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — rama `fix/aut-350`, `persist_ref`, `execution_id`, misión truncada. Completar con semilla. |
| Semilla runtime AUT-350 | OK — regresión AUT-331 en `pull_request_review.rs` L943-982: el pre-check solo exime `merge_already_done` e `is_docs_only_profile`; omite `local_qa: true`. Push directo pre-PR cae a `assess_for_accept_merge` (L957) y emite `remote_pr_unresolvable`. Eximir `local_qa: true`; preservar el gate cuando `local_qa` es false/ausente; vacuna `--lib`. |
| Canal Linear AUT-350 | `.SddIA/state/tracker-outbound/AUT-350.jsonl` registra refine (2026-12-27T06:55Z) y lifecycle `bug-fix` (06:58Z). Cuerpo del issue **no** materializado como fichero local `AUT-350`. |
| MCP `sw_cycle_persist` | `persist_ref: docs/fixes/aut-350`, `legacy_alias: false`. |
| MCP `git_status` | `?? docs/fixes/aut-350/` |
| `SddIA/core/cumulo.paths.json` | OK — `fixPath=docs/fixes`. |
| `.SddIA/project.md` | OK — `tracker.provider: linear`. |
| `pull_request_review.rs` L943-982 | OK — `ppr_remote_ci_pre_llm_precheck`: no-op solo si `merge_already_done` o `docs-only`; L957 llama `assess_for_accept_merge`. Cero mención de `local_qa`. |
| `accept_pr_remote_ci.rs` | OK — URL vacía → `friction_id: remote_pr_unresolvable`, `blocked: true`. |
| `route_domain_core.rs` | OK — `is_local_qa_event` (`Local_QA_Requested` o `emitter_agent=git-hook-pre-push`) inyecta `process_inputs.local_qa = true` al despachar PPR. |
| `pre_push_gate.sh` | OK — primer push de rama (sin PR OPEN) emite `Local_QA_Requested` **antes** de `delivery-close-cycle`; aún no hay PR remoto. |
| `residual_runner.rs` | OK — peaje post-«Preparación de rama»; si `status==blocked` aplica `ppr_apply_remote_ci_precheck_halt` y **corta** Triaje/LLM/handoff. `executor.rs` no invoca el pre-check (PPR vive en residual). |
| `handoff_accept_pr` | OK — gate CI remoto con `status: executed` + `accept_pr_handoff_status: blocked` (no aborta el proceso). El halt temprano de AUT-331 sí aborta Local QA. |
| AUT-331 spec | OK — L-DOCS-ONLY / L-KEEP-HANDOFF / peaje pre-LLM; no contempló el witness `local_qa` pre-PR. |
| Oráculos de Diseño | `SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut331_` → 11 passed; `aut331_precheck` → 3 passed; `aut295_` → 5 passed; `aut350_` → 0 tests. |

Carga Dedalo: `cumulo.paths.json` leído (SSOT topológico); `features-documentation-pattern` v1.3.0 + proceso `bug-fix` v1.4.4 como pack activo; RBAC Tekton (`ecosystem-evolution`, `filesystem-ops`, `source-control`, `system-operations`) cubre `skill:filesystem-manager`, `skill:git-manager` y `skill:shell-executor`. Requisitos mecanizables: no escala a Mayeuta.

## Problema

AUT-331 insertó un peaje CI remoto **antes** del primer LLM de `pull-request-review`. El peaje es correcto para el PPR disparado por `PullRequest_Presented` (ya hay PR). El mismo proceso PPR también corre como witness de pre-push vía `Local_QA_Requested`, con `local_qa: true`, **antes** de abrir el PR.

Hoy el no-op del peaje es:

```text
ppr_remote_ci_pre_llm_precheck
  merge_already_done → None
  docs-only          → None
  (local_qa ignorado)
  assess_for_accept_merge  → sin PR → remote_pr_unresolvable → blocked
        ↓
residual_runner halt
  cola PPR skipped (remote_ci_precheck_blocked)
  Local_QA_Requested falla → pre-push BLOCKED
```

El primer `git push` de una rama `fix/*` / `feat/*` con delta activo no puede completar Local QA: el PR todavía no existe (DCC aún no ha publicado). El handoff tardío de AUT-146 devolvía `executed`+`blocked` y **no** abortaba el witness; el peaje pre-LLM de AUT-331 sí aborta.

## Reproducción (locked)

1. `fs_read` de `pull_request_review.rs` L943-982: no-op solo `merge_already_done` y `is_docs_only_profile`; L957 `assess_for_accept_merge`.
2. `fs_read` de `accept_pr_remote_ci.rs`: `pr_url` vacío → `remote_pr_unresolvable`.
3. `fs_read` de `route_domain_core.rs`: evento Local QA → `local_qa: true` en inputs PPR.
4. `fs_read` de `pre_push_gate.sh`: Local QA ocurre antes de DCC en rama nueva.
5. `fs_read` de `residual_runner.rs`: pre-check blocked → halt de cola.
6. TempDir sin `.git`: `ppr_remote_ci_pre_llm_precheck` con `qa_profile=full`, `local_qa=true`, sin `pr_url` → hoy `Some(report)` blocked; debe ser `None`.
7. Mismo TempDir con `local_qa` false o ausente → sigue `Some` blocked (`remote_pr_unresolvable` en TempDir sin `.git`; `remote_ci_gh_view_failed` si hay `.git` y `gh pr view` falla).

Ola 0 captura este rojo **antes** de mutar producto.

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| Pre-check AUT-331 | Exenciones incompletas: falta el modo witness `local_qa` |
| Dispatch watcher | Local QA inyecta `local_qa: true`; el pre-check no lo lee |
| Assessment | Sin URL resoluble → fail-closed `remote_pr_unresolvable` (correcto para Presented) |
| Halt residual | Pre-check blocked corta PPR entero; Local QA no llega a attestation |
| Handoff | Conserva el gate; un blocked de handoff **no** halt-ea el proceso |
| Timing pre-push | Local QA corre cuando el PR aún no existe |

## Directrices (D1–D8)

| ID | Decisión |
|----|----------|
| **D1** | En `ppr_remote_ci_pre_llm_precheck`, tras las exenciones `merge_already_done` y `docs-only`, si `truthy_flag(inputs, "local_qa")` **o** `truthy_flag(state, "local_qa")` → `return None`. Misma semántica `truthy_flag` ya usada en ese módulo (`true`/`1`/`yes`/`on`). |
| **D2** | `local_qa` false, ausente o no truthy: el peaje **sigue** llamando `assess_for_accept_merge` con `resolve_lab_skip_remote_pr_ci`. Presented / PPR sin Local QA no cambia. |
| **D3** | Actualizar el comentario L943: `None` = no-op (`docs-only` / `merge_already_done` / `local_qa`). |
| **D4** | Conservar L-KEEP-HANDOFF: `handoff_accept_pr` sigue invocando `assess_for_accept_merge`. Este fix no exime el handoff. |
| **D5** | Conservar AUT-331 (`aut331_*`), lab skip, halt de cola, flatten `details_url`, y AUT-295 (`aut295_*` bootstrap coherence). Cero cambio en `accept_pr_remote_ci.rs`, `residual_runner.rs`, genoma PPR, hooks. |
| **D6** | Vacunas `--lib` prefijo `aut350_`, TempDir, 0 red, 0 mutación del índice vivo. Nombres ≤ 128 B. |
| **D7** | Rebuild KA-TOR-01 de `execute-process` (debug + release). Cero genoma de proceso. Cero `docs/todos/`. `impacts_doc: false`. |
| **D8** | Git solo `skill:git-manager`. Artefactos de ciclo bajo `docs/fixes/aut-350`. |

Mapa locked post-fix:

| Entrada | Resultado |
|---------|-----------|
| `local_qa: true`, perfil `full`, sin PR | pre-check `None`; PPR sigue; Local QA puede atestar |
| `local_qa` ausente o false, sin PR | pre-check evalúa; blocked fail-closed |
| `docs-only` | sigue `None` (AUT-331) |
| `merge_already_done` | sigue `None` |
| `lab_skip_remote_pr_ci_gate` sin local_qa | peaje registrado, no blocked |
| Presented + CI failed/pending | halt 0 LLM (AUT-331 intacto) |

## Solución

### Ola 0 — oráculo en rojo (antes de mutar producto)

Tekton materializa `{persist_ref}/oracle-red.log` con evidencia **real**:

1. `fs_read` L943-982: cero `local_qa` en el pre-check.
2. `fs_read` de `route_domain_core.rs` inyección `local_qa` y de `pre_push_gate.sh` Local QA pre-DCC.
3. `fs_read` de `residual_runner.rs` peaje + halt.
4. Vacunas actuales `aut331_` (11) y `aut295_` (5) verdes; `aut350_` = 0 tests.
5. Test rojo añadido **primero**: `aut350_precheck_skips_when_local_qa_true` falla sobre el binario actual (espera `None`, obtiene `Some(blocked)`).

Queda prohibido mutar el cuerpo de `ppr_remote_ci_pre_llm_precheck` hasta capturar ese rojo. Añadir el test en rojo forma parte de Ola 0.

### L1 — Exención `local_qa` (AC-1, AC-2)

En `pull_request_review.rs`, dentro de `ppr_remote_ci_pre_llm_precheck`:

```rust
if truthy_flag(inputs, "local_qa") || truthy_flag(state, "local_qa") {
    return None;
}
```

Insertar **después** de `docs-only` y **antes** de `resolve_lab_skip_remote_pr_ci` / `assess_for_accept_merge`.

### L2 — Vacunas y rebuild (AC-3, AC-4)

| Vacuna | Oráculo |
|--------|---------|
| `aut350_precheck_skips_when_local_qa_true` | `local_qa: true`, `qa_profile: full`, TempDir sin PR → `None`; state sin `ppr_remote_ci_precheck_blocked` |
| `aut350_precheck_skips_when_state_local_qa_true` | `state.local_qa=true`, inputs sin flag → `None` |
| `aut350_precheck_blocks_when_local_qa_false` | `local_qa: false` → `Some` + `status=blocked` |
| `aut350_precheck_blocks_when_local_qa_absent` | sin clave `local_qa` → `Some` + `status=blocked` |
| regresión | `aut331_*` (11) + `aut295_*` (5) |

Patrón TempDir: igual que `aut331_precheck_docs_only_skipped` / `aut284_skip_lab_false_blocks_without_pr` (0 `git init` para forzar resolución sin `.git`).

Comandos (host autorizado; Cerbero MCP permite `SddIA/target/release/sddia-qa`):

```text
SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut350_
SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut331_
SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut295_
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
| **AC-1** | `local_qa` truthy (inputs o state) hace no-op el pre-check pre-LLM, sin marcar `ppr_remote_ci_precheck_blocked`. | Vacunas `aut350_precheck_skips_when_local_qa_true`, `aut350_precheck_skips_when_state_local_qa_true`. Ola 0: hoy el mismo input blocked. |
| **AC-2** | `local_qa` false o ausente conserva el gate: sin PR el pre-check sigue blocked. | Vacunas `aut350_precheck_blocks_when_local_qa_false`, `aut350_precheck_blocks_when_local_qa_absent`. |
| **AC-3** | AUT-331 y AUT-295 intactos: docs-only skip, lab skip, halt failed/pending, handoff sigue llamando assessment, bootstrap local_qa. | `run-cargo-test --lib aut331_` (11) y `aut295_` (5). Test estructural `aut331_handoff_still_calls_assess_for_accept_merge`. |
| **AC-4** | Vacunas `aut350_` verdes; rebuild `execute-process`; KA-TOR-01; cero `docs/todos/`; genoma PPR intacto. | filtros D6; porcelain git-manager; `verify-compiled-capsules --json`. |

## Fuera de alcance

- Relajar `handoff_accept_pr` o `accept-pr` / `assess_for_accept_merge`.
- Eximir Local QA del gate CI cuando ya existe `pr_url` en un PPR Presented (`local_qa` ausente).
- Reescribir genoma `pull-request-review` / hooks / `residual_runner` peaje.
- Polling de CI remoto.
- Semillas Kaizen bajo `docs/todos/`.
- Reescribir `{persist}/_agent_handoff.md`.
- Bypass `SDDIA_SKIP_HOOKS` / `SDDIA_LAB_ALLOW_DIRTY` / `SDDIA_LAB_SKIP_PPR_ATTESTATION_ACCEPT`.

## Touchpoints (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/pull_request_review.rs` | D1–D3 + vacunas `aut350_*` |
| `docs/fixes/aut-350/` | `oracle-red.log` en Ola 0; resto en fases posteriores |

**Conservar:** peaje Presented AUT-331; halt de cola; handoff CI; lab skip; docs-only; merge_already_done; AUT-295; inyección `local_qa` en dispatch.

## Impacto en Documentación

- `impacts_doc: false`. El contrato vivo es el motor `execute-process` + esta spec.

## Remisiones

| Ítem | Destino |
|------|---------|
| Semilla | **AUT-350** |
| Pre-check CI remoto pre-LLM | **AUT-331** / `ppr-ci-gate-details-url` |
| Gate CI handoff | **AUT-146** |
| skip_lab unresolvable | **AUT-284** |
| Local QA bootstrap coherence | **AUT-295** |
| Tormenta binaria | `KA-TOR-01` |
| Oráculo primero | `KZ-PRM-01` / `features-documentation-pattern` |

## Nota canal Linear

Cuerpo del issue **AUT-350** no materializado como fichero local (ni `AUT-350` ni `item.refined.md` de este ciclo). El canal único leído es `.SddIA/state/tracker-outbound/AUT-350.jsonl`. Diseño anclado en semilla inyectada + `objectives.md` + evidencia de árbol + tests de regresión corridos en Diseño.

## Veredicto Dedalo

`dedalo_verdict: ok` — blueprint mecanizable (talla S); handoff a Tekton vía `plan.md`.
