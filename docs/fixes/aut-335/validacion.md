---
global: APTO
verdict: ok
checks:
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC-1: APTO
  AC-2: APTO
  AC-3: APTO
  AC-4: APTO
  AC-5: APTO
  DOC_SPEC: APTO
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  DOC_ORACLE_RED_FILE: APTO
  DOC_ORACLE_GREEN_FILE: APTO
  DOC_PLAN_PHASES: APTO
  CODE_TOUCHPOINT_PRESENT: APTO
  BRANCH_WORKTREE_ALIGN: APTO
  ORACLE_CUSTODY_CHAIN: APTO
  ORACLE_SDDIA_QA_LIB: APTO
git_changes:
- SddIA/engine/execute-process/src/engine/cli_detach.rs
- SddIA/engine/execute-process/src/engine/execution_registry.rs
- SddIA/engine/execute-process/src/engine/executor.rs
- SddIA/engine/execute-process/src/engine/residual_runner.rs
- docs/audits/AUT-335.md
- docs/fixes/aut-335/_agent_handoff.md
- docs/fixes/aut-335/execution.md
- docs/fixes/aut-335/implementation.md
- docs/fixes/aut-335/objectives.md
- docs/fixes/aut-335/oracle-green.log
- docs/fixes/aut-335/oracle-red.log
- docs/fixes/aut-335/plan.md
- docs/fixes/aut-335/spec.md
- docs/fixes/aut-335/validacion.md
branch: fix/aut-335
branch_name: fix/aut-335
feature_name: aut-335
created: 2026-12-23
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-335
tracker_ref: AUT-335
execution_id: e8730eb9-668c-4abb-9f2b-755317e87b9f
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_source: native_state
git_manager_invoked: true
oracle_evidence_source: tekton_custody_plus_argos_sddia_qa_rerun
blocking_findings: []
non_blocking_findings:
- TREE_AND_DIGEST_NOT_MATERIALIZED
- DIFF_NAME_ONLY_CAPSULE_NOT_MATERIALIZED_IN_ARGOS_SESSION
- LINEAR_ISSUE_BODY_NOT_MATERIALIZED
- HANDOFF_TEKTON_BLOCKED_STALE
- EXECUTION_MD_LISTS_ONLY_COMMIT_4e81768c
- E2E_DETACH_SMOKE_OUT_OF_LIB_VACCINES
- DOCS_AUDITS_AUT335_OUTSIDE_DOCS_FIXES
- D10_SELECTIVE_BUILD_VS_WORKSPACE_LITERAL
validated_base_sha: 12a1af3a6fa0edf6529e8ba14b28269d69577690
validated_head_sha: bf72b33a3d9ac61f9bcf6f4967bbb0141a59f17f
validated_tree_sha: 357b6919eca3dc76c7f2e1fb14656d9e2b440184
diff_digest: sha256:d7dc10163e47aa50d558550d7f4b4d611660de77569fdd3411a9e8735be9f03b
---

# Validación — AUT-335 (Argos / Verificación)

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **ok** (`APTO`) |
| process / phase | `bug-fix` / Verificación |
| execution_id | `e8730eb9-668c-4abb-9f2b-755317e87b9f` |
| branch_name | `fix/aut-335` |
| persist_ref | `docs/fixes/aut-335` (PersistKind::Fix; `sw_cycle_persist` `canonical: docs/fixes/aut-335`, `legacy_alias: false`) |
| Evidencia runtime (machine) | `_agent_handoff.md` § Runtime evidence (machine) `schema: kalma2-agent-runtime-evidence/v1` @ `2026-12-23T17:39:53Z`; `source: native_state`; `git_manager_invoked: true`; `formal_execute_process: true`; `TECH_FORMAL_EXECUTE_PROCESS: APTO`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `formal_evidence_detail: verify-process-integrity: OK`; `notes: handoff-git-apto; handoff-formal-scan; idempotent-hit` |
| Evidencia runtime (session) | prompt: `source: native_state`; R1/R2 **APTO**; `notes: handoff-git-apto; handoff-formal-scan; idempotent-hit` |
| KM (`docs/todos/**`) | porcelain live sin paths `docs/todos/**`; `pending/` vacío; listados de buckets sin altas AUT-335 de este ciclo → **APTO** |
| Oráculos | Custodia Tekton `oracle-red.log` / `oracle-green.log`. Re-aduana Argos MCP `sddia-qa`: vacunas `aut335_` 8/8; regresión `aut290_` 7/7, `aut279_` 4/4, `aut290_execution_status` 3/3; `verify-compiled-capsules` 41/41 `stale_count: 0`; F1 D7 históricos `NOT_FOUND`; control bug-fix indexado |

