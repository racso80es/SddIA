---
feature_name: ppr-ci-gate-details-url
created: "2026-12-22"
updated: "2026-12-22"
process: feature
branch_name: feat/ppr-ci-gate-details-url
persist_ref: docs/features/ppr-ci-gate-details-url
pbi_ref: AUT-331
document_id: AUT-331
tracker_ref: AUT-331
uuid: a8f3c21e-9d47-4b6a-8e15-2c70f4d91a63
execution_id: "b781e90d-fb29-418f-bff6-fe24a01029da"
refinement_execution_id: "0891ec77-52e4-4c87-a20e-bffc12323942"
norm_ref: features-documentation-pattern
agent_planificador: dedalo
target_executor: tekton
phase: diseno-blueprint
status: blueprint-ready
phases:
  - id: T0-ola0-red-oracles
    status: done
    intent: Baseline hermético + tests aut331_* en rojo → oracle-red.log antes de producto
  - id: T1-checks-details-url
    status: done
    intent: flatten_rollup_check aditivo details_url/workflow_name; tests engine
  - id: T2-ppr-pre-llm-gate
    status: done
    intent: Pre-check post-prep + halt 0 LLM; handoff intacto; docs-only skip
  - id: T3-f3-inherit-and-verify
    status: done
    intent: Tests F3 herencia + suite AC-1…6 + KA-TOR-01 + docs forja
rbac_ok: true
scope: "Pre-check CI remoto pre-LLM en PPR; campos aditivos checks[]; sin nueva fase YAML ni redesign F3"
tracker_channel: ".SddIA/state/tracker-outbound/AUT-331.jsonl"
baseline_sha: "ef177fb4"
---

# Plan / Blueprint — ppr-ci-gate-details-url

Blueprint ejecutable para **Tekton**. Entrada: `objectives.md`, `clarify.md` (L-*), `spec.md` v1.0.0 (**AUT-331**). Esfuerzo **S**.

`target_executor_rbac.allowed_policies` esperadas: `filesystem-ops`, `source-control`, `quality-assurance` (y `system-operations` si el host lo exige para shell).

## Viabilidad RBAC

| Cápsula | ¿Permitida? |
|---------|-------------|
| `skill:filesystem-manager` | sí |
| `skill:shell-executor` | sí (`cargo test/clippy/build` selectivo) |
| `skill:git-manager` | sí — **única** vía Git (**L-GIT**) |
| `action:execute-process` → seal-capsules | sí — post-forja (**L-CAPSULE**) |
| entity-manager mutando genoma de proceso PPR | **no** — 0 cambio de `phases[]` |

**Prohibido:** nueva fase en `pull-request-review.md`; polling CI; REST/SDK GitHub; quitar gate de `handoff_accept_pr`; relajar merge `accept-pr`; emitir `details_url: null` cuando el rollup no trae el campo; gate CI nuevo en `docs-only`; TODOs bajo `docs/todos/`; rutas absolutas host en JSON; `--workspace` en `release`; número mágico de binarios.

---

## Fases declarativas

```yaml
phases:
  - name: "T0 Ola 0 oráculos en rojo"
    intent: "Baseline hermético; tests aut331_* fallan hoy; capturar oracle-red.log."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor", "skill:git-manager"]
  - name: "T1 checks details_url"
    intent: "flatten_rollup_check; omitir claves ausentes; tests engine aut331_flatten_*."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T2 PPR pre-LLM gate"
    intent: "Pre-check post-Preparación; halt 0 LLM; skip_lab y docs-only; handoff intacto."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T3 F3 inherit + verify AC"
    intent: "pr-ci-status hereda checks[]; suite; seal; KA-TOR-01; docs forja."
    delegates_to: ["skill:shell-executor", "skill:filesystem-manager", "skill:git-manager", "action:execute-process"]
```

---

## T0 — Ola 0 (**KZ-PRM-01** / AC-1…AC-5 en rojo)

