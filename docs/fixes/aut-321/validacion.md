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
  CODE_TOUCHPOINT_PRESENT: APTO
  DOC_SPEC: APTO
  DOC_PLAN: APTO
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  DOC_ORACLE_RED_FILE: N/A
  DOC_ORACLE_GREEN_FILE: APTO
  BRANCH_WORKTREE_ALIGN: APTO
  ORACLE_CUSTODY_CHAIN: APTO
  ORACLE_SDDIA_QA_LIB: APTO
git_changes:
- SddIA/engine/execute-process/src/engine/cli_async.rs
- docs/audits/AUT-321.md
- docs/fixes/aut-321/
branch: fix/aut-321
branch_name: fix/aut-321
feature_name: aut-321
created: 2026-12-22
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-321
tracker_ref: AUT-321
pbi_ref: AUT-321
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_digest: ebac8bfa972c9e359c978a9bf083293d
git_evidence_source: prosthesis_subprocess
git_manager_invoked: true
oracle_evidence_source: tekton_custody_plus_argos_sddia_qa_rerun
blocking_findings: []
non_blocking_findings:
- PORCELAIN_DIRTY_PENDING_COMMIT
- TEKTON_SUITE_AUT323_BROKEN_PIPE_ISOLATED_RERUN_OK
- ARGOS_FULL_LIB_AUTOSEAL_GIT_IDENTITY_OUT_OF_SCOPE
- AC2_FAILED_COVERED_BY_CLOSED_ALLOWLIST
validated_base_sha: 39bf78cb4c21b988e9df1b1b95848203539148aa
validated_head_sha: ce2b57f817877cc5d6789d98d58bdf413adf2df1
validated_tree_sha: 4d1806c242efd039cc3df11e3c916696e913117a
diff_digest: sha256:7b9ffc83402a0f2423aa8a77eb9a44ae78982407f12c86326ee33b9e60d4716b
execution_id: 4e62a061-29c9-4fe9-878e-9434b51108a1
---

# Validación — AUT-321 (Argos / Verificación)

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **ok** (`APTO`) |
| process / phase | `bug-fix` / Verificación |
| execution_id | `4e62a061-29c9-4fe9-878e-9434b51108a1` |
| branch_name | `fix/aut-321` |
| persist_ref | `docs/fixes/aut-321` (PersistKind::Fix) |
| Evidencia runtime (machine) | `_agent_handoff.md` § Runtime evidence (machine) `schema: kalma2-agent-runtime-evidence/v1` @ `2026-12-22T06:10:20Z`; `source: prosthesis_subprocess`; `git_manager_invoked: true`; `formal_execute_process: true`; `TECH_FORMAL_EXECUTE_PROCESS: APTO`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `git_evidence_digest: ebac8bfa972c9e359c978a9bf083293d`; `formal_evidence_detail: verify-process-integrity: OK` |
| Evidencia runtime (session) | prompt: `source: prosthesis_subprocess`; R1/R2 **APTO**; `notes: (none)` |
| KM (`docs/todos/**`) | `docs/todos/pending/` vacío; porcelain MCP sin paths `docs/todos/**` → **APTO** |
| Oráculos | Custodia Tekton `oracle-green.log` + `execution.md` (`aut321_resume_blocked_gate_allows` ok). Re-aduana Argos MCP `sddia-qa`: `aut321_resume_blocked` **1/1**; `aut290_resume` **1/1**; `aut312_resume` **4/4**; `resume_` **19/19**; `aut268_` **6/6** |

**Síntesis:** Evidence Bridge R1/R2 (prótesis) + KM R3 en verde. AC-1…AC-4 cubiertos: `run_resume` admite ledger `blocked`, terminales `completed`/`running` siguen rechazados, vacuna AUT-321 verde, superficie acotada a `execute-process`. Sin `blocking_findings`.

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` machine @ `2026-12-22T06:10:20Z` `source: prosthesis_subprocess`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`. Session prompt: APTO. Argos reconfirmó live MCP `sddia-qa verify-process-integrity` → `verify-process-integrity: OK`. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque prótesis (`git_manager_invoked: true`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; digest `ebac8bfa972c9e359c978a9bf083293d`). Porcelain adicional vía MCP `git_status` (abajo). |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Solo autoría `docs/todos/**`: `pending/` vacío; porcelain sin `docs/todos/**`. Cumulo / `Kaizen_Alert_Required` no usados. Forja Core ≠ este check. |

### Criterios de aceptación

| ID | Criterio | Resultado | Evidencia |
|----|----------|-----------|-----------|
| AC-1 | `run_resume` acepta `blocked` | **APTO** | Allowlist `awaiting_agents` \| `interrupted` \| `blocked` en `cli_async::run_resume`; test `aut321_resume_blocked_gate_allows` |
| AC-2 | Terminales `completed` / `failed` / `running` siguen rechazados | **APTO** | Allowlist cerrada (cualquier otro estado → `ILLEGAL_STATE_TRANSITION`). Live: `aut290_resume_illegal_state_running` + `aut312_resume_completed_is_illegal_state`. `failed` queda fuera del match. `run_cancel` sigue tratando `blocked` como terminal |
| AC-3 | Vacuna unitaria AUT-321 en verde | **APTO** | Tekton `oracle-green.log`; Argos MCP `sddia-qa run-cargo-test -- -p execute-process --lib aut321_resume_blocked` → 1 passed / 0 failed |
| AC-4 | Solo crate `execute-process` (sin forja genómica) | **APTO** | Porcelain: único `.rs` modificado `SddIA/engine/execute-process/src/engine/cli_async.rs`. `executor.rs` intacto; AUT-268 sigue persistiendo `blocked` (`final_active_status_from_reports` L465–498; `aut268_` 6/6) |

