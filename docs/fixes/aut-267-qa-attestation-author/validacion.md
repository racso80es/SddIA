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
  BRANCH_WORKTREE_ALIGN: APTO
  ORACLE_CUSTODY_CHAIN: APTO
  F3_TECH_GATE: APTO
branch: fix/aut-267-qa-attestation-author
branch_name: fix/aut-267-qa-attestation-author
feature_name: aut-267-qa-attestation-author
created: 2026-12-15
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-267-qa-attestation-author
tracker_ref: AUT-267
document_id: PBI-FIX-QA-ATTESTATION-AUTHOR
execution_id: 4f0c84a0-f7fe-4bbe-bd6b-6121e03f9d70
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_digest: null
git_evidence_source: prosthesis_subprocess
git_manager_invoked: true
oracle_evidence_source: tekton_custody_plus_argos_rerun
blocking_findings: []
non_blocking_findings:
- VALIDATED_SHAS_NOT_MATERIALIZED
- PROSTHESIS_BLOCK_OMITS_GIT_EVIDENCE_DIGEST
- GIT_EVIDENCE_SESSION_PORCELAIN_MCP_STATUS
git_changes:
- SddIA/engine/execute-process/src/engine/qa_attestation.rs
- docs/audits/AUT-267.md
- docs/fixes/aut-267-qa-attestation-author/
validated_base_sha: 28e4393de161929c51cb32552461839a894ef1ba
validated_head_sha: b20f581d316a3d86da8cb50537fa47a8ce154c24
validated_tree_sha: e0080d5af5a472e2fda3109ecb50858c17c72eb9
diff_digest: sha256:2dcd6c85769166fe75894e7b5bd5980ad6f6d3528a917e22c4c8d17b537f47ad
---

# Validación — AUT-267 (Argos / Verificación)

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **ok** (`APTO`) |
| process / phase | `bug-fix` / Verificación |
| execution_id | `4f0c84a0-f7fe-4bbe-bd6b-6121e03f9d70` |
| branch_name | `fix/aut-267-qa-attestation-author` |
| persist_ref | `docs/fixes/aut-267-qa-attestation-author` |
| Evidencia runtime (machine) | `_agent_handoff.md` § Runtime evidence (machine) `source: prosthesis_subprocess` @ `2026-12-15T18:16:15Z`; `TECH_FORMAL_EXECUTE_PROCESS: APTO`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `formal_evidence_detail: verify-process-integrity: OK`; notes `handoff-git-apto`. Bloque Tekton previo @ `18:16:12Z` tenía `TECH_FORMAL_EXECUTE_PROCESS: NO_APTO` — **no** se usa como laudo; se copia el bloque `prosthesis_subprocess` (coherente con session prompt). |
| Evidencia runtime (session) | prompt: `source: prosthesis_subprocess`; R1/R2 **APTO**; notes `handoff-git-apto` |
| KM (`docs/todos/**`) | `docs/todos/pending/` vacío; porcelain sin paths `docs/todos/**`; sin semillas AUT-267 / execution_id bajo KM → **APTO** |
| Oráculos | Custodia Tekton `execution.md` (`qa_attestation` 28/28; `emits_author` 3/3; SSOT 1/1) + re-aduana Argos MCP: `emits_author` **3 passed**; `qa_attestation` **28 passed; 0 failed** |

**Síntesis:** Evidence Bridge R1/R2 + KM R3 en verde. AC-1…AC-4 estructurales + oráculos verdes. Sin `blocking_findings`. `validated_*_sha` / `diff_digest` **no inventados**.

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` machine @ `2026-12-15T18:16:15Z` `source: prosthesis_subprocess`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`. Session prompt: APTO |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque (`git_manager_invoked: true`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; notes `handoff-git-apto`). Digest **ausente** en bloque prosthesis (no inventado). MCP `git_status` live: `M qa_attestation.rs`; `?? docs/audits/AUT-267.md`; `?? docs/fixes/aut-267-qa-attestation-author/` |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Solo `docs/todos/**`: pending vacío; 0 seeds AUT-267 / execution_id. Tekton/Argos/Dédalo sin writes KM. Forja Core ≠ este check |

