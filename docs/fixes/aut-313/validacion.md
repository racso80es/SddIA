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
  CODE_TOUCHPOINT_PRESENT: APTO
  DOC_SPEC: APTO
  DOC_PLAN: N/A
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  ORACLE_CUSTODY_CHAIN: APTO
  BRANCH_WORKTREE_ALIGN: APTO
  F3_TECH_GATE: APTO
git_changes:
- SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/check_open_acs.rs
- docs/audits/AUT-313.md
- docs/fixes/aut-313/
branch: fix/aut-313
branch_name: fix/aut-313
feature_name: aut-313
created: 2026-12-21
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-313
tracker_ref: AUT-313
pbi_ref: AUT-313
document_id: VAL-FIX-CHECK-OPEN-ACS-NON-BLOCKING-TOKEN
execution_id: 7657e7bd-e592-43b4-b334-a4a9a473581c
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_source: prosthesis_subprocess
git_manager_invoked: true
oracle_evidence_source: argos_mcp_run_check_sddia_qa
blocking_findings: []
non_blocking_findings:
- VALIDATED_SHAS_NOT_MATERIALIZED
- OBS_DOCS_AUDITS_AUT_313_UNTRACKED
- TEKTON_BRIDGE_PRECURSOR_FORMAL_NO_APTO_SUPERSEDED
validated_base_sha: 1b5e9f7bca58bcf39222dd822719ccb382bf5639
validated_head_sha: f42c2164c5ab8efdc7aafbb68a00e47498685a75
validated_tree_sha: 90f184b142ab0fcb0a9f97a32ed6475397cfc0b4
diff_digest: sha256:681c74a2e38c7bce4a463add5ab17e96b2d188a1bd9861f1d570a43710b6c993
---

# Validación — AUT-313 (Argos / Verificación)

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **ok** (`APTO`) |
| process / phase | `bug-fix` / Verificación |
| execution_id | `7657e7bd-e592-43b4-b334-a4a9a473581c` |
| branch_name | `fix/aut-313` |
| persist_ref | `docs/fixes/aut-313` |
| Evidencia runtime (machine) | `_agent_handoff.md` § Runtime evidence (machine) `source: prosthesis_subprocess` @ `2026-12-21T09:42:30Z`; `TECH_FORMAL_EXECUTE_PROCESS: APTO`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `formal_evidence_detail: verify-process-integrity: OK`; `notes: handoff-git-apto` |
| Evidencia runtime (session) | prompt: `source: prosthesis_subprocess`; R1/R2 **APTO**; notes `handoff-git-apto` |
| KM (`docs/todos/**`) | porcelain sin paths `docs/todos/**`; sin seeds ilegítimas Tekton/Argos/Dédalo → **APTO** |
| Oráculos | MCP `run_check` `SddIA/target/release/sddia-qa` `run-cargo-test -- -p sw-cycle-persist --lib check_open_acs` → **8 passed; 0 failed**. Custodia Tekton `execution.md` coherente |

**Síntesis:** Evidence Bridge R1/R2 + KM R3 en verde. AC-1…AC-5 cumplidos (helper token-estricto + predicado + vacunas + oráculo `--lib`). Sin `blocking_findings`. `validated_*_sha` / `diff_digest` **no inventados**.

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` machine @ `2026-12-21T09:42:30Z` `source: prosthesis_subprocess`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`. Session prompt: APTO. (Bloque precursor Tekton @ `09:42:29Z` tenía `TECH_FORMAL_EXECUTE_PROCESS: NO_APTO` / `formal_execute_process: false` — **superseded** por prótesis; no se usa como veredicto final.) |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque prótesis (`git_manager_invoked: true`; notes `handoff-git-apto`). MCP `git_status` live: `M …/check_open_acs.rs` + `?? docs/fixes/aut-313/` + observacional `?? docs/audits/AUT-313.md`; sin paths `docs/todos/**` |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Auditoría **solo** `docs/todos/**`: sin writes KM ilegítimos en superficie de entrega. Cumulo / `Kaizen_Alert_Required` no requeridos. Forja Core ≠ este check |

### Criterios de aceptación