| # | Entregable | Detalle |
|---|------------|---------|
| T0.1 | Baseline hermético | En `execution.md`: porcelain; raíz sin `.events`/`orchestration`/`telemetry`/`_lab`; `systemctl --user list-units 'sddia-*'`; tests con `env -u SDDIA_EVENT_STORE -u SDDIA_EXECUTE_PROCESS_BIN` |
| T0.2 | Tests primero | Añadir `aut331_*` de `spec.md` §8.1 **sin** implementar producto |
| T0.3 | Captura rojo | `cargo test -p execute-process --lib aut331_` y `-p sddia-qa --lib aut331_` → volcar fallo a `docs/features/ppr-ci-gate-details-url/oracle-red.log` |
| T0.4 | Prohibido | Cualquier cambio productivo de aplanado/pre-check **antes** de T0.3 |

**Commit** (`git-manager`): `test(engine): red oracles for ppr ci pre-llm gate`.

---

## T1 — Campos aditivos en `checks[]` (**AC-4** / **AC-5** / **L-FIELDS** / **L-OMIT** / **L-COMPAT**)

| # | Entregable | Detalle |
|---|------------|---------|
| T1.1 | Helper | `flatten_rollup_check` en `accept_pr_remote_ci.rs` según `spec.md` §6.1 |
| T1.2 | Bucle rollup | Sustituir `checks.push` de tres campos; pending/failed **sin** cambiar fricciones |
| T1.3 | Omisión | Clave ausente si no hay `detailsUrl`/`workflowName` no vacío; **no** `null` |
| T1.4 | Tests `--lib` | `aut331_flatten_*` + regresión `aut314_*` / skip_lab / pending |

**Commit:** `feat(engine): preserve details_url and workflow_name in remote ci checks`.

---

## T2 — Pre-check pre-LLM (**AC-1** / **AC-2** / **AC-3** / **L-INSERT** / **L-HALT** / **L-KEEP-HANDOFF** / **L-LAB-SKIP** / **L-DOCS-ONLY**)

| # | Entregable | Detalle |
|---|------------|---------|
| T2.1 | Skip compartido | `resolve_lab_skip_remote_pr_ci` → `pub(crate)`; handoff sigue usándola |
| T2.2 | Helper pre-check | `ppr_remote_ci_pre_llm_precheck` en `pull_request_review.rs`: docs-only / merge_already_done → no-op; si no, `assess_for_accept_merge` |
| T2.3 | Inserción | `residual_runner::run_generic`: tras fase `Preparación de rama`, antes de Triaje documental |
| T2.4 | Envelope | Report `handler: ppr-remote-ci-pre-llm`, `status: blocked`, `llm_invoked: false`, `friction_id`, `remote_ci_checks` |
| T2.5 | Halt cola | `ppr_apply_remote_ci_precheck_halt` → fases restantes `skipped` / `remote_ci_precheck_blocked`; **no** alterar predicado AUT-150 de `accept-pr` |
| T2.6 | Handoff | **Cero** cambios de semántica en `handoff_accept_pr` (sigue assessment si `verdict_ok`) |
| T2.7 | Tests `--lib` | 0 LLM en failed/pending; skip_lab no bloquea; docs-only no pre-check; handoff conserva call-site |

**Commit:** `feat(engine): fail-fast remote ci before ppr review llm`.

---

## T3 — Herencia F3 + verificación AC + cápsulas (**AC-4** / **AC-6** / **L-F3** / **L-CAPSULE** / **L-DA2**)

| # | Hecho | Verificación |
|---|--------|----------------|
| T3.1 | Tests QA | `aut331_pr_ci_status_inherits_details_url`; `aut331_checks_no_absolute_host_paths`; regresión `aut314_*` / `aut292_*` |
| T3.2 | Congelar + `--lib` | clippy + `cargo test -p execute-process -p sddia-qa` **antes** de `release` `-p` |
| T3.3 | Release selectivo | `CARGO_TARGET_DIR=SddIA/target cargo build --release --manifest-path SddIA/Cargo.toml -p execute-process -p sddia-qa`; **PROHIBIDO `--workspace`** |
| T3.4 | Seal pre-suite | `execute-process --seal-capsules --inputs '<JSON inline>'` (`write_genome: false`, `write_witness: true`; **nunca** ruta de fichero) |
| T3.5 | KA-TOR-01 | `SDDIA_ALLOW_STALE_RUNTIME=0 sddia-qa verify-compiled-capsules --json` — `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` (**sin** número mágico) |
| T3.6 | `--lib` final + DCC | Pasada post-sellado + `bash SddIA/scripts/qa/run-dcc-pre-pr-validation-suite.sh` → log bajo `persist_ref` |
| T3.7 | Docs | `implementation.md`, `execution.md` (sin literales prohibidos de cierre) y mapa para Argos `AC-n: APTO` |

