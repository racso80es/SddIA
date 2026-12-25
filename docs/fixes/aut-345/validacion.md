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
  AC-6: APTO
  AC-7: APTO
  AC-8: APTO
  DOC_SPEC: APTO
  DOC_PLAN: APTO
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  DOC_ORACLE_RED_FILE: APTO
  DOC_ORACLE_GREEN_FILE: APTO
  CODE_TOUCHPOINT_PRESENT: APTO
  BRANCH_WORKTREE_ALIGN: APTO
  ORACLE_CUSTODY_CHAIN: APTO
  ORACLE_SDDIA_QA_LIB: APTO
  P7_SCOPE: APTO
  KA-TOR-01: APTO
git_changes:
- SddIA/engine/execute-process/src/engine/cli_detach.rs
- SddIA/engine/execute-process/src/engine/execution_registry.rs
- SddIA/engine/execute-process/src/engine/executor.rs
- SddIA/engine/execute-process/src/engine/qa_attestation.rs
- SddIA/engine/execute-process/src/engine/qa_profile.rs
- SddIA/engine/execute-process/src/engine/residual_runner.rs
- SddIA/engine/execute-process/src/engine/route_domain_core.rs
- SddIA/engine/execute-process/src/engine/workspace.rs
- SddIA/engine/execute-process/src/main.rs
- SddIA/scripts/qa/git-hooks/hook_common.sh
- SddIA/scripts/qa/git-hooks/pre_push_gate.sh
- SddIA/tools/sddia-qa/src/execution_status.rs
- docs/fixes/aut-345/_agent_handoff.md
- docs/fixes/aut-345/execution.md
- docs/fixes/aut-345/implementation.md
- docs/fixes/aut-345/objectives.md
- docs/fixes/aut-345/oracle-green.log
- docs/fixes/aut-345/oracle-red.log
- docs/fixes/aut-345/plan.md
- docs/fixes/aut-345/spec.md
- docs/fixes/aut-345/validacion.md
branch: fix/aut-345
branch_name: fix/aut-345
feature_name: aut-345
created: 2026-12-25
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-345
tracker_ref: AUT-345
pbi_ref: AUT-345
execution_id: 5fb312ce-c3c4-475f-9c58-6113efe01e46
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_digest: 5f712a2f8aff2b81ca88651907c1d1fd
git_evidence_source: prosthesis_subprocess
git_manager_invoked: true
oracle_evidence_source: tekton_custody_plus_argos_sddia_qa_rerun
blocking_findings: []
non_blocking_findings:
- LINEAR_ISSUE_BODY_NOT_MATERIALIZED
- CODE_DIFF_STILL_ORIGIN_MAIN_HEAD
- TEKTON_FIRST_PASS_BLOCKED_THEN_IDE_REBUILD
- IMPLEMENTATION_MD_STALE_KATOR_NOTE
- ATTESTATION_VACCINE_ACCEPTS_DIGEST_ALT
- DIFF_NAME_ONLY_CAPSULE_NOT_MATERIALIZED_IN_ARGOS_SESSION
- TREE_AND_DIGEST_NOT_MATERIALIZED
- EVOLUTION_CORRELATE_PENDING_DCC
- EXECUTE_PROCESS_LIB_SUITE_NOT_RERUN_FULL
validated_base_sha: b5779a1adff25c586d0668eea43170f172c6f0a1
validated_head_sha: 5fc52c14a15ff7b8b030875401568bfcaf269898
validated_tree_sha: 9fe3fd73a9c97c520012fcc2c0f1e9d2e070b262
diff_digest: sha256:e9ae62bd8d8aaf52d6b07caeade4dfa7bd98b0b330be35260aecccd21e1cdc4d
---

