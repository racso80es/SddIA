---
feature_name: ppr-ci-gate-details-url
created: "2026-12-22"
updated: "2026-12-22"
process: feature
base: main
scope: "Pre-check assess_for_accept_merge pre-LLM en PPR; cortocircuito failed/pending (0 LLM); gate handoff intacto; details_url/workflow_name aditivos en checks[] y pr-ci-status --json"
branch_name: feat/ppr-ci-gate-details-url
persist_ref: docs/features/ppr-ci-gate-details-url
pbi_ref: AUT-331
document_id: AUT-331
tracker_ref: AUT-331
uuid: a8f3c21e-9d47-4b6a-8e15-2c70f4d91a63
execution_id: "b781e90d-fb29-418f-bff6-fe24a01029da"
refinement_execution_id: "0891ec77-52e4-4c87-a20e-bffc12323942"
norm_ref: features-documentation-pattern
agent: dedalo
phase: diseno-blueprint
version_spec: "1.0.0"
status: blueprint-ready
mayeuta_verdict: ok
laudo: ppr-ci-gate-pre-llm-and-details-url
depends_on: []
tracker_channel: ".SddIA/state/tracker-outbound/AUT-331.jsonl"
baseline_sha: "ef177fb4"
impacts_doc: false
---

# Especificación técnica — ppr-ci-gate-details-url

Entrada: `objectives.md` + `clarify.md` (laudos L-*) + semilla **AUT-331** (refine `0891ec77-…`, verdict `refined`). Esfuerzo **S**. Esta spec cierra D5 de Mayeuta: punto de inserción pre-LLM, envelope de bloqueo temprano, omisión vs `null` de `details_url`/`workflow_name`, y tratamiento `docs-only`.

## 0. Evidencia anclaje (revalidada Dedalo)

| Artefacto | Estado vivo | Implicación forja |
|-----------|-------------|-------------------|
| `run_process` | PPR **no** entra en `executor::handles` (`GENERIC_PROCESSES` = feature/bug-fix/refactorization) | Camino vivo PPR = `residual_runner::run` → `run_generic` |
| `execute_phase_body_residual` | Handler nativo PPR; si `None`, cae a `delegates_are_only_agents` → `invoke_agent_phase` | El pre-check debe correr **antes** de ese invoke |
| `execute_pull_request_review_phase` | Solo Preparación, Triaje documental `docs-only`, Triaje técnico, Handoff | Triaje documental `full`, RBAC, Veredicto y Cosecha son LLM |
| Orden de fases PPR | Preparación → Triaje documental → Triaje técnico → RBAC → Veredicto → Cosecha → Handoff | Primera fase LLM en perfil `full` = **Triaje documental** |
| `qa_profile` `docs-only` | Triaje documental nativo; RBAC/Veredicto/Cosecha skipped; Handoff skipped | **0 LLM de revisión** ya hoy; no añadir gate CI nuevo (**L-DOCS-ONLY**) |
| `accept_pr_apply_hard_fail_short_circuit` | Solo `accept-pr`; PPR **continúa** tras `blocked` | Cortocircuito PPR nuevo, acotado al pre-check CI (**L-HALT**) |
| `handoff_accept_pr` | Único call-site PPR de `assess_for_accept_merge` + `resolve_lab_skip_remote_pr_ci`; gate **después** de `verdict_ok` | Conservar función y skip (**L-KEEP-HANDOFF** / **L-LAB-SKIP**) |
| `assess_remote_pr_ci` | `checks.push` solo `name`/`status`/`conclusion`; ignora `detailsUrl`/`workflowName` | Helper puro de aplanado aditivo (**L-FIELDS** / **L-COMPAT**) |
| `GH_PR_VIEW_JSON_FIELDS` | `state,headRefOid,mergeCommit,statusCheckRollup` | **No** ampliar ni cambiar transporte `gh` (**L-SCOPE**) |
| `pr_ci_status::assessment_json` | `"checks": assessment.checks` | Herencia automática; tests de serialización (**L-F3**) |
| `accept-pr` Fusión Soberana | Mismo assessment; política de merge intacta | Solo consume `checks[]` enriquecidos (**L-ACCEPT**) |
| Baseline DoR | `ef177fb4` (semilla); hueco reconfirmado en árbol vivo | Rama `feat/ppr-ci-gate-details-url` |
| Tracker | **AUT-331** / canal `.SddIA/state/tracker-outbound/AUT-331.jsonl` | Sin `docs/todos/` (**L-TRACKER**) |

