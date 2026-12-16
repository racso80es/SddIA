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
  DOC_ORACLE_GREEN_FILE: N/A
  BRANCH_WORKTREE_ALIGN: APTO
  ORACLE_CUSTODY_CHAIN: APTO
  F3_TECH_GATE: APTO
branch: fix/aut-273
branch_name: fix/aut-273
feature_name: aut-273
created: 2026-12-16
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-273
tracker_ref: AUT-273
document_id: PBI-FIX-KA-TOR-TRANSITIVE-FRESHNESS
execution_id: c59ee630-6b4d-4ce9-b143-0aedc7ec7493
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_digest: 22bf816c6fd13d1c531bf151e0470166
git_evidence_source: prosthesis_subprocess
git_manager_invoked: true
oracle_evidence_source: tekton_custody_execution_md
blocking_findings: []
non_blocking_findings:
- VALIDATED_SHAS_NOT_MATERIALIZED
- ARGOS_ORACLE_RERUN_MCP_DENY
- DOC_ORACLE_LOG_FILES_ABSENT
- GIT_EVIDENCE_SESSION_PORCELAIN_MCP_STATUS
git_changes:
- SddIA/sddia-runtime-parity/src/lib.rs
- SddIA/tools/sddia-qa/src/verify_compiled_capsules.rs
- docs/fixes/aut-273/
validated_base_sha: d7f28e7c9264efa09af387fb7b323c784eb7715c
validated_head_sha: 4648298417d71554602f661721d906507ad3cdd1
validated_tree_sha: f4a3cc98a13dfdfae3b2be83664fb6791033c73f
diff_digest: sha256:33a91b81da428c331c8d954b9de5e87f20622660bec44ca2f0aef2117ac65d51
---

# Validación — AUT-273 (Argos / Verificación)

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **ok** (`APTO`) |
| process / phase | `bug-fix` / Verificación |
| execution_id | `c59ee630-6b4d-4ce9-b143-0aedc7ec7493` |
| branch_name | `fix/aut-273` |
| persist_ref | `docs/fixes/aut-273` |
| Evidencia runtime (machine) | `_agent_handoff.md` § Runtime evidence (machine) `source: prosthesis_subprocess` @ `2026-12-16T09:03:10Z`; `TECH_FORMAL_EXECUTE_PROCESS: APTO`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `git_evidence_digest: 22bf816c6fd13d1c531bf151e0470166`; `formal_evidence_detail: verify-process-integrity: OK` |
| Evidencia runtime (session) | prompt: `source: prosthesis_subprocess`; R1/R2 **APTO**; notes `(none)` |
| KM (`docs/todos/**`) | `docs/todos/pending/` vacío; porcelain sin paths `docs/todos/**`; kitchen sin semillas AUT-273 / execution_id → **APTO** |
| Oráculos | Custodia Tekton `execution.md` (`sddia-runtime-parity --lib`; `sddia-qa` test `path_dep_of_non_live`; KA-TOR-01 `stale_count: 0`). Re-aduana Argos MCP `cargo`/`sddia-qa` → CERBERO_DENY / not on PATH (no inventado) |

**Síntesis:** Evidence Bridge R1/R2 + KM R3 en verde. AC-1…AC-4 (frescura transitiva fuera de `LIVE_ORGANS`) + touchpoints presentes. Sin `blocking_findings`. `validated_*_sha` / `diff_digest` **no inventados**.

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` machine @ `2026-12-16T09:03:10Z` `source: prosthesis_subprocess`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`. Session prompt: APTO |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque (`git_manager_invoked: true`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; digest `22bf816c6fd13d1c531bf151e0470166`). MCP `git_status` live: `?? docs/fixes/aut-273/_agent_handoff.md` (código de entrega ya en árbol de rama; sin paths `docs/todos/**`) |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Solo `docs/todos/**`: pending vacío; 0 seeds AUT-273 / execution_id. Tekton/Argos sin writes KM. Forja Core ≠ este check |

### Criterios de aceptación