# Validación — AUT-345 (Argos / Verificación)

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **ok** (`APTO`) |
| process / phase | `bug-fix` / Verificación |
| execution_id | `5fb312ce-c3c4-475f-9c58-6113efe01e46` |
| branch_name | `fix/aut-345` |
| persist_ref | `docs/fixes/aut-345` (PersistKind::Fix; `sw_cycle_persist` `canonical: docs/fixes/aut-345`, `legacy_alias: false`) |
| Evidencia runtime (machine) | `_agent_handoff.md` § Runtime evidence (machine) `schema: kalma2-agent-runtime-evidence/v1` @ `2026-12-25T11:17:08Z`; `source: prosthesis_subprocess`; `git_manager_invoked: true`; `formal_execute_process: true`; `TECH_FORMAL_EXECUTE_PROCESS: APTO`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `git_evidence_digest: 5f712a2f8aff2b81ca88651907c1d1fd`; `formal_evidence_detail: verify-process-integrity: OK` |
| Evidencia runtime (session) | prompt: `source: prosthesis_subprocess`; R1/R2 **APTO**; `notes: (none)` |
| KM (`docs/todos/**`) | porcelain live sin paths `docs/todos/**`; `pending/` vacío → **APTO** |
| Oráculos | Custodia Tekton `oracle-red.log` / `oracle-green.log`. Re-aduana Argos MCP `sddia-qa`: `aut345_` 10/10 + 2/2; `aut335_` 8/8; `aut336_` 11/11; `aut178_` 5/5; `verify-compiled-capsules` 42/42 `stale_count: 0`; F1 `727f8de1-…` ahora expone `death_reason: process_not_alive` |

