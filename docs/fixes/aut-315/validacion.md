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
  DOC_PLAN: APTO
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  DOC_ORACLE_RED_FILE: APTO
  BRANCH_WORKTREE_ALIGN: APTO
  ORACLE_CUSTODY_CHAIN: APTO
  ORACLE_SDDIA_QA_LIB: APTO
git_changes:
- SddIA/tools/sddia-qa/src/runtime_proofs_status.rs
- docs/audits/AUT-315.md
- docs/fixes/aut-315/
branch: fix/aut-315
branch_name: fix/aut-315
feature_name: aut-315
created: 2026-12-21
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-315
tracker_ref: AUT-315
pbi_ref: AUT-315
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_digest: e48d7cd664764cabadd45e51e17fdbc4
git_evidence_source: prosthesis_subprocess
git_manager_invoked: true
oracle_evidence_source: tekton_custody_plus_argos_sddia_qa_rerun
blocking_findings: []
non_blocking_findings:
- PORCELAIN_DIRTY_PENDING_COMMIT
- TIP_EQUALS_MAIN_UNCOMMITTED_FIX
validated_base_sha: e2a915e92217067e29df7fb83a89210fa9f8c82e
validated_head_sha: e2a915e92217067e29df7fb83a89210fa9f8c82e
validated_tree_sha: null
diff_digest: null
execution_id: 9bca3a27-d090-4ee8-8448-4fa3cd999492
---

# Validación — AUT-315 (Argos / Verificación)

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **ok** (`APTO`) |
| process / phase | `bug-fix` / Verificación |
| execution_id | `9bca3a27-d090-4ee8-8448-4fa3cd999492` |
| branch_name | `fix/aut-315` |
| persist_ref | `docs/fixes/aut-315` (PersistKind::Fix) |
| Evidencia runtime (machine) | `_agent_handoff.md` § Runtime evidence (machine) `schema: kalma2-agent-runtime-evidence/v1` @ `2026-12-21T08:53:32Z`; `source: prosthesis_subprocess`; `git_manager_invoked: true`; `formal_execute_process: true`; `TECH_FORMAL_EXECUTE_PROCESS: APTO`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `formal_evidence_detail: verify-process-integrity: OK`; notes `handoff-git-apto`. Bloque Tekton previo @ `08:53:29Z` tenía R1 NO_APTO; **se copia el bloque prótesis posterior** (alineado con session prompt). |
| Evidencia runtime (session) | prompt: `source: prosthesis_subprocess`; R1/R2 **APTO**; notes `handoff-git-apto` |
| KM (`docs/todos/**`) | `docs/todos/pending/` vacío; porcelain MCP sin paths `docs/todos/**` → **APTO** |
| Oráculos | Custodia Tekton `oracle-red.log` (T2 ROJO pre-fix) + `execution.md` 14/14. Re-aduana Argos MCP `sddia-qa`: `runtime_proofs_status` **14/14** |

