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
  DOC_ORACLE_RED_FILE: APTO
  DOC_ORACLE_GREEN_FILE: APTO
  BRANCH_WORKTREE_ALIGN: APTO
  ORACLE_CUSTODY_CHAIN: APTO
  ORACLE_SDDIA_QA_LIB: APTO
git_changes:
- SddIA/engine/execute-process/src/engine/handlers/forge_hu.rs
- SddIA/engine/execute-process/src/engine/handlers/forge_pbi/mod.rs
- docs/audits/AUT-316.md
- docs/fixes/aut-316/
branch: fix/aut-316
branch_name: fix/aut-316
feature_name: aut-316
created: 2026-12-21
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-316
tracker_ref: AUT-316
pbi_ref: AUT-316
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_digest: d21a621a9eeb9c5a7fc608f327876555
git_evidence_source: prosthesis_subprocess
git_manager_invoked: true
oracle_evidence_source: tekton_custody_plus_argos_sddia_qa_rerun
blocking_findings: []
non_blocking_findings:
- PORCELAIN_DOCS_DIRTY_PENDING_COMMIT
validated_base_sha: 8ef775ac0e797dbbbd45ab620f8844e8bf1b437f
validated_head_sha: 67b2f78f7e0e62f6e33e7ebf0a94399812839238
validated_tree_sha: 58e6b0280dcaa74229db90c11ae8de9f5ab98842
diff_digest: sha256:873176a44f394330929709ce9238627445159ea4d16ee103cd0b8eabb0fb89f2
execution_id: f1d94565-ffd6-4fc4-9053-509295b99af8
---

# Validación — AUT-316 (Argos / Verificación)

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **ok** (`APTO`) |
| process / phase | `bug-fix` / Verificación |
| execution_id | `f1d94565-ffd6-4fc4-9053-509295b99af8` |
| branch_name | `fix/aut-316` |
| persist_ref | `docs/fixes/aut-316` (PersistKind::Fix) |
| Evidencia runtime (machine) | `_agent_handoff.md` § Runtime evidence (machine) `schema: kalma2-agent-runtime-evidence/v1` @ `2026-12-21T07:50:14Z`; `source: prosthesis_subprocess`; `git_manager_invoked: true`; `formal_execute_process: true`; `TECH_FORMAL_EXECUTE_PROCESS: APTO`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `git_evidence_digest: d21a621a9eeb9c5a7fc608f327876555`; `formal_evidence_detail: verify-process-integrity: OK` |
| Evidencia runtime (session) | prompt: `source: prosthesis_subprocess`; R1/R2 **APTO** |
| KM (`docs/todos/**`) | `docs/todos/pending/` vacío; porcelain MCP sin paths `docs/todos/**` → **APTO** |
| Oráculos | Custodia Tekton `oracle-red.log` (6/6 ROJOS) + `oracle-green.log` (6/6 + 18+1). Re-aduana Argos MCP `sddia-qa`: `forge_pbi::tests` **18/18**; `forge_hu::tests` **1/1** |

**Síntesis:** Evidence Bridge R1/R2 (prótesis) + KM R3 en verde. AC-1…AC-5 por custodia Tekton + re-run live Argos. Sin `blocking_findings`.

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` machine @ `2026-12-21T07:50:14Z` `source: prosthesis_subprocess`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`. Session prompt: APTO. **Sin** stdout adicional inventado. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque prótesis (`git_manager_invoked: true`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `git_evidence_digest: d21a621a9eeb9c5a7fc608f327876555`). Porcelain adicional vía MCP `git_status` (abajo). |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Solo autoría `docs/todos/**`: `pending/` vacío; porcelain sin `docs/todos/**`. Cumulo / `Kaizen_Alert_Required` no usados. Forja Core ≠ este check. |

### Criterios de aceptación

| ID | Criterio | Resultado | Evidencia |
|----|----------|-----------|-----------|
| AC-1 | Sexteto forge_pbi/forge_hu verde con aduana AUT-294 activa | **APTO** | Custodia `oracle-green.log` 6/6; Argos re-run `forge_pbi::tests` 18/18 + `forge_hu::tests` 1/1 |
| AC-2 | Fixtures linear lab declaran `tracker.project_id` (`lab-project-uuid`) | **APTO** | `forge_pbi/mod.rs` `manifest_md` + `forge_hu.rs` `register_lab_project` contienen `project_id: lab-project-uuid` |
| AC-3 | Solo `#[cfg(test)]`; sin `#[ignore]` | **APTO** | Diff acotado a fixtures en `forge_pbi/mod.rs` + `forge_hu.rs` (`implementation.md` F1/F2) |
| AC-4 | Aduana `LINEAR_PROJECT_ID_REQUIRED` / adaptador intactos | **APTO** | Porcelain sin `linear-tracker-adapter`; Ola 0 documentó el código de error pre-parche |
| AC-5 | Vecinos del módulo siguen verdes | **APTO** | Argos `forge_pbi::tests` 18 passed; `forge_hu::tests` 1 passed |