## 1. Contexto y decisión

Evaluar CI remoto **antes** del primer agente LLM de `pull-request-review` y exponer `details_url` / `workflow_name` en `checks[]` cuando el rollup los trae.

| Vector | Laudo |
|--------|-------|
| Misión | **L-MISSION** — pre-check pre-LLM + campos aditivos en `checks[]` |
| Inserción | **L-INSERT** — tras Preparación de rama, antes de Triaje documental / cualquier LLM |
| Cortocircuito | **L-PRE-LLM** / **L-HALT** — `failed`/`pending` → 0 LLM; resto de fases skipped |
| Semántica | **L-GATE-SEMANTICS** — misma función y skip que handoff; `blocked` ⇒ 0 LLM |
| Handoff | **L-KEEP-HANDOFF** — `ppr-handoff-accept-pr` intacto en el camino no cortado |
| Espera | **L-NO-WAIT** — pending fail-fast; sin polling |
| Lab | **L-LAB-SKIP** — `lab_skip_remote_pr_ci_gate` / `SDDIA_LAB_SKIP_REMOTE_PR_CI_GATE` |
| docs-only | **L-DOCS-ONLY** — sin pre-check CI nuevo |
| Campos | **L-FIELDS** / **L-OMIT** — copiar solo si vienen; **omitir clave** si ausente |
| Retrocompat | **L-COMPAT** — `name`/`status`/`conclusion` intactos |
| F3 | **L-F3** — `pr-ci-status --json` hereda `assessment.checks` |
| Merge | **L-ACCEPT** — no relajar `accept-pr` |
| Tests | **L-TESTS** — unitarios ambos módulos + 0 LLM |
| Cápsulas | **L-CAPSULE** — `binary_count == crate_count`; stale/missing 0; success true |
| DA-2 | **L-DA2** — 0 rutas absolutas de host |
| Tracker | **L-TRACKER** — AUT-331; sin `docs/todos/` |
| Git | **L-GIT** — solo `skill:git-manager` |

## 2. Arquitectura objetivo

```mermaid
flowchart TB
  PREP["Preparación de rama"] --> GATE{"pre-check CI remoto\nassess_for_accept_merge\n+ resolve_lab_skip_remote_pr_ci"}
  GATE -->|docs-only / merge_already_done / skip_lab / CI verde| DOC["Triaje documental"]
  GATE -->|blocked failed/pending u otra fricción fail-closed| HALT["envelope blocked\n0 LLM; cola skipped"]
  DOC --> TECH["Triaje técnico nativo"]
  TECH --> LLM["RBAC / Veredicto / Cosecha LLM"]
  LLM --> HO["Handoff: gate CI vigente"]
  HALT --> END["delivery_state failed; sin accept-pr"]
  ROLL["statusCheckRollup item"] --> FLAT["flatten_rollup_check\nname/status/conclusion\n+ details_url / workflow_name si presentes"]
  FLAT --> CHK["checks[]"]
  CHK --> F3["pr-ci-status --json"]
  CHK --> HO
```

Reglas de capas:

1. **Motor PPR (`pull_request_review` + `residual_runner`):** pre-check, flag de estado, cortocircuito de cola.
2. **Assessment (`accept_pr_remote_ci`):** aplanado aditivo de `checks[]`; semántica `ci_green`/`blocked`/fricciones **sin cambio**.
3. **QA (`pr_ci_status`):** serializa `assessment.checks`; CLI/flags intactos.
4. **Prohibido:** nueva fase en `process/pull-request-review.md`; polling; REST/SDK; reescribir F3; relajar merge; KM en `docs/todos/`.

## 3. Punto de inserción (**L-INSERT** / AC-1)

El proceso PPR no añade fase YAML (evita drift de `hash_signature` y cobertura EDA). El pre-check es un **peaje de runtime** en `residual_runner::run_generic`, único bucle vivo de PPR:

1. Ejecutar la fase `Preparación de rama` como hoy.
2. **Inmediatamente después**, si `process_name == "pull-request-review"`, invocar `ppr_remote_ci_pre_llm_precheck(repo, inputs, state)`.
3. Recién entonces entrar en `Triaje documental` (primera fase que, en perfil `full`, invoca LLM).

Así AC-1 queda anclado: `assess_for_accept_merge` (respetando `resolve_lab_skip_remote_pr_ci`) corre **antes** de cualquier `invoke_agent_phase` de revisión.

`resolve_lab_skip_remote_pr_ci` permanece en `pull_request_review.rs` (hoy privado). Elevar a `pub(crate)` para que handoff y pre-check compartan la misma función.

### 3.1 Cuándo **no** se evalúa el pre-check

| Condición | Motivo |
|-----------|--------|
| `merge_already_done` | PPR ya es no-op |
| `qa_profile == docs-only` | **L-DOCS-ONLY**: 0 LLM de revisión y handoff ya skipped; no crear gate CI nuevo |
| `resolve_lab_skip_remote_pr_ci == true` | Assessment skip_lab → `blocked=false`; se registra peaje y **sigue** el LLM |

### 3.2 Resolución de rama / URL

Misma cascada que handoff: `pr_url` / `remote_pr_url` en inputs/state; si no, `resolve_pr_branch` (`pr_branch` o `branch_name`). El assessment es `assess_for_accept_merge(repo, inputs, state, branch, skip_lab)`.

## 4. Semántica del assessment en el pre-check (**L-GATE-SEMANTICS** / **L-PRE-LLM** / **L-NO-WAIT**)

| Resultado | LLM de revisión | Cola PPR |
|-----------|-----------------|----------|
| `skip_lab` → unblocked | sí (continúa) | normal |
| `ci_green` / `blocked=false` | sí | normal; handoff **vuelve a evaluar** el gate |
| `friction_id` ∈ {`remote_ci_checks_failed`, `remote_ci_checks_pending`} | **0** | **L-HALT** |
| Otro `blocked=true` (`remote_pr_unresolvable`, `remote_ci_no_checks`, `remote_ci_empty_rollup`, `remote_ci_gh_view_failed`) | **0** (fail-closed ya vigente) | **L-HALT** |
| `Err(...)` de assessment | **0** | **L-HALT**; `block_reason` = error |

Pending **no** se espera ni se reintenta (**L-NO-WAIT**).

## 5. Envelope de bloqueo temprano y cortocircuito (**L-HALT** / AC-2)

Hoy un `blocked` en PPR **no** detiene el bucle (`accept_pr_should_short_circuit` es solo `accept-pr`). Sin corte de cola, RBAC/Veredicto/Cosecha seguirían invocando LLM. Dedalo fija:

### 5.1 Estado

Tras pre-check blocked, `state` recibe:

- `ppr_remote_ci_precheck_blocked: true`
- `friction_id`
- `remote_ci_checks` (array ya enriquecido)
- `remote_pr_url` si hay
- `accept_pr_handoff: false`
- `accept_pr_handoff_status: "blocked"`
- `verdict: "rechazado"`
- `delivery_state: "failed"` (o el agregador terminal equivalente al ver `blocked` sin `fail_soft`)

### 5.2 Report sintético (no es fase YAML)

```json
{
  "phase_name": "Pre-check CI remoto",
  "status": "blocked",
  "handler": "ppr-remote-ci-pre-llm",
  "friction_id": "remote_ci_checks_failed",
  "remote_ci_checks": [],
  "remote_pr_url": "https://github.com/org/repo/pull/N",
  "llm_invoked": false,
  "accept_pr_handoff": false,
  "accept_pr_handoff_status": "blocked"
}
```

DA-2: URLs `https://github.com/…` permitidas; **prohibido** path absoluto de host.

### 5.3 Cola skipped

Tras el report blocked, materializar el resto de fases PPR como `skipped` con `reason: "remote_ci_precheck_blocked"` (espejo de `materialize_skipped_tail` de AUT-150, helper **PPR-específico** `ppr_apply_remote_ci_precheck_halt`). **No** reutilizar el short-circuit de `accept-pr` cambiando su predicado.

Efecto AC-2: Triaje documental, RBAC, Veredicto y Cosecha **no** llaman `invoke_agent_phase`. Contador de invocaciones LLM de revisión = **0**.