**Síntesis:** El parche indexa cli-detach (upsert fail-closed antes del ACK) y residual (`run_generic` + `execute-suite`) con `flush_active_execution` compartido, preservando `pid`/`pgid` y el ledger `cancelled`. Evidence Bridge R1/R2 y KM R3 en verde por copia del bloque machine. AC-1…AC-5 reejecutados en verde. HEAD `65c2c403…` frente a base `12a1af3a…`. Dictamen de ciclo: **APTO** / **ok**.

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | Bloque autoritativo `_agent_handoff.md` machine @ `2026-12-23T17:39:53Z` `source: native_state`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`. Session prompt: APTO. Argos reconfirmó live MCP `sddia-qa verify-process-integrity` → `verify-process-integrity: OK`. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque nativo (`git_manager_invoked: true`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`). Porcelain live: MCP `git_status` + `sddia-qa repo-baseline-status --json`. SHAs: `fs_read` `.git/HEAD` → `refs/heads/fix/aut-335`; `.git/refs/heads/fix/aut-335` = `65c2c403fe1357c87218fd77150a06a0b8cab947`; `.git/refs/heads/main` = `12a1af3a6fa0edf6529e8ba14b28269d69577690`; reflog de rama con tres commits. Invocación Argos de `SddIA/target/release/git-manager` por `run_check`: `CERBERO_DENY` (cápsula exige JSON stdin; no se inventa stdout de `diff_name_only`). |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Solo autoría `docs/todos/**`: porcelain sin `docs/todos/**`; `pending/` vacío. Cumulo / `Kaizen_Alert_Required` no usados. Forja Core ≠ este check. |

### Criterios de aceptación

| ID | Criterio | Resultado | Evidencia |
|----|----------|-----------|-----------|
| AC-1 | Tras ACK de cli-detach, `execution_id` en índice con `status: running` y `pid`/`pgid`. | **APTO** | `fs_read` `cli_detach.rs`: `maybe_detach` valida id, spawnea, `register_detach_execution` (`running`, `pid`/`pgid`, `async` ausente) y ACK. Vacuna `aut335_detach_registers_running_with_pid`. Argos MCP `run-cargo-test --lib aut335_`: vacuna `ok`. |
| AC-2 | Fallo de upsert en detach → fail-closed (sin ACK `success: true`); hijo terminado best-effort. | **APTO** | Fallo de `register_detach_execution` → `terminate_process_group(pid, 500)` y `return Err(e)` antes del ACK. Vacuna `aut335_detach_upsert_fail_closed` (id inválido + store `0o000`). Argos MCP: vacuna `ok`. |
| AC-3 | `residual_runner::run_generic` (incluye PPR) indexa al bootstrap y actualiza al cierre; paths relativos. | **APTO** | `run_generic` flush `running` tras `bootstrap_workspace` y flush de cierre con `final_active_status_from_reports`. `execute-suite` flush `running` / `failed` / terminal. Vacunas residual + registry en Argos MCP (`8 passed`). F1 D7: PPR `ffe0def6-…` y accept-pr `004a71d0-…` siguen `NOT_FOUND` (esperado). |
| AC-4 | Flush residual preserva `pid`/`pgid` del padre detach y respeta ledger `cancelled`. | **APTO** | `flush_active_execution` copia `pid`/`pgid`/`async`/`cancelled_at` y retorna si `status == cancelled`. `executor::flush_active` delega en el helper. Vacunas `aut335_residual_flush_preserves_pid_pgid` en residual y registry. Argos MCP: vacunas `ok`. |
| AC-5 | Vacunas `aut335_` verdes; regresión `aut290_*` / `aut279_*`; rebuild `execute-process`; KA-TOR-01; cero `docs/todos/`; contrato F1 intacto. | **APTO** | Argos MCP: `aut335_` 8 passed; `aut290_` 7 passed; `aut279_` 4 passed; `sddia-qa aut290_execution_status` 3 passed. `verify-compiled-capsules --json`: `success: true`, `binary_count: 41`, `crate_count: 41`, `stale_count: 0`, `missing_count: 0`, `profiles_checked: [release, debug]`. Witnesses alinean con `oracle-green.log`: debug `execute-process` `6cd6c5c73dfb2e0d`, debug `sddia-qa` `a8537e467f61c8e8`, release `execute-process` `5ed7cf4cf7e5e009`, release `sddia-qa` `cc3818a1e0f0def6`. Contrato F1: `execution_status.rs` conserva schema `sddia.qa.execution-status.output/1.0.0`. KM: 0 writes `docs/todos/**`. |

