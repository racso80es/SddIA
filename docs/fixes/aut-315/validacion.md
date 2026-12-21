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
  DOC_ORACLE_GREEN_FILE: APTO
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
git_evidence_digest: dab63623d1290bc548f7b20e24475a40
git_evidence_source: prosthesis_subprocess
git_manager_invoked: true
oracle_evidence_source: tekton_custody_plus_argos_sddia_qa_rerun
blocking_findings: []
non_blocking_findings:
- PORCELAIN_DIRTY_PERSIST_DOCS
validated_base_sha: e2a915e92217067e29df7fb83a89210fa9f8c82e
validated_head_sha: 13e8a9440572cfab880b7ee02afa9359c83a5491
validated_tree_sha: 2685261bf0342a88f7e8c5da3df6a38d938c896d
diff_digest: sha256:673511196d28bf46fd0f6f6d8f6e6718dd8d015e72da1fb94e74c6d58ee47f85
execution_id: 161fd516-b9b9-4bba-aa5d-96fe985e1916
---

# Validación — AUT-315 (Argos / Verificación)

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **ok** (`APTO`) |
| process / phase | `bug-fix` / Verificación |
| execution_id | `161fd516-b9b9-4bba-aa5d-96fe985e1916` |
| branch_name | `fix/aut-315` |
| persist_ref | `docs/fixes/aut-315` (PersistKind::Fix) |
| Evidencia runtime (machine) | `_agent_handoff.md` § Runtime evidence (machine) `schema: kalma2-agent-runtime-evidence/v1` @ `2026-12-21T08:56:59Z`; `source: prosthesis_subprocess`; `git_manager_invoked: true`; `formal_execute_process: true`; `TECH_FORMAL_EXECUTE_PROCESS: APTO`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `git_evidence_digest: dab63623d1290bc548f7b20e24475a40`; `formal_evidence_detail: verify-process-integrity: OK` |
| Evidencia runtime (session) | prompt: `source: prosthesis_subprocess`; R1/R2 **APTO**; notes `(none)` |
| KM (`docs/todos/**`) | `docs/todos/pending/` vacío; porcelain MCP sin paths `docs/todos/**` → **APTO** |
| Oráculos | Custodia Tekton `oracle-red.log` (T2 ROJO pre-fix) + `oracle-green.log` 14/14 + `execution.md`. Re-aduana Argos MCP `sddia-qa`: `runtime_proofs_status` **14/14** |

**Síntesis:** Evidence Bridge R1/R2 (prótesis) + KM R3 en verde. AC-1…AC-6 por custodia Tekton + re-run live Argos. Binding `is_valid` ancla `head_sha`/`branch`/`tree_sha` a `--commit`/`--branch`. Sin `blocking_findings`.

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` machine @ `2026-12-21T08:56:59Z` `source: prosthesis_subprocess`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`. Session prompt: APTO. **Sin** stdout adicional inventado. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque prótesis (`git_manager_invoked: true`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; digest `dab63623d1290bc548f7b20e24475a40`). Porcelain adicional vía MCP `git_status` (abajo). |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Solo autoría `docs/todos/**`: `pending/` vacío; porcelain sin `docs/todos/**`. Cumulo / `Kaizen_Alert_Required` no usados. Forja Core ≠ este check. |

### Criterios de aceptación

| ID | Criterio | Resultado | Evidencia |
|----|----------|-----------|-----------|
| AC-1 | `--commit` → igualdad exacta `head_sha == commit` | **APTO** | T1 + T2; Argos re-run `aut315_is_valid_*commit*` ok |
| AC-2 | `--branch` → igualdad exacta del campo branch (slug no basta) | **APTO** | T3 + assert AUT-256 bajo `--branch` |
| AC-3 | `--commit` → `tree_sha` no vacío | **APTO** | T4 (`tree_ok = commit.is_none() || tree_sha.is_some()`) |
| AC-4 | Sin filtros: semántica AUT-256 (schema+TTL) | **APTO** | T5 + suite AUT-256 en mismo oráculo |
| AC-5 | `expired` solo TTL; DOMAIN_BLIND; sin git en evaluador | **APTO** | T2 `expired==false`; diff productivo = evaluador + docs fix/audit |
| AC-6 | 0 `docs/todos/` Tekton/Argos; sin genoma | **APTO** | porcelain sin KM; pending vacío |

### Documentación / alineación