Handoff **no** corre en este corte (cola skipped). El código de `handoff_accept_pr` **no se elimina ni se relaja** (**L-KEEP-HANDOFF**): en CI verde / skip_lab el handoff sigue gateando igual que hoy, porque el CI remoto puede pasar de verde a rojo durante la revisión.

Lifecycle: al bloquear, invocar `apply_review_ci_fail_soft` como hace el handoff cuando no hay merge (fail-soft; no inventar `consumed`).

## 6. Contrato `checks[]` (**L-FIELDS** / **L-OMIT** / **L-COMPAT** / AC-4)

### 6.1 Aplanado

Extraer helper puro (nombre orientativo `flatten_rollup_check(item) -> Value`):

```text
name        = item.name || item.context || "check"
status      = upper(item.status || "")
conclusion  = upper(item.conclusion || "")
base        = { name, status, conclusion }
si detailsUrl es string no vacío  → base.details_url   = trim(detailsUrl)
si workflowName es string no vacío → base.workflow_name = trim(workflowName)
si falta / null / vacío            → **omitir la clave** (no emitir null)
```

**L-OMIT (cierra D5):** omisión, no `null`. Así los consumidores que solo leen `name`/`status`/`conclusion` no ven claves nuevas vacías; AC-4 se cumple cuando el rollup **trae** el campo.

**No** copiar `targetUrl` de StatusContext como `details_url` (no inventar; **L-FIELDS**).

La detección pending/failed **sigue** usando `status`/`conclusion` del ítem crudo; no depende de las claves nuevas.

### 6.2 JSON F3

`assessment_json` ya emite `"checks": assessment.checks`. Cero cambios de CLI. Test: fixture con `details_url`/`workflow_name` serializa esas claves bajo `pr_ci.checks[]`; claves previas presentes; `!json_has_absolute_host_paths`.

## 7. Tratamiento `docs-only` (**L-DOCS-ONLY**)

Perfil `docs-only`:

- Triaje documental nativo; RBAC / Veredicto / Cosecha skipped; Handoff skipped.
- **No** ejecutar `ppr_remote_ci_pre_llm_precheck`.
- No alterar skips vigentes de `qa_profile`.

El ahorro de tokens del PBI aplica al perfil que hoy gasta LLM con CI rojo/pendiente (`full` / default).

## 8. Criterios de aceptación (trazabilidad + oráculos Ola 0)

> **KZ-PRM-01:** cada AC tiene oráculo mecánico. Ola 0 captura `oracle-red.log` **antes** de cambios productivos. Prohibido `grep` manual como único cierre.

| ID | Criterio | Oráculo mecánico ejecutable (Ola 0) |
|----|----------|-------------------------------------|
| **AC-1** | PPR evalúa `assess_for_accept_merge` (con `resolve_lab_skip_remote_pr_ci`) antes del LLM de revisión | `cargo test -p execute-process --lib aut331_precheck_` — `aut331_precheck_respects_lab_skip` + peaje post-prep; si blocked no se alcanza `invoke_agent_phase` |
| **AC-2** | `remote_ci_checks_failed` o `remote_ci_checks_pending` → 0 invocaciones LLM de revisión | `cargo test -p execute-process --lib aut331_pre_llm_zero_invocations_on_failed` y `..._on_pending` — `llm_invoked == false` / cola skipped |
| **AC-3** | Gate vigente en `ppr-handoff-accept-pr` se conserva | `cargo test -p execute-process --lib aut331_handoff_still_calls_assess_for_accept_merge` — el cuerpo de `handoff_accept_pr` sigue llamando al assessment cuando `verdict_ok` |
| **AC-4** | `checks[]` y `pr-ci-status --json` preservan `details_url`/`workflow_name` si el rollup los trae; `name`/`status`/`conclusion` intactos | `cargo test -p execute-process --lib aut331_flatten_copies_details_url_and_workflow_name` + `cargo test -p sddia-qa --lib aut331_pr_ci_status_inherits_details_url` |
| **AC-5** | Unitarios assessment (preservación + 0 roturas) y PPR (cortocircuito) | filtros `aut331_` + regresión `aut146_`/`aut284_`/`aut314_`/`aut292_` |
| **AC-6** | Suite crates + KA-TOR-01 sin conteo mágico | `cargo test -p execute-process -p sddia-qa`; `sddia-qa verify-compiled-capsules --json` → `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` |

