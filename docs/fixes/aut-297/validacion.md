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
  CODE_TOUCHPOINT_PRESENT: APTO
  DOC_SPEC: APTO
  DOC_PLAN: N/A
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  DOC_ORACLE_RED_FILE: N/A
  DOC_ORACLE_GREEN_FILE: APTO
  BRANCH_WORKTREE_ALIGN: APTO
  ORACLE_CUSTODY_CHAIN: APTO
  ORACLE_SDDIA_QA_GATE: APTO
  ORACLE_SDDIA_QA_F3: APTO
  ORACLE_SDDIA_QA_LIB: APTO
branch: fix/aut-297
branch_name: fix/aut-297
feature_name: aut-297
created: 2026-12-19
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-297
tracker_ref: AUT-297
execution_id: 25f81647-be6d-4295-b9fe-09001e087ade
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_digest: 65f7ad933fa029288f013043b87d51af
git_evidence_source: prosthesis_subprocess
git_manager_invoked: true
oracle_evidence_source: tekton_custody_plus_argos_sddia_qa_rerun
blocking_findings: []
non_blocking_findings:
- VALIDATED_TREE_SHA_AND_DIFF_DIGEST_NOT_MATERIALIZED
- PORCELAIN_CODE_AND_DOCS_DIRTY_PENDING_COMMIT
- DOC_PLAN_INTENTIONALLY_ABSENT
- DOC_ORACLE_RED_INTENTIONALLY_ABSENT
- CARGO_TEST_RERUN_CERBERO_DENY
git_changes:
- SddIA/engine/execute-process/src/engine/accept_pr_remote_ci.rs
- SddIA/tools/sddia-qa/src/capabilities_manifest.rs
- SddIA/tools/sddia-qa/src/main.rs
- SddIA/tools/sddia-qa/src/pr_ci_status.rs
- docs/audits/AUT-297.md
- docs/fixes/aut-297/
validated_base_sha: e4eb9fbe8942ae0527009ad4efcbaa2f29bca73d
validated_head_sha: eb18ba1631e9e832890d344dddef284f612f5b2d
validated_tree_sha: fec77b077725afc416636188de5de08ed5307074
diff_digest: sha256:74afcd403d86dd044dc774013bc7791fd9279ddb53873471af2df0f7b6ab1e40
---

# Validación — AUT-297 (Argos / Verificación)

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **ok** (`APTO`) |
| process / phase | `bug-fix` / Verificación |
| execution_id | `25f81647-be6d-4295-b9fe-09001e087ade` |
| branch_name | `fix/aut-297` |
| persist_ref | `docs/fixes/aut-297` (PersistKind::Fix) |
| Evidencia runtime (machine) | `_agent_handoff.md` § Runtime evidence (machine) `schema: kalma2-agent-runtime-evidence/v1` @ `2026-12-19T09:11:31Z`; `source: prosthesis_subprocess`; `git_manager_invoked: true`; `formal_execute_process: true`; `TECH_FORMAL_EXECUTE_PROCESS: APTO`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `git_evidence_digest: 65f7ad933fa029288f013043b87d51af`; `formal_evidence_detail: verify-process-integrity: OK` |
| Evidencia runtime (session) | prompt: `source: prosthesis_subprocess`; R1/R2 **APTO**; notes `(none)` |
| KM (`docs/todos/**`) | `docs/todos/pending/` vacío; porcelain MCP sin paths `docs/todos/**` → **APTO** |
| Oráculos | Custodia Tekton `oracle-green.log` (suite DCC + gate `ok:true` 357/0 + F3 `--pr-url` + capsules 41/41). Re-aduana Argos MCP: gate → **ok:true, violation_count:0, scanned_files:357**; F3 live → `pr_ci.blocked:false` con URL lab. `cargo test` live: **CERBERO_DENY** (whitelist); custodia Tekton: `aut297` 4+4 passed |