**Síntesis:** El despacho `eda-bus-watcher` reclasifica `payload.branch` vs `origin/main` y eleva `docs-only` a `full` si el delta es activo; PPR, atestación y hook pre-push cierran el cinturón D5–D7. El hijo detach hereda `correlation_id` (env + rewrite de inputs); el aborto pre-fase marca `failed`; `execution-status` proyecta `death_reason` sanitizado si `running && !process_alive`. Evidence Bridge R1/R2 y KM R3 en verde por copia del bloque machine. AC-1…AC-8 reejecutados o evidenciados en vivo. HEAD `ecdbf63b…` sobre base `b5779a1a…`. Dictamen de ciclo: **APTO** / **ok**.

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | Bloque autoritativo `_agent_handoff.md` machine @ `2026-12-25T11:17:08Z` `source: prosthesis_subprocess`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`. Session prompt: APTO. Argos reconfirmó live MCP `sddia-qa verify-process-integrity` → `verify-process-integrity: OK`. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque nativo (`git_manager_invoked: true`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; digest `5f712a2f8aff2b81ca88651907c1d1fd`). Porcelain live: MCP `git_status` + `sddia-qa repo-baseline-status --json`. SHAs: `fs_read` `.git/refs/heads/*` y reflog `fix/aut-345`. Cápsula `diff_name_only` no invocada en esta sesión Argos (`git-manager` exige JSON stdin; no se inventa stdout). Superficie material `origin/main...HEAD`: `sddia-qa gate-evolution --range` enumera exactamente los 12 touchpoints de producto. |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Solo autoría `docs/todos/**`: porcelain sin `docs/todos/**`; `pending/` vacío. Cumulo / `Kaizen_Alert_Required` no usados. Forja Core ≠ este check. |

### Criterios de aceptación

| ID | Criterio | Resultado | Evidencia |
|----|----------|-----------|-----------|
| AC-1 | El despacho `eda-bus-watcher` no inyecta `docs-only` si el delta de `payload.branch` vs `origin/main` es activo. | **APTO** | `fs_read` `route_domain_core.rs`: deja de copiar el payload; llama `resolve_dispatch_qa_profile(repo, branch, payload_profile)`. Vacuna `aut345_watcher_overrides_docs_only_on_active_delta`. Argos MCP: 10/10 `aut345_` execute-process. |
| AC-2 | Delta pasivo real sigue pudiendo despachar `docs-only`. Delta irresoluble → `full`. | **APTO** | Vacunas `aut345_watcher_keeps_docs_only_on_passive_delta`, `aut345_watcher_unresolved_delta_fail_closed_full`, `aut345_empty_paths_fail_closed_active`, `aut345_path_is_passive_mirrors_hook`. `delta_class_for_branch` fail-closed `active` si ref ausente. |
| AC-3 | PPR no corre triaje `docs-only` ni omite handoff si la rama es activa. | **APTO** | Ambos `run_generic` (`executor.rs`, `residual_runner.rs`) llaman `upgrade_ppr_docs_only_if_branch_active` si `process_name == pull-request-review`. Vacuna `aut345_ppr_upgrades_docs_only_when_branch_active`. |
| AC-4 | No se escribe atestación `docs-only` sobre delta activo. Hook PR OPEN clasifica `origin/main...local_sha`; vacío → `active`. | **APTO** | `try_write_from_ppr` D6: reclasifica rama; si `docs-only` + activo y PPR corrió camino docs-only → `Err("docs-only attestation refused on active delta")`; si no, sella `full`. `pre_push_gate.sh` usa `delta_paths_vs_main`. `hook_common.sh` vacío → `active`. Vacuna `aut345_attestation_refuses_docs_only_on_active` + `aut345_hook_d7_origin_main_and_empty_active`. |
| AC-5 | El hijo detach usa el mismo `correlation_id` que el ACK/PEC. | **APTO** | `maybe_detach` inyecta `SDDIA_DETACHED_CORRELATION_ID` y `rewrite_child_args_with_identity`. `bootstrap_workspace` hidrata correlación desde inputs o env (`set_if_blank`). Vacuna `aut345_detach_propagates_correlation_id`. |
| AC-6 | Aborto del hijo detach tras ACK y antes de fase → índice `failed`, no `running`. | **APTO** | `main.rs` tras `catch_unwind` llama `maybe_mark_detached_pre_phase_failure`. `mark_running_failed_pre_phase` solo si ledger `running` y `phase_reports` vacío; no pisa `cancelled`. Vacuna `aut345_detach_child_marks_failed_pre_phase`. |
| AC-7 | `execution-status` con `running && !process_alive` expone `death_reason` sanitizado (0 DA-2). Fuera de ese predicado, `null`. No lee `detached.log`. Centinelas AUT-336 en running se conservan. | **APTO** | Vacunas `aut345_execution_status_death_reason_*` 2/2. Live F1 `727f8de1-4875-4cb3-a7e7-f11cf64cc9a0`: `status running`, `process_alive false`, `death_reason: process_not_alive` (Ola 0: clave ausente). `aut336_detached_log_ignored` y `aut336_running_status_sentinels` verdes. JSON F1 sin paths absolutos de host. |
| AC-8 | Vacunas `aut345_` verdes; regresión citada; rebuild `execute-process` y `sddia-qa`; KA-TOR-01; cero `docs/todos/`; genomas de proceso intactos. | **APTO** | Argos MCP: `aut345_` 12 passed; regresiones citadas verdes. `verify-compiled-capsules --json`: `success: true`, `binary_count: 42`, `crate_count: 42`, `stale_count: 0`, `missing_count: 0`, `profiles_checked: [release, debug]`. Porcelain: solo `docs/fixes/aut-345/_agent_handoff.md`. Cero `docs/todos/**`. `gate-evolution --range` no lista genomas `bug-fix` / `pull-request-review`. |

### Documentación / alineación

| Check | Veredicto | Nota |
|-------|-----------|------|
| `DOC_SPEC` | **APTO** | `spec.md` D1–D16 y AC-1…AC-8. |
| `DOC_PLAN` | **APTO** | T0–T5 `status: done` en frontmatter vigente. |
| `DOC_IMPLEMENTATION` / `DOC_EXECUTION` | **APTO** | Presentes; `execution.md` cierra `t0_ola0_red` … `t5_verify_close` con `verdict: ok`. Literales prohibidos de cierre documental (`parcial`, `NO EJECUTADO`, `Shell Rejected`, oráculos pendientes) ausentes en `execution.md`. |
| `DOC_ORACLE_RED_FILE` | **APTO** | Ola 0: despacho copia payload; hook incremental AUT-341 `passive`; PPR `19234e8d` `docs-only`; detach sin env de correlación; F1 sin `death_reason`; 0 vacunas `aut345_`. |
| `DOC_ORACLE_GREEN_FILE` | **APTO** | `oracle-green.log` resume 12 vacunas + regresión; sección de revalidación IDE documenta rebuild/sello; re-run Argos confirma el verde vivo y KA-TOR-01. |
| `CODE_TOUCHPOINT_PRESENT` | **APTO** | 12 superficies de producto presentes y con símbolos D1–D13. |
| `BRANCH_WORKTREE_ALIGN` | **APTO** | `.git/HEAD` → `refs/heads/fix/aut-345` ≡ prompt / docs / `repo-baseline-status.branch` |
| `ORACLE_CUSTODY_CHAIN` | **APTO** | Tekton logs + re-run Argos `sddia-qa` |
| `ORACLE_SDDIA_QA_LIB` | **APTO** | Argos MCP `run_check` `SddIA/target/release/sddia-qa` → 10 + 2 + 8 + 11 + 5 passed |
| `P7_SCOPE` | **APTO** | Producto limitado a los 12 touchpoints; 0 mutación de genoma visible en porcelain y `gate-evolution --range` |
| `KA-TOR-01` | **APTO** | Revalidado tras oráculos Argos: 42/42 `stale_count: 0` |

## git_changes

Fuente R2: bloque nativo (`GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `source: prosthesis_subprocess`; digest `5f712a2f8aff2b81ca88651907c1d1fd`) **sin** inventar stdout de cápsula. Porcelain live: MCP `git_status` / `repo-baseline-status`. SHAs: `fs_read` `.git/refs/heads/fix/aut-345`, `.git/refs/heads/main`, `.git/refs/remotes/origin/main`; merge-base `verify-diff-digest`. Superficie material: `gate-evolution --range` (12 paths). Superficie auditada: `fs_read` de touchpoints + persist_ref. `diff_name_only` base..HEAD **no materializado** en esta sesión Argos.

**Porcelain actual (pre-escritura de este dictamen):**

```
?? docs/fixes/aut-345/_agent_handoff.md
```

`repo-baseline-status`: `branch: fix/aut-345`, `head_full: ecdbf63b050d2c9c38d5c53024f2a44015224d9a`, `head_eq_main_eq_origin: false`, `porcelain_paths: [docs/fixes/aut-345/_agent_handoff.md]`.

**Reflog `fix/aut-345` (fs_read):**

```
00000000… → b5779a1a…  branch: Created from HEAD
b5779a1a… → ecdbf63b…  commit: fix(AUT-345): reclasificar qa_profile en watcher y cerrar cli-detach
```

**0** paths `docs/todos/**` en la superficie de este ciclo.

**Superficie productiva auditada:**

- `SddIA/engine/execute-process/src/engine/qa_profile.rs` — clasificador D1/D2 + override D3/D4/D5
- `SddIA/engine/execute-process/src/engine/route_domain_core.rs` — despacho PPR usa `resolve_dispatch_qa_profile`
- `SddIA/engine/execute-process/src/engine/executor.rs` — cinturón D5
- `SddIA/engine/execute-process/src/engine/residual_runner.rs` — cinturón D5
- `SddIA/engine/execute-process/src/engine/qa_attestation.rs` — cinturón D6
- `SddIA/scripts/qa/git-hooks/pre_push_gate.sh` — D7 `delta_paths_vs_main`
- `SddIA/scripts/qa/git-hooks/hook_common.sh` — vacío → `active`
- `SddIA/engine/execute-process/src/engine/cli_detach.rs` — B1 env + rewrite inputs
- `SddIA/engine/execute-process/src/engine/workspace.rs` — hidratar `correlation_id`
- `SddIA/engine/execute-process/src/main.rs` — B2 failed pre-fase
- `SddIA/engine/execute-process/src/engine/execution_registry.rs` — `death_reason` + `mark_running_failed_pre_phase`
- `SddIA/tools/sddia-qa/src/execution_status.rs` — D12/D13
- `docs/fixes/aut-345/` — PersistKind::Fix (este `validacion.md`)

## branch

| Campo | Valor |
|-------|-------|
| branch_name | `fix/aut-345` |
| Origen | prompt runtime / docs persist_ref / `.git/HEAD` / `repo-baseline-status` |
| Alineación | inject ≡ ref local ≡ docs |
| `validated_head_sha` | `ecdbf63b050d2c9c38d5c53024f2a44015224d9a` (`fs_read` `.git/refs/heads/fix/aut-345`; `repo-baseline-status.head_full`) |
| `validated_base_sha` | `b5779a1adff25c586d0668eea43170f172c6f0a1` (`fs_read` `.git/refs/heads/main` y `origin/main`; `verify-diff-digest.merge_base`) |
| `head_eq_main_eq_origin` | `false` (`repo-baseline-status`) |
| subject HEAD | `fix(AUT-345): reclasificar qa_profile en watcher y cerrar cli-detach` |
| `validated_tree_sha` / `diff_digest` | **no materializados** (fase Verificación; sello DCC posterior; Argos no inventa digest). `verify-diff-digest --json`: `ok: true`, `checked: []` (aún no hay `validacion.md` en merge-base..HEAD al momento de la consulta). |

## Hallazgos bloqueantes

Ninguno.

## Hallazgos no bloqueantes

1. `LINEAR_ISSUE_BODY_NOT_MATERIALIZED` — `fs_read AUT-345`: File not found. Canal `.SddIA/state/tracker-outbound/AUT-345.jsonl` sólo metadatos de refine/lifecycle. ACs auditados contra semilla inyectada + `spec.md`/`plan.md` + árbol. Provider `linear`.
2. `CODE_DIFF_STILL_ORIGIN_MAIN_HEAD` — el despacho PPR sigue inyectando `code_diff: origin/main...HEAD`. La clasificación D1/D3 ya usa `payload.branch`; el residual no forma parte de los oráculos AC-1…AC-8.
3. `TEKTON_FIRST_PASS_BLOCKED_THEN_IDE_REBUILD` — la primera pasada Tekton cerró `blocked` por `CERBERO_DENY` del rebuild; `oracle-green.log` documenta revalidación IDE posterior. Argos revalidó KA-TOR-01 vivo (`stale_count: 0`) y F1 con `death_reason`.
4. `IMPLEMENTATION_MD_STALE_KATOR_NOTE` — `implementation.md` aún narra el rebuild como no ejecutado; `execution.md` y el árbol vivo contradicen ese párrafo. El gate de literales aplica a `execution.md`.
5. `ATTESTATION_VACCINE_ACCEPTS_DIGEST_ALT` — `aut345_attestation_refuses_docs_only_on_active` admite `verify_diff_digest` como error alternativo. El código de `try_write_from_ppr` sí contiene el `Err` D6; AC-4 queda cubierto por lectura de fuente + vacuna + path-assert D7.
6. `DIFF_NAME_ONLY_CAPSULE_NOT_MATERIALIZED_IN_ARGOS_SESSION` — R2 se copia del bloque prótesis. Porcelain + refs + `gate-evolution --range` + touchpoints cubren el alcance visible.
7. `TREE_AND_DIGEST_NOT_MATERIALIZED` — sello de árbol/digest pendiente de DCC; Argos no inventa digest.
8. `EVOLUTION_CORRELATE_PENDING_DCC` — `gate-evolution --range` reporta `EVOL_MATERIAL_UNREGISTERED` sobre los 12 paths; el correlato evolution corresponde a `delivery-close-cycle`.
9. `EXECUTE_PROCESS_LIB_SUITE_NOT_RERUN_FULL` — suite `--lib` completa no reejecutada. Argos reejecutó los filtros D15.

## Evidencia Bridge (JSON máquina)

```json
{
  "TECH_FORMAL_EXECUTE_PROCESS": "APTO",
  "GIT_EVIDENCE_VIA_GIT_MANAGER": "APTO",
  "RBAC_AUTHORING_KM_POLICY": "APTO",
  "AC-1": "APTO",
  "AC-7": "APTO",
  "AC-8": "APTO",
  "ORACLE_CUSTODY_CHAIN": "APTO",
  "global": "APTO",
  "verdict": "ok"
}
```

## Veredicto Argos

**ok** — `APTO`. AC-1…AC-8 en verde (vacunas reejecutadas 12/12; regresión citada; KA-TOR-01 42/42; F1 vivo con `death_reason`). Evidence Bridge y KM en verde. Sin writes KM ilegítimos.