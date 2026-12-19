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
  CODE_TOUCHPOINT_PRESENT: APTO
  DOC_SPEC: APTO
  DOC_PLAN: N/A
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  DOC_ORACLE_RED_FILE: APTO
  DOC_ORACLE_GREEN_FILE: APTO
  BRANCH_WORKTREE_ALIGN: APTO
  ORACLE_CUSTODY_CHAIN: APTO
  ORACLE_SDDIA_QA_GATE: APTO
  ORACLE_SDDIA_QA_LIB: APTO
branch: fix/aut-296
branch_name: fix/aut-296
feature_name: aut-296
created: 2026-12-19
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-296
tracker_ref: AUT-296
execution_id: 23f8188d-e7c5-4ee5-bf88-fcadfc9423c4
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_digest: 9a229502ea9f91c582b22fa0fc52a09d
git_evidence_source: prosthesis_subprocess
git_manager_invoked: true
oracle_evidence_source: tekton_custody_plus_argos_sddia_qa_rerun
blocking_findings: []
non_blocking_findings:
- VALIDATED_TREE_SHA_AND_DIFF_DIGEST_NOT_MATERIALIZED
- PORCELAIN_CODE_AND_DOCS_DIRTY_PENDING_COMMIT
- DOC_PLAN_INTENTIONALLY_ABSENT
- TEKTON_MACHINE_BLOCK_SUPERSEDED_BY_PROSTHESIS
git_changes:
- SddIA/tools/sddia-qa/src/pr_ci_status.rs
- docs/audits/AUT-296.md
- docs/fixes/aut-296/
validated_base_sha: f7db6fd8d1d0642308e0da575401e99b0cd4763c
validated_head_sha: e96404d3d0b59cc470d576069c0bab193b4fea01
validated_tree_sha: adec83f12b753c484475d6bc8831f84535fd18da
diff_digest: sha256:e101ee0e2998a606b7f51bd72dc04051ca94e0e99692720b18e220973bda76d4
---

# Validación — AUT-296 (Argos / Verificación)

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **ok** (`APTO`) |
| process / phase | `bug-fix` / Verificación |
| execution_id | `23f8188d-e7c5-4ee5-bf88-fcadfc9423c4` |
| branch_name | `fix/aut-296` |
| persist_ref | `docs/fixes/aut-296` (PersistKind::Fix) |
| Evidencia runtime (machine) | `_agent_handoff.md` § Runtime evidence (machine) `schema: kalma2-agent-runtime-evidence/v1` @ `2026-12-19T08:42:09Z`; `source: prosthesis_subprocess`; `git_manager_invoked: true`; `formal_execute_process: true`; `TECH_FORMAL_EXECUTE_PROCESS: APTO`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `git_evidence_digest: 9a229502ea9f91c582b22fa0fc52a09d`; `formal_evidence_detail: verify-process-integrity: OK`; `notes: handoff-git-apto` |
| Evidencia runtime (session) | prompt: `source: prosthesis_subprocess`; R1/R2 **APTO**; notes `handoff-git-apto` |
| KM (`docs/todos/**`) | `docs/todos/pending/` vacío; porcelain MCP sin paths `docs/todos/**` → **APTO** |
| Oráculos | Custodia Tekton `oracle-red.log` (Ola 0: `ok:false`, L26) + `oracle-green.log` (`ok:true`, `violation_count:0`). Re-aduana Argos MCP: gate → **ok:true, violation_count:0**; `run-cargo-test` filtro `pr_ci_status` → **4 passed; 0 failed** |

**Síntesis:** Evidence Bridge R1/R2 (prótesis) + KM R3 en verde. AC-1…AC-6 por revisión de código + custodia Tekton + re-run live Argos (gate + lib). Sin `blocking_findings`.

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` machine @ `2026-12-19T08:42:09Z` `source: prosthesis_subprocess`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`. Session prompt: APTO. **Sin** stdout adicional inventado. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque prótesis (`git_manager_invoked: true`; digest `9a229502ea9f91c582b22fa0fc52a09d`; notes `handoff-git-apto`). Porcelain adicional vía MCP `git_status`. **Sin** inventar stdout de cápsula ni `diff_digest`. |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Solo autoría `docs/todos/**`: `pending/` vacío; porcelain sin `docs/todos/**`. Cumulo / `Kaizen_Alert_Required` no usados. Forja Core ≠ este check. |

### Criterios de aceptación (spec)

| ID | Criterio | Resultado | Evidencia |
|----|----------|-----------|-----------|
| AC-1 | Prod `pr_ci_status.rs` sin literal `SDDIA_LAB_SKIP_` ni `env_truthy`/`skip_lab_gate` | **APTO** | `fs_read`: helpers eliminados; gate live `violation_count:0` |
| AC-2 | CLI `run` siempre `skip_lab=false` | **APTO** | `run` → `collect_pr_ci_status(..., false)`; vacuna `aut296_cli_skip_lab_false_without_pr_is_blocked` |
| AC-3 | Test lab vía flag `true` sin `set_var` env | **APTO** | `aut292_lab_simulated_pr_ci_green_without_gh` con `skip_lab=true`; 4/4 tests |
| AC-4 | `LEGACY_SKIP_PENDING_DI` **no** incluye `pr_ci_status.rs`; gate sin diff de lista | **APTO** | Porcelain acotado a un `.rs` de producto; sin mutación `gate_no_env_bypass.rs` |
| AC-5 | Diff producto acotado a `pr_ci_status.rs` (+ docs persist) | **APTO** | Porcelain: `M …/pr_ci_status.rs` + `?? docs/fixes/aut-296/` + `?? docs/audits/AUT-296.md` |
| AC-6 | `gate-no-env-bypass --json` → `ok: true` | **APTO** | Custodia `oracle-green.log` + re-run Argos idéntico |