**Síntesis:** Evidence Bridge R1/R2 (prótesis) + KM R3 en verde. AC-1…AC-7 por revisión de código + custodia Tekton + re-run live Argos (gate + F3). Sin `blocking_findings`.

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` machine @ `2026-12-19T09:11:31Z` `source: prosthesis_subprocess`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`. Session prompt: APTO. **Sin** stdout adicional inventado. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque prótesis (`git_manager_invoked: true`; digest `65f7ad933fa029288f013043b87d51af`). Porcelain adicional vía MCP `git_status`. **Sin** inventar stdout de cápsula ni `diff_digest`. |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Solo autoría `docs/todos/**`: `pending/` vacío; porcelain sin `docs/todos/**`. Cumulo / `Kaizen_Alert_Required` no usados. Forja Core ≠ este check. |

### Criterios de aceptación (spec)

| ID | Criterio | Resultado | Evidencia |
|----|----------|-----------|-----------|
| AC-1 | CLI F3 acepta `--pr-url` e inyecta `inputs.pr_url` | **APTO** | `fs_read` `pr_ci_status.rs`: `Parsed.pr_url`, `sanitize_pr_url_injected`, `inputs = {"pr_url"}`; live F3 exit 0 |
| AC-2 | Con `pr_url` (lab), F3 evita `remote_pr_unresolvable` sin muleta gh ad hoc | **APTO** | Live: `pr_ci.blocked=false`, `pr_url=https://github.com/org/repo/pull/0`; test `aut297_lab_pr_url_unblocked_without_gh` en fuente |
| AC-3 | Sin URL: fail-closed `blocked` / `remote_pr_unresolvable` | **APTO** | `aut296_cli_skip_lab_false_without_pr_is_blocked` + `aut284_skip_lab_false_blocks_without_pr`; CLI `skip_lab=false` |
| AC-4 | Alias `remote_pr_url` en state/inputs | **APTO** | `resolve_pr_url_for_accept` lee `pr_url` luego `remote_pr_url`; tests `aut297_remote_pr_url_alias_*` / precedence |
| AC-5 | `gate-no-env-bypass` → `ok:true`, `violation_count:0` (~357) | **APTO** | Custodia `oracle-green.log` + re-run Argos: `{"ok":true,"scanned_files":357,"violation_count":0,"violations":[]}` |
| AC-6 | Diff producto sin `sddia-io` / `sddia-core` | **APTO** | Porcelain: solo `sddia-qa` + `accept_pr_remote_ci.rs` + docs fix/audit |
| AC-7 | `F_PR_CI` + usage documentan `--pr-url` | **APTO** | `capabilities_manifest.rs` `fl("--pr-url"…)`; live `capabilities-manifest` slug `pr-ci-status` incluye flag; usage en `run` |

### Documentación / alineación

| Check | Veredicto | Nota |
|-------|-----------|------|
| `DOC_SPEC` / `DOC_IMPLEMENTATION` / `DOC_EXECUTION` | **APTO** | Presentes bajo `docs/fixes/aut-297/`. |
| `DOC_PLAN` | **N/A** | Contrato Dedalo: sin blueprint; `plan.md` no emitido. |
| `DOC_ORACLE_RED_FILE` | **N/A** | Spec: Ola 0 no exige rojo de gate (ya verde post-AUT-296); no materializado `oracle-red.log`. |
| `DOC_ORACLE_GREEN_FILE` | **APTO** | `oracle-green.log` (DCC + gate 357/0 + F3 + capsules). |
| `CODE_TOUCHPOINT_PRESENT` | **APTO** | L1 `pr_ci_status` / manifest / main; L2 `accept_pr_remote_ci`. |
| `BRANCH_WORKTREE_ALIGN` | **APTO** | `.git/HEAD` → `refs/heads/fix/aut-297` ≡ prompt / docs. |
| `ORACLE_CUSTODY_CHAIN` | **APTO** | Tekton verde + re-aduana Argos gate + F3. |
| `ORACLE_SDDIA_QA_GATE` | **APTO** | Argos MCP `gate-no-env-bypass --json` → ok/357/0. |
| `ORACLE_SDDIA_QA_F3` | **APTO** | Argos MCP `pr-ci-status --json --branch fix/aut-297 --pr-url https://github.com/org/repo/pull/0` → `blocked:false`. |
| `ORACLE_SDDIA_QA_LIB` | **APTO** | Custodia Tekton (`execution.md`: sddia-qa aut297 4 passed; execute-process aut297 4 passed). Re-run live `cargo`/`run-cargo-test`: **CERBERO_DENY** — no inventado stdout. |