**Síntesis:** Evidence Bridge R1/R2 (prótesis) + KM R3 en verde. AC-1…AC-6 por custodia Tekton + re-run live Argos. Binding `is_valid` ancla `head_sha`/`branch`/`tree_sha` a `--commit`/`--branch`. Sin `blocking_findings`.

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` machine @ `2026-12-21T08:53:32Z` `source: prosthesis_subprocess`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`. Session prompt: APTO. **Sin** stdout adicional inventado. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque prótesis (`git_manager_invoked: true`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`). Digest Tekton adyacente `e48d7cd664764cabadd45e51e17fdbc4` (bloque @ `08:53:29Z`). Porcelain adicional vía MCP `git_status` (abajo). |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Solo autoría `docs/todos/**`: `pending/` vacío; porcelain sin `docs/todos/**`. Cumulo / `Kaizen_Alert_Required` no usados. Forja Core ≠ este check. |

### Criterios de aceptación

| ID | Criterio | Resultado | Evidencia |
|----|----------|-----------|-----------|
| AC-1 | `--commit` → igualdad exacta `head_sha == commit` | **APTO** | T1 + T2; Argos re-run `aut315_is_valid_*commit*` ok |
| AC-2 | `--branch` → igualdad exacta del campo branch (slug no basta) | **APTO** | T3 + assert AUT-256 bajo `--branch` |
| AC-3 | `--commit` → `tree_sha` no vacío | **APTO** | T4 |
| AC-4 | Sin filtros: semántica AUT-256 (schema+TTL) | **APTO** | T5 + suite AUT-256 en mismo oráculo |
| AC-5 | `expired` solo TTL; DOMAIN_BLIND; sin git en evaluador | **APTO** | T2 `expired==false`; diff solo `runtime_proofs_status.rs` + docs fix |
| AC-6 | 0 `docs/todos/` Tekton/Argos; sin genoma | **APTO** | porcelain sin KM; pending vacío |

### Documentación / alineación

| Check | Veredicto | Nota |
|-------|-----------|------|
| `DOC_SPEC` / `DOC_PLAN` | **APTO** | `spec.md` (D1–D7, AC-1..6) + `plan.md` (2 olas) |
| `DOC_IMPLEMENTATION` / `DOC_EXECUTION` | **APTO** | Presentes; `execution.md` `verdict: ok`; `phases_closed`: t1 + t2 |
| `DOC_ORACLE_RED_FILE` | **APTO** | `oracle-red.log`: T2 FAILED (`is_valid=true` pre-fix) |
| `CODE_TOUCHPOINT_PRESENT` | **APTO** | `SddIA/tools/sddia-qa/src/runtime_proofs_status.rs` dirty con binding D1–D5 + T1–T6 |
| `BRANCH_WORKTREE_ALIGN` | **APTO** | `.git/HEAD` → `refs/heads/fix/aut-315` ≡ prompt / docs |
| `ORACLE_CUSTODY_CHAIN` | **APTO** | Cadena Tekton red→green + `execution.md` |
| `ORACLE_SDDIA_QA_LIB` | **APTO** | Argos MCP `run_check` `SddIA/target/release/sddia-qa run-cargo-test -- -p sddia-qa --lib runtime_proofs_status` → **14/14** |

## git_changes

Fuente R2: bloque prótesis (`GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`) **sin** inventar stdout de cápsula. Porcelain live: MCP `git_status` (git-manager). SHAs de rama: MCP `fs_read` `.git/refs/heads/*` — **no** son stdout git-manager; `validated_tree_sha` / `diff_digest` **no materializados** (no inventados → `null`).

**Porcelain MCP (`git_status`) — working tree actual:**

```
 M SddIA/tools/sddia-qa/src/runtime_proofs_status.rs
?? docs/audits/AUT-315.md
?? docs/fixes/aut-315/
```

**Superficie productiva auditada:**

- `SddIA/tools/sddia-qa/src/runtime_proofs_status.rs` — binding `is_valid` (commit/branch/tree) + vacunas T1–T6
- `docs/fixes/aut-315/` — PersistKind::Fix (`spec.md`, `plan.md`, `implementation.md`, `execution.md`, `oracle-red.log`, este `validacion.md`)
- `docs/audits/AUT-315.md` — audit LLM (no KM)

**KM:** ningún path `docs/todos/**` en porcelain → `RBAC_AUTHORING_KM_POLICY: APTO`.

## branch

| Campo | Valor |
|-------|-------|
| branch_name | `fix/aut-315` |
| Origen | prompt runtime / docs persist_ref / `.git/HEAD` |
| Alineación | inject ≡ ref local ≡ docs |
| `validated_head_sha` | `e2a915e92217067e29df7fb83a89210fa9f8c82e` (`fs_read` `.git/refs/heads/fix/aut-315`) |
| `validated_base_sha` | `e2a915e92217067e29df7fb83a89210fa9f8c82e` (`fs_read` `.git/refs/heads/main`) |
| Nota | Tip de rama **igual** a `main`; el fix vive en working tree dirty (sin commit aún) |
| `validated_tree_sha` / `diff_digest` | **no materializados** (`null`) |

## Hallazgos no bloqueantes

1. `PORCELAIN_DIRTY_PENDING_COMMIT` — código + docs under `docs/fixes/aut-315/` + `docs/audits/AUT-315.md` dirty/untracked.
2. `TIP_EQUALS_MAIN_UNCOMMITTED_FIX` — `fix/aut-315` tip == `main`; entrega pendiente de commit/DCC.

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

**ok** — `APTO`. Evidence Bridge (`prosthesis_subprocess`) R1/R2 y KM R3 en verde. AC-1…AC-6 con custodia Tekton (`oracle-red.log` + `execution.md`) y reconfirmación live Argos (`sddia-qa`: `runtime_proofs_status` 14/14). Sin writes KM ilegítimos.