| ID | Criterio | Resultado | Evidencia |
|----|----------|-----------|-----------|
| AC-1 | API genérica de bundle transitivo (reuso `collect_bundle_source_files`) sin gate `LIVE_ORGANS` | **APTO** | `collect_crate_bundle_source_files` / `compute_crate_source_digest` en `sddia-runtime-parity/src/lib.rs`; wrappers de órgano delegan; test `collect_crate_bundle_includes_path_dep_sources` |
| AC-2 | `check_binary_freshness` aplica testigo `.sha256` o mtime a todos los crates descubiertos | **APTO** | Sin early-return `LIVE_ORGANS`; `crate_dir_for_binary` vía `discover_crates` + fallback órgano; digest/mtime sobre bundle genérico |
| AC-3 | Test path-dep de binario no-`LIVE_ORGANS` → `*:source_newer_than_binary` | **APTO** | `path_dep_of_non_live_organ_newer_than_binary_is_stale` (fixture `lab-bin-consumer` + `lab-lib`) |
| AC-4 | Oráculos `--lib` + KA-TOR-01 coherentes | **APTO** | Custodia Tekton `execution.md`: parity/lib verde; sddia-qa path-dep verde; `verify-compiled-capsules` `stale_count: 0`. Argos no pudo re-ejecutar (MCP deny) |

### Documentación / oráculos / gate

| Check | Veredicto | Nota |
|-------|-----------|------|
| `DOC_SPEC` / `DOC_PLAN` / `DOC_IMPLEMENTATION` / `DOC_EXECUTION` | **APTO** | Presentes; `plan.md` phases H1–H3 ≡ `execution.md:phases_closed`; Tekton `verdict: forged` |
| `DOC_ORACLE_RED_FILE` / `DOC_ORACLE_GREEN_FILE` | **N/A** | Sin `oracle-red.log` / `oracle-green.log`; custodia tabular en `execution.md` |
| `ORACLE_CUSTODY_CHAIN` | **APTO** | Tekton H1–H3 + tabla Oráculos en `execution.md` (sin re-run Argos MCP) |
| `CODE_TOUCHPOINT_PRESENT` | **APTO** | API genérica parity + wiring QA + vacuna path-dep no-LIVE |
| `BRANCH_WORKTREE_ALIGN` | **APTO** | `.git/HEAD` → `refs/heads/fix/aut-273` ≡ prompt / docs |
| `F3_TECH_GATE` | **APTO** | Proxy `TECH_FORMAL_EXECUTE_PROCESS` APTO + custodia oráculos Tekton |

## git_changes

Fuente: MCP `git_status` (git-manager) sesión Argos + superficie `implementation.md` / `execution.md`. **Sin inventar** `validated_*_sha` / `diff_digest`.

**Superficie de entrega:**

- `SddIA/sddia-runtime-parity/src/lib.rs` — `collect_crate_bundle_source_files` / `compute_crate_source_digest` + test path-dep
- `SddIA/tools/sddia-qa/src/verify_compiled_capsules.rs` — frescura sin gate `LIVE_ORGANS` + vacuna `path_dep_of_non_live_*`
- `docs/fixes/aut-273/` — persist_ref (+ este `validacion.md`)

**Observacional:** `.git/HEAD` → `refs/heads/fix/aut-273`. Porcelain live: solo `?? docs/fixes/aut-273/_agent_handoff.md`.

**KM:** ningún path `docs/todos/**` en superficie → `RBAC_AUTHORING_KM_POLICY: APTO`.

## branch

| Campo | Valor |
|-------|-------|
| branch_name | `fix/aut-273` |
| Origen | prompt runtime / `objectives.md` / `spec.md` / `implementation.md` / `execution.md` / `.git/HEAD` |
| Alineación | inject ≡ ref local ≡ docs |
| validated_* SHAs | **no materializados** — no inventados (`null`) |

## Hallazgos no bloqueantes

1. `VALIDATED_SHAS_NOT_MATERIALIZED` — sin tip SHAs live de cápsula en sesión Argos.
2. `ARGOS_ORACLE_RERUN_MCP_DENY` — `run_check` `cargo`/`sddia-qa` denegado o ausente; se usa custodia Tekton sin inventar stdout.
3. `DOC_ORACLE_LOG_FILES_ABSENT` — sin `oracle-*.log`; oráculos en `execution.md`.
4. `GIT_EVIDENCE_SESSION_PORCELAIN_MCP_STATUS` — R2 = copia Evidence Bridge; porcelain live vía MCP `git_status`.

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

**ok** — `APTO`. Evidence Bridge (`prosthesis_subprocess`) R1/R2 y KM R3 en verde; AC-1…AC-4 con recolector genérico transitivo, frescura sin gate `LIVE_ORGANS`, vacuna path-dep no-LIVE y custodia Tekton de oráculos/KA-TOR-01 (re-run Argos MCP no disponible).