### Criterios de aceptación

| ID | Criterio | Resultado | Evidencia |
|----|----------|-----------|-----------|
| AC-1 | Emisión `author` string no vacío (nunca null/ausente) | **APTO** | `try_write_from_ppr` incluye `"author": author` en `json!`; T1–T3 verdes (Argos) |
| AC-2 | Cascada idéntica a `resolve_accept_pr_author` | **APTO** | Cableado SSOT + T1 (`racso`) / T2 (`pull-request-review`) / T3 (`integration-operator`) |
| AC-3 | No-regresión gates PPR/attestation | **APTO** | T4 happy path + suite `qa_attestation` **28/28** (KA-PPR + AUT-182 incluidos) |
| AC-4 | Sin genoma; sin endurecer validate; 0 KM Tekton/Argos | **APTO** | Diff solo `qa_attestation.rs` + docs fix/audit; `validate_attestation_value` sin exigencia `author`; 0 `docs/todos/` |

### Documentación / oráculos / gate

| Check | Veredicto | Nota |
|-------|-----------|------|
| `DOC_SPEC` / `DOC_PLAN` / `DOC_IMPLEMENTATION` / `DOC_EXECUTION` | **APTO** | Presentes; `plan.md` phases ≡ `execution.md:phases_closed` (`t1`, `t2`); `verdict: ok` |
| `ORACLE_CUSTODY_CHAIN` | **APTO** | Tekton T1–T2 + Argos re-aduana `emits_author` / `qa_attestation` |
| `CODE_TOUCHPOINT_PRESENT` | **APTO** | `resolve_accept_pr_author` en emisión + vacunas T1–T4 |
| `BRANCH_WORKTREE_ALIGN` | **APTO** | `.git/HEAD` → `refs/heads/fix/aut-267-qa-attestation-author` ≡ prompt / docs |
| `F3_TECH_GATE` | **APTO** | Proxy `TECH_FORMAL_EXECUTE_PROCESS` APTO + oráculos verdes |

## git_changes

Fuente: MCP `git_status` (git-manager) sesión Argos + superficie `implementation.md` / `execution.md`. **Sin inventar** `validated_*_sha` / `diff_digest` / digest prosthesis ausente.

**Superficie de entrega:**

- `SddIA/engine/execute-process/src/engine/qa_attestation.rs` — emisión `author` + vacunas T1–T4
- `docs/audits/AUT-267.md` — auditoría LLM (no KM)
- `docs/fixes/aut-267-qa-attestation-author/` — persist_ref (+ este `validacion.md`)

**Observacional:** `.git/HEAD` → `refs/heads/fix/aut-267-qa-attestation-author`. `pull_request_review.rs` sin diff (SSOT reutilizado).

**KM:** ningún path `docs/todos/**` en superficie → `RBAC_AUTHORING_KM_POLICY: APTO`.

## branch

| Campo | Valor |
|-------|-------|
| branch_name | `fix/aut-267-qa-attestation-author` |
| Origen | prompt runtime / `objectives.md` / `spec.md` / `implementation.md` / `execution.md` / `.git/HEAD` |
| Alineación | inject ≡ ref local ≡ docs |
| validated_* SHAs | **no materializados** — no inventados |

## Hallazgos no bloqueantes

1. `VALIDATED_SHAS_NOT_MATERIALIZED` — sin tip SHAs live de cápsula en sesión Argos.
2. `PROSTHESIS_BLOCK_OMITS_GIT_EVIDENCE_DIGEST` — bloque APTO sin `git_evidence_digest`; no se copia el digest del bloque Tekton NO_APTO.
3. `GIT_EVIDENCE_SESSION_PORCELAIN_MCP_STATUS` — R2 = copia Evidence Bridge; porcelain live vía MCP `git_status`.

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

**ok** — `APTO`. Evidence Bridge (`prosthesis_subprocess`) R1/R2 y KM R3 en verde; AC-1…AC-4 con cableado SSOT `resolve_accept_pr_author`, vacunas T1–T4 TempDir y oráculos `emits_author` 3/3 + `qa_attestation` 28/28.