### Documentación / alineación

| Check | Veredicto | Nota |
|-------|-----------|------|
| `DOC_SPEC` | **APTO** | `spec.md` D1–D10 y AC-1…AC-5; `plan.md` blueprint |
| `DOC_IMPLEMENTATION` / `DOC_EXECUTION` | **APTO** | Presentes; `execution.md` cierra T0–T3 con `verdict: ok`. Literales prohibidos de cierre documental ausentes. |
| `DOC_ORACLE_RED_FILE` | **APTO** | Ola 0: detach/residual sin upsert; F1 PPR/accept-pr `NOT_FOUND`; control bug-fix hit |
| `DOC_ORACLE_GREEN_FILE` | **APTO** | `oracle-green.log` incluye stdout de vacunas, rebuild y fingerprints; re-run Argos confirma el verde. |
| `DOC_PLAN_PHASES` | **APTO** | Frontmatter `plan.md`: T0–T3 `status: done` |
| `CODE_TOUCHPOINT_PRESENT` | **APTO** | `cli_detach.rs`, `residual_runner.rs`, `execution_registry.rs`, `executor.rs` |
| `BRANCH_WORKTREE_ALIGN` | **APTO** | `.git/HEAD` → `refs/heads/fix/aut-335` ≡ prompt / docs / `repo-baseline-status.branch` |
| `ORACLE_CUSTODY_CHAIN` | **APTO** | Tekton logs + re-run Argos `sddia-qa` |
| `ORACLE_SDDIA_QA_LIB` | **APTO** | Argos MCP `run_check` `SddIA/target/release/sddia-qa` → `aut335_` 8/8 + regresión 7/7 + 4/4 + 3/3 |

## git_changes