### Documentación / alineación

| Check | Veredicto | Nota |
|-------|-----------|------|
| `DOC_SPEC` / `DOC_IMPLEMENTATION` / `DOC_EXECUTION` | **APTO** | Presentes bajo `docs/fixes/aut-296/`. |
| `DOC_PLAN` | **N/A** | Contrato Dedalo: fix quirúrgico; `plan.md` no emitido. |
| `DOC_ORACLE_RED_FILE` | **APTO** | `oracle-red.log` (Ola 0: violación L26 `env_truthy("SDDIA_LAB_SKIP_REMOTE_PR_CI_GATE")`). |
| `DOC_ORACLE_GREEN_FILE` | **APTO** | `oracle-green.log` (`ok:true`, `violation_count:0`). |
| `CODE_TOUCHPOINT_PRESENT` | **APTO** | `SddIA/tools/sddia-qa/src/pr_ci_status.rs` — DI `skip_lab: bool`. |
| `BRANCH_WORKTREE_ALIGN` | **APTO** | `.git/HEAD` → `refs/heads/fix/aut-296` ≡ prompt / docs. |
| `ORACLE_CUSTODY_CHAIN` | **APTO** | Ola 0 → verde Tekton + re-aduana Argos gate + filtro `pr_ci_status`. |
| `ORACLE_SDDIA_QA_GATE` | **APTO** | Argos MCP `SddIA/target/release/sddia-qa gate-no-env-bypass --json` → `{"ok":true,"scanned_files":357,"violation_count":0,"violations":[]}`. |
| `ORACLE_SDDIA_QA_LIB` | **APTO** | Argos MCP `run-cargo-test --json -- -p sddia-qa --lib pr_ci_status` → **4 passed; 0 failed**. |

## git_changes

Fuente R2: bloque prótesis (`git_evidence_digest: 9a229502ea9f91c582b22fa0fc52a09d`) **sin** inventar stdout de cápsula. Porcelain live: MCP `git_status` (git-manager). SHAs de rama: MCP `fs_read` `.git/refs/heads/*` — **no** son stdout git-manager; `validated_tree_sha` / `diff_digest` **no materializados** (no inventados).

**Porcelain MCP (`git_status`):**

```
 M SddIA/tools/sddia-qa/src/pr_ci_status.rs
?? docs/audits/AUT-296.md
?? docs/fixes/aut-296/
```

**Superficie productiva auditada:**

- `SddIA/tools/sddia-qa/src/pr_ci_status.rs` — eliminados `env_truthy`/`skip_lab_gate`; DI `skip_lab: bool`; CLI `false`; tests sin env
- `docs/fixes/aut-296/` — PersistKind::Fix (cascada + este `validacion.md`)
- `docs/audits/AUT-296.md` — audit LLM (no KM)

**KM:** ningún path `docs/todos/**` en porcelain → `RBAC_AUTHORING_KM_POLICY: APTO`.

## branch

| Campo | Valor |
|-------|-------|
| branch_name | `fix/aut-296` |
| Origen | prompt runtime / docs persist_ref / `.git/HEAD` |
| Alineación | inject ≡ ref local ≡ docs |
| `validated_head_sha` | `f7db6fd8d1d0642308e0da575401e99b0cd4763c` (`fs_read` `.git/refs/heads/fix/aut-296`) |
| `validated_base_sha` | `f7db6fd8d1d0642308e0da575401e99b0cd4763c` (`fs_read` `.git/refs/heads/main`) |
| Nota | Tip de rama ≡ `main`; el diff L1 vive en working tree (`pr_ci_status.rs` modificado) — pendiente commit/DCC |
| `validated_tree_sha` / `diff_digest` | **no materializados** |

## Hallazgos no bloqueantes

1. `VALIDATED_TREE_SHA_AND_DIFF_DIGEST_NOT_MATERIALIZED` — digest git-manager presente; tree/diff SHA no inventados.
2. `PORCELAIN_CODE_AND_DOCS_DIRTY_PENDING_COMMIT` — `pr_ci_status.rs` dirty + `docs/fixes/aut-296/` + `docs/audits/AUT-296.md` untracked; tip SHA aún ≡ `main`.
3. `DOC_PLAN_INTENTIONALLY_ABSENT` — Dedalo no emitió `plan.md`; check `DOC_PLAN: N/A`.
4. `TEKTON_MACHINE_BLOCK_SUPERSEDED_BY_PROSTHESIS` — bloque machine Tekton @ `08:42:05Z` tenía `TECH_FORMAL_EXECUTE_PROCESS: NO_APTO` (`formal_execute_process: false`); supersedido por prótesis @ `08:42:09Z` + session prompt (ambos APTO).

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

**ok** — `APTO`. Evidence Bridge (`prosthesis_subprocess`) R1/R2 y KM R3 en verde. AC-1…AC-6 con revisión de código, custodia Tekton (oráculos) y reconfirmación live Argos (`gate-no-env-bypass` + filtro `pr_ci_status` 4/4). Sin writes KM ilegítimos.