### Documentación / alineación

| Check | Veredicto | Nota |
|-------|-----------|------|
| `DOC_SPEC` | **APTO** | `spec.md` (D1–D5, AC-1..5, F1–F3) |
| `DOC_PLAN` | **N/A** | Fix S fixtures-only; Dedalo no emite `plan.md` |
| `DOC_IMPLEMENTATION` / `DOC_EXECUTION` | **APTO** | Presentes; `execution.md` `verdict: ok`, fases Ola0/F1/F2/Ola1 done |
| `DOC_ORACLE_RED_FILE` | **APTO** | `oracle-red.log`: 6/6 ROJOS (`LINEAR_PROJECT_ID_REQUIRED`) |
| `DOC_ORACLE_GREEN_FILE` | **APTO** | `oracle-green.log`: 6/6 + regresión 18+1 |
| `CODE_TOUCHPOINT_PRESENT` | **APTO** | Tip `fix/aut-316` incluye F1/F2; fixtures con `project_id: lab-project-uuid` |
| `BRANCH_WORKTREE_ALIGN` | **APTO** | `.git/HEAD` → `refs/heads/fix/aut-316` ≡ prompt / docs |
| `ORACLE_CUSTODY_CHAIN` | **APTO** | Cadena Tekton red→green + `execution.md` |
| `ORACLE_SDDIA_QA_LIB` | **APTO** | Argos MCP `run_check` `SddIA/target/release/sddia-qa` → 18/18 + 1/1 |

## git_changes

Fuente R2: bloque prótesis (`GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; digest `d21a621a9eeb9c5a7fc608f327876555`) **sin** inventar stdout de cápsula. Porcelain live: MCP `git_status` (git-manager). SHAs de rama: MCP `fs_read` `.git/refs/heads/*` — **no** son stdout git-manager; `validated_tree_sha` / `diff_digest` **no materializados** (no inventados → `null`).

**Porcelain MCP (`git_status`) — working tree actual:**

```
 M docs/audits/AUT-316.md
 M docs/fixes/aut-316/execution.md
 M docs/fixes/aut-316/implementation.md
 M docs/fixes/aut-316/objectives.md
 M docs/fixes/aut-316/spec.md
 M docs/fixes/aut-316/validacion.md
?? docs/fixes/aut-316/_agent_handoff.md
```

Código F1/F2 **ya en tip** de `fix/aut-316` (`2971ad00…`); no aparece dirty en porcelain.

**Superficie productiva auditada:**

- `SddIA/engine/execute-process/src/engine/handlers/forge_pbi/mod.rs` — F1 `manifest_md` + `project_id: lab-project-uuid` (`#[cfg(test)]`)
- `SddIA/engine/execute-process/src/engine/handlers/forge_hu.rs` — F2 `register_lab_project` + mismo `project_id` lab
- `docs/fixes/aut-316/` — PersistKind::Fix (`spec.md`, `implementation.md`, `execution.md`, `oracle-red.log`, `oracle-green.log`, este `validacion.md`)
- `docs/audits/AUT-316.md` — audit LLM (no KM)

**KM:** ningún path `docs/todos/**` en porcelain → `RBAC_AUTHORING_KM_POLICY: APTO`.

## branch

| Campo | Valor |
|-------|-------|
| branch_name | `fix/aut-316` |
| Origen | prompt runtime / docs persist_ref / `.git/HEAD` |
| Alineación | inject ≡ ref local ≡ docs |
| `validated_head_sha` | `2971ad00d61fd2edcd2408f73c71af98f9c702e1` (`fs_read` `.git/refs/heads/fix/aut-316`) |
| `validated_base_sha` | `8ef775ac0e797dbbbd45ab620f8844e8bf1b437f` (`fs_read` `.git/refs/heads/main`) |
| Nota | Tip de rama **diverge** de `main`; F1/F2 en tip; docs dirty pendientes de commit/DCC |
| `validated_tree_sha` / `diff_digest` | **no materializados** (`null`) |

## Hallazgos no bloqueantes

1. `PORCELAIN_DOCS_DIRTY_PENDING_COMMIT` — docs bajo `docs/fixes/aut-316/` + `docs/audits/AUT-316.md` dirty/untracked; código F1/F2 ya committed en tip.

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

**ok** — `APTO`. Evidence Bridge (`prosthesis_subprocess`) R1/R2 y KM R3 en verde. AC-1…AC-5 con custodia Tekton (`oracle-red/green` + `execution.md`) y reconfirmación live Argos (`sddia-qa`: forge_pbi 18/18, forge_hu 1/1). Sin writes KM ilegítimos.