### 8.1 Oráculos unitarios (prefijo `aut331_`)

| Test | Expectativa |
|------|-------------|
| `aut331_flatten_copies_details_url_and_workflow_name` | fixture con ambos → claves snake_case presentes |
| `aut331_flatten_omits_absent_details_url` | sin `detailsUrl` → clave **ausente** (no `null`); `name`/`status`/`conclusion` presentes |
| `aut331_flatten_omits_blank_workflow_name` | `workflowName: ""` → clave ausente |
| `aut331_existing_pending_failed_semantics_unchanged` | pending/failed siguen mismas fricciones |
| `aut331_precheck_respects_lab_skip` | skip_lab → no bloquea; no marca `ppr_remote_ci_precheck_blocked` |
| `aut331_precheck_docs_only_skipped` | docs-only → pre-check no corre |
| `aut331_pre_llm_zero_invocations_on_failed` | failed → 0 LLM; halt |
| `aut331_pre_llm_zero_invocations_on_pending` | pending → 0 LLM; halt |
| `aut331_handoff_still_calls_assess_for_accept_merge` | handoff conserva call-site |
| `aut331_pr_ci_status_inherits_details_url` | JSON F3 incluye campos en `checks[]` |
| `aut331_checks_no_absolute_host_paths` | DA-2 |

Ola 0: añadir estos tests **primero**; la corrida en rojo se vuelca a `docs/features/ppr-ci-gate-details-url/oracle-red.log`. Ola 1 (producto) solo después.

## 9. Touchpoints (mapa de forja)

| Path | Rol |
|------|-----|
| `SddIA/engine/execute-process/src/engine/accept_pr_remote_ci.rs` | `flatten_rollup_check` + tests `aut331_*` |
| `SddIA/engine/execute-process/src/engine/pull_request_review.rs` | `pub(crate) resolve_lab_skip_remote_pr_ci`; `ppr_remote_ci_pre_llm_precheck`; tests cortocircuito; handoff intacto |
| `SddIA/engine/execute-process/src/engine/residual_runner.rs` | peaje post-Preparación; halt de cola PPR |
| `SddIA/tools/sddia-qa/src/pr_ci_status.rs` | tests herencia `checks[]`; **sin** cambio de CLI |
| `docs/features/ppr-ci-gate-details-url/{spec,plan,implementation,execution,validacion,oracle-red.log}` | Blueprint + forja + validación |

**Fuera de touchpoints:** `process/pull-request-review.md` phases[]; flags CLI F3; transporte `gh`; política merge `accept-pr`; `docs/todos/`; `executor.rs` (PPR no pasa por ahí).

## 10. Fuera de alcance

- Sustituir el gate de handoff PPR o el de Fusión Soberana.
- Polling hasta CI verde.
- Reescribir F3, flags CLI o cliente `gh`.
- Cambiar `ci_green` / `blocked` más allá del pre-check y campos aditivos.
- Gate CI nuevo en perfil `docs-only`.
- Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos.

## 11. Impacto en Documentación

`impacts_doc: false`. No se muta README ni el array `phases` del proceso PPR. La cascada documental vive bajo `persist_ref`.

## 12. Remisiones

| Ítem | Destino |
|------|---------|
| Clarificaciones | `clarify.md` (L-*) |
| Objetivos | `objectives.md` (O-AUT-331, O1–O6, AC-1…6) |
| Semilla | `.SddIA/workspaces/refine-item/0891ec77-52e4-4c87-a20e-bffc12323942/item.refined.md` |
| Tracker | **AUT-331** → `.SddIA/state/tracker-outbound/AUT-331.jsonl` |
| Proceso PPR | `SddIA/library/codexes/codex-software-engineering/process/pull-request-review.md` |
| SSOT código | `accept_pr_remote_ci.rs`, `pull_request_review.rs`, `residual_runner.rs`, `pr_ci_status.rs` |
| Relacionado | AUT-146 (gate CI), AUT-314 (state/OIDs), AUT-150 (patrón halt de cola) |
| Norma | `features-documentation-pattern` |