| ID | Criterio | Resultado | Evidencia |
|----|----------|-----------|-----------|
| AC-1 | Con `global: APTO`, prosa en `non_blocking_findings` con check ID como token/prefijo acotado exime ese check de `open` | **APTO** | `finding_covers_check_id` + predicado; test `aut313_prose_finding_exempts_check_with_global_apto` |
| AC-2 | Sin falso positivo por subcadena (`AC-1`≠`AC-10`; `foo`≠`foobar`) | **APTO** | Fronteras `[A-Za-z0-9_-]`; tests `aut313_substring_does_not_false_positive_ac1_vs_ac10` + matriz T6 |
| AC-3 | Bare AUT-274 y denegación sin `global: APTO` conservados | **APTO** | `aut313_bare_foo_regression_aut274` + `aut313_prose_does_not_exempt_without_global_apto` + 3 tests previos |
| AC-4 | Cambios limitados a `check_open_acs` (+ helper/tests); sin `plan.md` | **APTO** | Superficie código = un fichero; `DOC_PLAN: N/A` (blueprint N/A en spec) |
| AC-5 | `cargo test -p sw-cycle-persist --lib` filtro `check_open_acs` 100 % verde | **APTO** | Argos MCP: `8 passed; 0 failed` |

### Documentación / oráculos / gate

| Check | Veredicto | Nota |
|-------|-----------|------|
| `DOC_SPEC` / `DOC_IMPLEMENTATION` / `DOC_EXECUTION` | **APTO** | Presentes bajo `docs/fixes/aut-313/` |
| `DOC_PLAN` | **N/A** | Spec: parche local sin blueprint; no se materializa `plan.md` |
| `ORACLE_CUSTODY_CHAIN` | **APTO** | Tekton `execution.md` (8/8) + re-run Argos MCP `sddia-qa` (8/8) |
| `CODE_TOUCHPOINT_PRESENT` | **APTO** | Helper D1 + predicado D2 + tests T1–T6 en `check_open_acs.rs` |
| `BRANCH_WORKTREE_ALIGN` | **APTO** | `.git/HEAD` → `refs/heads/fix/aut-313` ≡ prompt / docs |
| `F3_TECH_GATE` | **APTO** | Proxy `TECH_FORMAL_EXECUTE_PROCESS` APTO + oráculo `--lib` verde |

## git_changes

Fuente: MCP `git_status` (git-manager) sesión Argos. **Sin inventar** `validated_*_sha` / `diff_digest`.

```text
 M SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/check_open_acs.rs
?? docs/audits/AUT-313.md
?? docs/fixes/aut-313/
```

**Superficie de entrega:**

- `…/sw-cycle-persist/src/ops/check_open_acs.rs` — helper token-estricto + predicado + tests AUT-313
- `docs/fixes/aut-313/` — persist_ref (+ este `validacion.md`)

**Observacional:** `?? docs/audits/AUT-313.md` (fuera de touchpoints locked; no bloquea).

**KM:** ningún path `docs/todos/**` en superficie → `RBAC_AUTHORING_KM_POLICY: APTO`.

## branch

| Campo | Valor |
|-------|-------|
| branch_name | `fix/aut-313` |
| Origen | prompt runtime / `objectives.md` / `spec.md` / `implementation.md` / `execution.md` / `.git/HEAD` |
| Alineación | inject ≡ ref local ≡ docs |
| validated_* SHAs | **no materializados** — no inventados |

## Hallazgos no bloqueantes

1. `VALIDATED_SHAS_NOT_MATERIALIZED` — sin tip SHAs live de cápsula en sesión Argos.
2. `OBS_DOCS_AUDITS_AUT_313_UNTRACKED` — `docs/audits/AUT-313.md` untracked; no es touchpoint del fix.
3. `TEKTON_BRIDGE_PRECURSOR_FORMAL_NO_APTO_SUPERSEDED` — bloque machine Tekton previo con formal NO_APTO; veredicto R1 toma el bloque `prosthesis_subprocess` (APTO).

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

**ok** — `APTO`. Evidence Bridge (`prosthesis_subprocess`) R1/R2 y KM R3 en verde; AC-1…AC-5 con `finding_covers_check_id` fail-closed y oráculo `check_open_acs` 8/8.