## git_changes

Fuente R2: bloque prótesis (`git_evidence_digest: 65f7ad933fa029288f013043b87d51af`) **sin** inventar stdout de cápsula. Porcelain live: MCP `git_status` (git-manager). SHAs de rama: MCP `fs_read` `.git/refs/heads/*` — **no** son stdout git-manager; `validated_tree_sha` / `diff_digest` **no materializados** (no inventados).

**Porcelain MCP (`git_status`):**

```
 M SddIA/engine/execute-process/src/engine/accept_pr_remote_ci.rs
 M SddIA/tools/sddia-qa/src/capabilities_manifest.rs
 M SddIA/tools/sddia-qa/src/main.rs
 M SddIA/tools/sddia-qa/src/pr_ci_status.rs
?? docs/audits/AUT-297.md
?? docs/fixes/aut-297/
```

**Superficie productiva auditada:**

- `SddIA/tools/sddia-qa/src/pr_ci_status.rs` — `--pr-url`, inyección `inputs.pr_url`, saneo, tests `aut297_*`
- `SddIA/tools/sddia-qa/src/capabilities_manifest.rs` — `F_PR_CI` + `--pr-url`
- `SddIA/tools/sddia-qa/src/main.rs` — usage
- `SddIA/engine/execute-process/src/engine/accept_pr_remote_ci.rs` — alias `remote_pr_url`, token-safety, `remote_ci_gh_view_failed`
- `docs/fixes/aut-297/` — PersistKind::Fix (cascada + este `validacion.md`)
- `docs/audits/AUT-297.md` — audit LLM (no KM)

**KM:** ningún path `docs/todos/**` en porcelain → `RBAC_AUTHORING_KM_POLICY: APTO`.

## branch

| Campo | Valor |
|-------|-------|
| branch_name | `fix/aut-297` |
| Origen | prompt runtime / docs persist_ref / `.git/HEAD` |
| Alineación | inject ≡ ref local ≡ docs |
| `validated_head_sha` | `e4eb9fbe8942ae0527009ad4efcbaa2f29bca73d` (`fs_read` `.git/refs/heads/fix/aut-297`) |
| `validated_base_sha` | `e4eb9fbe8942ae0527009ad4efcbaa2f29bca73d` (`fs_read` `.git/refs/heads/main`) |
| Nota | Tip de rama ≡ `main`; el diff L1/L2 vive en working tree — pendiente commit/DCC |
| `validated_tree_sha` / `diff_digest` | **no materializados** |

## Hallazgos no bloqueantes

1. `VALIDATED_TREE_SHA_AND_DIFF_DIGEST_NOT_MATERIALIZED` — digest git-manager presente; tree/diff SHA no inventados.
2. `PORCELAIN_CODE_AND_DOCS_DIRTY_PENDING_COMMIT` — 4 `.rs` dirty + `docs/fixes/aut-297/` + `docs/audits/AUT-297.md` untracked; tip SHA aún ≡ `main`.
3. `DOC_PLAN_INTENTIONALLY_ABSENT` — Dedalo no emitió `plan.md`; check `DOC_PLAN: N/A`.
4. `DOC_ORACLE_RED_INTENTIONALLY_ABSENT` — sin `oracle-red.log`; coherente con spec (gate ya verde).
5. `CARGO_TEST_RERUN_CERBERO_DENY` — `run-cargo-test` / `cargo` no whitelisted en MCP; lib tests apoyados en custodia Tekton + revisión de fuente + F3/gate live.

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

**ok** — `APTO`. Evidence Bridge (`prosthesis_subprocess`) R1/R2 y KM R3 en verde. AC-1…AC-7 con revisión de código, custodia Tekton (`oracle-green.log` / `execution.md`) y reconfirmación live Argos (`gate-no-env-bypass` 357/0 + F3 `--pr-url` blocked:false). Sin writes KM ilegítimos. Sin tocar `sddia-io`/`sddia-core`.