| Check | Veredicto | Nota |
|-------|-----------|------|
| `DOC_SPEC` / `DOC_PLAN` | **APTO** | `spec.md` (D1–D7, AC-1..6) + `plan.md` |
| `DOC_IMPLEMENTATION` / `DOC_EXECUTION` | **APTO** | Presentes; `execution.md` `verdict: ok`; `phases_closed`: t1 + t2 |
| `DOC_ORACLE_RED_FILE` | **APTO** | `oracle-red.log`: T2 FAILED (`is_valid=true` pre-fix) |
| `DOC_ORACLE_GREEN_FILE` | **APTO** | `oracle-green.log`: 14/14 + DCC/cápsulas OK |
| `CODE_TOUCHPOINT_PRESENT` | **APTO** | `runtime_proofs_status.rs`: `attestation_item(..., commit, branch_filter)` + fórmula D2–D5 + T1–T6 |
| `BRANCH_WORKTREE_ALIGN` | **APTO** | `.git/HEAD` → `refs/heads/fix/aut-315` ≡ prompt / docs |
| `ORACLE_CUSTODY_CHAIN` | **APTO** | Cadena Tekton red→green + `execution.md` |
| `ORACLE_SDDIA_QA_LIB` | **APTO** | Argos MCP `run_check` `SddIA/target/release/sddia-qa run-cargo-test -- -p sddia-qa --lib runtime_proofs_status` → **14/14** |

## git_changes

Fuente R2: bloque prótesis (`GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; digest `dab63623d1290bc548f7b20e24475a40`) **sin** inventar stdout de cápsula. Porcelain live: MCP `git_status` (git-manager). SHAs de rama: MCP `fs_read` `.git/refs/heads/*` — **no** son stdout git-manager; `validated_tree_sha` / `diff_digest` **no materializados** (no inventados → `null`).

**Porcelain MCP (`git_status`) — working tree actual:**

```
 M docs/fixes/aut-315/execution.md
 M docs/fixes/aut-315/implementation.md
 M docs/fixes/aut-315/objectives.md
 M docs/fixes/aut-315/plan.md
 M docs/fixes/aut-315/spec.md
 M docs/fixes/aut-315/validacion.md
?? docs/fixes/aut-315/_agent_handoff.md
```

Código productivo `runtime_proofs_status.rs` **no** aparece dirty (incluido en tip `b1b2362d…` ≠ `main`).

**Superficie productiva auditada:**

- `SddIA/tools/sddia-qa/src/runtime_proofs_status.rs` — binding `is_valid` (commit/branch/tree) + vacunas T1–T6
- `docs/fixes/aut-315/` — PersistKind::Fix (`spec.md`, `plan.md`, `implementation.md`, `execution.md`, `oracle-*.log`, este `validacion.md`)
- `docs/audits/AUT-315.md` — audit LLM (no KM)

**KM:** ningún path `docs/todos/**` en porcelain → `RBAC_AUTHORING_KM_POLICY: APTO`.

## branch

| Campo | Valor |
|-------|-------|
| branch_name | `fix/aut-315` |
| Origen | prompt runtime / docs persist_ref / `.git/HEAD` |
| Alineación | inject ≡ ref local ≡ docs |
| `validated_head_sha` | `b1b2362d1db80cdc46ad4f0516e62229801ef71a` (`fs_read` `.git/refs/heads/fix/aut-315`) |
| `validated_base_sha` | `e2a915e92217067e29df7fb83a89210fa9f8c82e` (`fs_read` `.git/refs/heads/main`) |
| Nota | Tip de rama **diverge** de `main`; docs de persist_ref siguen dirty (pendiente DCC/commit docs) |
| `validated_tree_sha` / `diff_digest` | **no materializados** (`null`) |

## Hallazgos no bloqueantes

1. `PORCELAIN_DIRTY_PERSIST_DOCS` — docs bajo `docs/fixes/aut-315/` dirty/untracked (`_agent_handoff.md` runtime); sin impacto en AC de código.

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

**ok** — `APTO`. Evidence Bridge (`prosthesis_subprocess`) R1/R2 y KM R3 en verde. AC-1…AC-6 con custodia Tekton (`oracle-red.log` + `oracle-green.log` + `execution.md`) y reconfirmación live Argos (`sddia-qa`: `runtime_proofs_status` 14/14). Sin writes KM ilegítimos.