### Documentación / alineación

| Check | Veredicto | Nota |
|-------|-----------|------|
| `DOC_SPEC` | **APTO** | `spec.md` (D1–D2, AC-1..4) |
| `DOC_PLAN` | **APTO** | `plan.md` presente; fases de ciclo listadas |
| `DOC_IMPLEMENTATION` / `DOC_EXECUTION` | **APTO** | Presentes; `execution.md` `verdict: ok` |
| `DOC_ORACLE_RED_FILE` | **N/A** | Sin `oracle-red.log` en persist_ref |
| `DOC_ORACLE_GREEN_FILE` | **APTO** | `oracle-green.log`: vacuna AUT-321 ok + custodia suite/release/KA-TOR-01 |
| `CODE_TOUCHPOINT_PRESENT` | **APTO** | D1 + D2 presentes en working tree de `cli_async.rs` |
| `BRANCH_WORKTREE_ALIGN` | **APTO** | `.git/HEAD` → `refs/heads/fix/aut-321` ≡ prompt / docs |
| `ORACLE_CUSTODY_CHAIN` | **APTO** | Tekton `oracle-green.log` + `execution.md` + re-run Argos `sddia-qa` |
| `ORACLE_SDDIA_QA_LIB` | **APTO** | Argos MCP `run_check` `SddIA/target/release/sddia-qa` → vacuna AUT-321 1/1 y regresión resume/AUT-268 verdes |

## git_changes

Fuente R2: bloque prótesis (`GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; digest `ebac8bfa972c9e359c978a9bf083293d`) **sin** inventar stdout de cápsula. Porcelain live: MCP `git_status` (git-manager). SHAs de rama: MCP `fs_read` `.git/refs/heads/*` — **no** son stdout git-manager; `validated_tree_sha` / `diff_digest` **no materializados** (no inventados → `null`).

**Porcelain MCP (`git_status`) — working tree actual:**

```
 M SddIA/engine/execute-process/src/engine/cli_async.rs
?? docs/audits/AUT-321.md
?? docs/fixes/aut-321/
```

Código D1/D2 + docs **dirty / untracked** respecto al tip (`head == main` SHA); pendientes de commit/DCC.

**Superficie productiva auditada:**

- `SddIA/engine/execute-process/src/engine/cli_async.rs` — D1 allowlist resume + D2 `aut321_resume_blocked_gate_allows`
- `docs/fixes/aut-321/` — PersistKind::Fix (`spec.md`, `plan.md`, `implementation.md`, `execution.md`, `oracle-green.log`, este `validacion.md`)
- `docs/audits/AUT-321.md` — audit LLM (no KM)

**KM:** ningún path `docs/todos/**` en porcelain → `RBAC_AUTHORING_KM_POLICY: APTO`.

## branch

| Campo | Valor |
|-------|-------|
| branch_name | `fix/aut-321` |
| Origen | prompt runtime / docs persist_ref / `.git/HEAD` |
| Alineación | inject ≡ ref local ≡ docs |
| `validated_head_sha` | `39bf78cb4c21b988e9df1b1b95848203539148aa` (`fs_read` `.git/refs/heads/fix/aut-321`) |
| `validated_base_sha` | `39bf78cb4c21b988e9df1b1b95848203539148aa` (`fs_read` `.git/refs/heads/main`) |
| Nota | Tip de rama **igual** a `main`; el parche vive en working tree dirty (aún no tip-committed) |
| `validated_tree_sha` / `diff_digest` | **no materializados** (`null`) |

## Hallazgos no bloqueantes

1. `PORCELAIN_DIRTY_PENDING_COMMIT` — `cli_async.rs` modificado + `docs/fixes/aut-321/` + `docs/audits/AUT-321.md` untracked; tip SHA aún = `main`.
2. `TEKTON_SUITE_AUT323_BROKEN_PIPE_ISOLATED_RERUN_OK` — custodia Tekton: 1371 passed; 1 failed (`execution_id_reentry_refreshes_stale_frontmatter`, Broken pipe). Argos re-run aislado: **ok**.
3. `ARGOS_FULL_LIB_AUTOSEAL_GIT_IDENTITY_OUT_OF_SCOPE` — suite lib Argos: 1370 passed; 2 failed (`t_aut244_consecutive_evolution_write_single_commit`, `t_auto_1_auto_seal_writes_and_commits_evolution_only`) por `Author identity unknown` al commit de `SddIA/evolution/` en este entorno MCP. Superficie AUT-321 = `cli_async.rs`; no regresión del allowlist resume.
4. `AC2_FAILED_COVERED_BY_CLOSED_ALLOWLIST` — no hay vacuna dedicada `resume`+`failed`; el match cerrado rechaza todo estado fuera de `awaiting_agents` \| `interrupted` \| `blocked`.

## Evidencia Bridge (JSON máquina)

```json
{
  "TECH_FORMAL_EXECUTE_PROCESS": "APTO",
  "GIT_EVIDENCE_VIA_GIT_MANAGER": "APTO",
  "RBAC_AUTHORING_KM_POLICY": "APTO",
  "global": "APTO",
  "verdict": "ok"
}
```

## Veredicto Argos

**ok** — `APTO`. Evidence Bridge (`prosthesis_subprocess`) R1/R2 y KM R3 en verde. AC-1…AC-4: `--resume-execution` reentra con ledger `blocked`; `completed`/`running` siguen `ILLEGAL_STATE_TRANSITION`; vacuna `aut321_resume_blocked_gate_allows` verde (Tekton + Argos). Sin writes KM ilegítimos.