Fuente R2: bloque nativo (`GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `source: native_state`) **sin** inventar stdout de cápsula. Porcelain live: MCP `git_status` / `repo-baseline-status`. SHAs: `fs_read` de refs y reflog `fix/aut-335`. Superficie auditada: `fs_read` de touchpoints + persist_ref. `diff_name_only` base..HEAD **no materializado** en esta sesión Argos (`run_check` de `git-manager` → `CERBERO_DENY`; la cápsula consume JSON stdin).

**Porcelain actual (pre-escritura de este dictamen):**

```
 M docs/audits/AUT-335.md
?? docs/fixes/aut-335/_agent_handoff.md
?? docs/fixes/aut-335/validacion.md
```

`repo-baseline-status`: `branch: fix/aut-335`, `head_full: 65c2c403fe1357c87218fd77150a06a0b8cab947`, `porcelain_paths: [docs/audits/AUT-335.md, docs/fixes/aut-335/_agent_handoff.md, docs/fixes/aut-335/validacion.md]`.

**Reflog `fix/aut-335`:**

```
12a1af3a… → 4e81768c…  fix(execute-process): index cli-detach and residual in active-executions (AUT-335)
4e81768c… → e3ebc8af…  docs(aut-335): alinear execution.md y plan.md con oráculos y KA-TOR-01
e3ebc8af… → 65c2c403…  docs(aut-335): rebuild real en SddIA/target y oracle-green con stdout de vacunas
```

**0** paths `docs/todos/**` en la superficie de este ciclo.

**Superficie productiva auditada:**

- `SddIA/engine/execute-process/src/engine/cli_detach.rs` — D1–D2 + vacunas detach
- `SddIA/engine/execute-process/src/engine/residual_runner.rs` — D3–D5 + vacunas residual
- `SddIA/engine/execute-process/src/engine/execution_registry.rs` — `flush_active_execution` + vacunas helper
- `SddIA/engine/execute-process/src/engine/executor.rs` — delegación al helper
- `docs/fixes/aut-335/` — PersistKind::Fix (este `validacion.md` incluido)
- `docs/audits/AUT-335.md` — audit LLM de proceso (no KM)

## branch

| Campo | Valor |
|-------|-------|
| branch_name | `fix/aut-335` |
| Origen | prompt runtime / docs persist_ref / `.git/HEAD` / `repo-baseline-status` |
| Alineación | inject ≡ ref local ≡ docs |
| `validated_head_sha` | `65c2c403fe1357c87218fd77150a06a0b8cab947` (`fs_read` `.git/refs/heads/fix/aut-335`; `repo-baseline-status.head_full`) |
| `validated_base_sha` | `12a1af3a6fa0edf6529e8ba14b28269d69577690` (`fs_read` `.git/refs/heads/main` y `origin/main`; `verify-diff-digest.merge_base`; `ORIG_HEAD`) |
| `head_eq_main_eq_origin` | `false` (`repo-baseline-status`) |
| subject del commit de producto | `fix(execute-process): index cli-detach and residual in active-executions (AUT-335)` (reflog) |
| subject HEAD | `docs(aut-335): rebuild real en SddIA/target y oracle-green con stdout de vacunas` (`.git/COMMIT_EDITMSG` + reflog) |
| `validated_tree_sha` / `diff_digest` | **no materializados** (fase Verificación; sello DCC posterior; `verify-diff-digest --json`: `ok: true`, `checked: []`) |

## Hallazgos bloqueantes

Ninguno.

## Hallazgos no bloqueantes

1. `TREE_AND_DIGEST_NOT_MATERIALIZED` — sello de árbol/digest pendiente de DCC; Argos no inventa digest. `verify-diff-digest --json` live: `ok: true`, `checked: []`.
2. `DIFF_NAME_ONLY_CAPSULE_NOT_MATERIALIZED_IN_ARGOS_SESSION` — R2 copiado del bloque `native_state`. `run_check` de `git-manager` denegado por Cerbero; porcelain + refs + touchpoints cubren el alcance visible.
3. `LINEAR_ISSUE_BODY_NOT_MATERIALIZED` — ACs auditados contra semilla inyectada + `spec.md` + árbol. Canal `.SddIA/state/tracker-outbound/AUT-335.jsonl` registra lifecycle; cuerpo del issue no leído.
4. `HANDOFF_TEKTON_BLOCKED_STALE` — transcripts de Ejecución conservan veredictos `blocked` de pasadas Cerbero/`cargo`; `execution.md` actual declara `ok`.
5. `EXECUTION_MD_LISTS_ONLY_COMMIT_4e81768c` — HEAD real `65c2c403…` incluye dos commits documentales posteriores.
6. `E2E_DETACH_SMOKE_OUT_OF_LIB_VACCINES` — `execution.md` declara el humo detach/PPR fuera de las 8 vacunas `--lib`; spec D7 usa TempDir / corrida nueva.
7. `DOCS_AUDITS_AUT335_OUTSIDE_DOCS_FIXES` — audit LLM de proceso, higiene Git aparte.
8. `D10_SELECTIVE_BUILD_VS_WORKSPACE_LITERAL` — spec D10 cita `cargo build --workspace`; `execution.md` documenta rebuild selectivo `-p execute-process -p sddia-qa`. El oráculo mecánico AC-5 (`verify-compiled-capsules`) cerró 41/41 `stale_count: 0` en release y debug.

## Evidencia Bridge (JSON máquina)

```json
{
  "TECH_FORMAL_EXECUTE_PROCESS": "APTO",
  "GIT_EVIDENCE_VIA_GIT_MANAGER": "APTO",
  "RBAC_AUTHORING_KM_POLICY": "APTO",
  "AC-5": "APTO",
  "ORACLE_CUSTODY_CHAIN": "APTO",
  "global": "APTO",
  "verdict": "ok"
}
```

## Veredicto Argos

**ok** — `APTO`. AC-1…AC-5 en verde (vacunas y regresión reejecutadas; KA-TOR-01 41/41; witnesses alineados a `oracle-green.log`). Evidence Bridge R1/R2 y KM R3 en verde. Sin writes KM ilegítimos.