**Commit(s):** cierre verificación / docs vía `skill:git-manager`.

---

## Orden de ejecución Tekton

```text
T0 → T1 → T2 → T3
```

1. **T0** oráculos en rojo + `oracle-red.log` (obligatorio antes de producto).
2. **T1** aplanado `checks[]` (desbloquea AC-4 y herencia F3).
3. **T2** pre-check PPR (depende del assessment existente; se beneficia de checks enriquecidos).
4. **T3** tests QA + suite + seal + KA-TOR-01 + DCC + docs.

### Secuencia de build obligatoria (T3 — sin `--workspace`)

1. **Congelar y validar debug:** clippy + `--lib` en paquetes tocados (`file_name.len() <= 128` B).
2. **Detectar stale:** `SDDIA_ALLOW_STALE_RUNTIME=0 SddIA/target/release/sddia-qa verify-compiled-capsules --json`.
3. **Release solo `-p` afectados** — PROHIBIDO `--workspace`.
4. **Resellar** con JSON inline (`write_genome: false`, `write_witness: true`).
5. **KA-TOR-01** — igualdad binarios/crates; stale/missing 0; success true.
6. **`--lib` post-seal + DCC** — evidencia bajo `docs/features/ppr-ci-gate-details-url/`.
7. **Coherencia:** `execution.md` sin literales prohibidos; validación `AC-1: APTO` … `AC-6: APTO`.

No materializar KM en `docs/todos/`. No adelantar polling, REST ni nueva fase YAML.

## Criterios de salida del blueprint

- AC-1…AC-6 según `spec.md` / `objectives.md`, cada uno con oráculo Ola 0.
- D5 cerrado: inserción post-prep; envelope `ppr-remote-ci-pre-llm`; omisión de claves ausentes; docs-only sin pre-check.
- Laudos L-MISSION, L-INSERT, L-PRE-LLM, L-HALT, L-GATE-SEMANTICS, L-KEEP-HANDOFF, L-NO-WAIT, L-LAB-SKIP, L-DOCS-ONLY, L-FIELDS, L-OMIT, L-COMPAT, L-F3, L-ACCEPT, L-TESTS, L-CAPSULE, L-DA2, L-TRACKER, L-GIT respetados.
- Sin Kaizen TODOs desde Tekton.
- Tracker: **AUT-331**.

## Riesgos y mitigaciones

| Riesgo | Mitigación |
|--------|------------|
| PPR no corta la cola tras `blocked` | Halt PPR-específico post pre-check (**L-HALT**); no reutilizar predicado `accept-pr` |
| Primera LLM es Triaje documental, no RBAC | Peaje **después** de Preparación, **antes** de Triaje documental (**L-INSERT**) |
| docs-only adquiriría un gate CI nuevo | **L-DOCS-ONLY**: pre-check no-op |
| Quitar el assessment del handoff | **L-KEEP-HANDOFF**; CI puede enrojecer durante la revisión |
| Inventar `details_url` desde `targetUrl` | Solo `detailsUrl` / `workflowName` (**L-FIELDS**) |
| Emitir `null` y romper consumidores estrictos | **L-OMIT** |
| Lab CI skip roto | Misma `resolve_lab_skip_remote_pr_ci` (**L-LAB-SKIP**) |
| DA-2 en `details_url` | URLs GitHub OK; assert `json_has_absolute_host_paths` |
| Capsule count al tocar engine/qa | Invariante igualdad; sin número mágico (**L-CAPSULE**) |
| Mutar `phases[]` del proceso | Peaje runtime; 0 entity-manager |
| Producto antes de oráculo rojo | T0 obligatorio (**KZ-PRM-01**) |
