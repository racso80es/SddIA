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
branch: fix/aut-270
branch_name: fix/aut-270
feature_name: aut-270
created: 2026-12-16
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-270
tracker_ref: AUT-270
document_id: PBI-FIX-AUT-270-DA2-ROLLUP-PATH
execution_id: 1495d4cb-c987-4c7a-a3f5-e9f30d6693d7
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_digest: fa0266890d7b2e66736535e742ab17c4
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
- SddIA/tools/sddia-qa/src/lib.rs
- SddIA/tools/sddia-qa/src/telemetry_rollup.rs
- SddIA/tools/sddia-qa/src/telemetry_session_close.rs
- SddIA/tools/sddia-qa/src/rollup_path.rs
- docs/audits/AUT-270.md
- docs/fixes/aut-270/
validated_base_sha: 8cd1101356a67b4473c89544619399d82161f835
validated_head_sha: ebbb5f9407f7e3cd645129a8843a31883131ab1e
validated_tree_sha: 7d3b971070b631f3a4d356ade576f41e4b4088d1
diff_digest: sha256:a185b9f689a9464c1b462bcffff60fa6cc064f3915a9a46a1b600bdf36270ad8
---

# Validación — AUT-270 (Argos / Verificación)

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **ok** (`APTO`) |
| process / phase | `bug-fix` / Verificación |
| execution_id | `1495d4cb-c987-4c7a-a3f5-e9f30d6693d7` |
| branch_name | `fix/aut-270` |
| persist_ref | `docs/fixes/aut-270` |
| Evidencia runtime (machine) | `_agent_handoff.md` § Runtime evidence (machine) `source: prosthesis_subprocess` @ `2026-12-16T06:21:52Z`; `TECH_FORMAL_EXECUTE_PROCESS: APTO`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `git_evidence_digest: fa0266890d7b2e66736535e742ab17c4`; `formal_evidence_detail: verify-process-integrity: OK` |
| Evidencia runtime (session) | prompt: `source: prosthesis_subprocess`; R1/R2 **APTO**; notes `(none)` |
| KM (`docs/todos/**`) | `docs/todos/pending/` vacío; porcelain sin paths `docs/todos/**`; sin semillas AUT-270 / execution_id bajo KM → **APTO** |
| Oráculos | Custodia Tekton `execution.md` (`sddia-qa --lib` 45 passed; `aut270_*` citados; seal `sddia-qa` count_ok 1; KA-TOR-01 stale_count 0). Re-aduana Argos MCP `cargo` → CERBERO_DENY (no inventado) |

**Síntesis:** Evidence Bridge R1/R2 + KM R3 en verde. AC-1…AC-4 (DA-2 `rollup_path`) + touchpoints presentes. Sin `blocking_findings`. `validated_*_sha` / `diff_digest` **no inventados**.

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` machine @ `2026-12-16T06:21:52Z` `source: prosthesis_subprocess`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`. Session prompt: APTO |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque (`git_manager_invoked: true`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; digest `fa0266890d7b2e66736535e742ab17c4`). MCP `git_status` live: `M` `lib.rs`, `telemetry_rollup.rs`, `telemetry_session_close.rs`; `?? rollup_path.rs`; `?? docs/audits/AUT-270.md`; `?? docs/fixes/aut-270/` |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Solo `docs/todos/**`: pending vacío; 0 seeds AUT-270 / execution_id. Tekton/Argos/Dédalo sin writes KM. Forja Core ≠ este check |

### Criterios de aceptación

| ID | Criterio | Resultado | Evidencia |
|----|----------|-----------|-----------|
| AC-1 | `rollup_path` bajo repo serializa relativo (`path_for_json`), sin host absoluto | **APTO** | `rollup_path_for_json` en `rollup_path.rs`; cableado en `telemetry_rollup.rs` (modo diario) y `telemetry_session_close.rs`; vacuna `aut270_absolute_under_repo_is_relative_and_filename_within_budget` |
| AC-2 | Claves `rollup_path` anidadas relativizadas; fuera de repo → omitidas | **APTO** | `relativize_rollup_path_fields`; vacunas `aut270_outside_repo_and_windows_drive_are_dropped` + `aut270_nested_rollup_path_under_repo_is_rewritten` |
| AC-3 | Basename rollup/stdout test `<= 128` bytes | **APTO** | `FILENAME_BUDGET = 128` en tests `aut270_*` |
| AC-4 | Oráculos `--lib` + sellado KA-TOR-01 | **APTO** | Custodia Tekton `execution.md`: `sddia-qa --lib` 45/0; seal count_ok 1; `verify-compiled-capsules` stale_count 0. Argos no pudo re-ejecutar `cargo` (CERBERO_DENY) |

### Documentación / oráculos / gate

| Check | Veredicto | Nota |
|-------|-----------|------|
| `DOC_SPEC` / `DOC_PLAN` / `DOC_IMPLEMENTATION` / `DOC_EXECUTION` | **APTO** | Presentes; `plan.md` phases H1–H3 ≡ `tasks.md` / `execution.md:phases_closed`; `verdict: ok` |
| `DOC_ORACLE_RED_FILE` / `DOC_ORACLE_GREEN_FILE` | **N/A** | Sin `oracle-red.log` / `oracle-green.log`; custodia tabular en `execution.md` |
| `ORACLE_CUSTODY_CHAIN` | **APTO** | Tekton H1–H3 + tabla Oráculos en `execution.md` (sin re-run Argos MCP) |
| `CODE_TOUCHPOINT_PRESENT` | **APTO** | `mod rollup_path` en `lib.rs`; helpers + uso en composition roots diario/session-close |
| `BRANCH_WORKTREE_ALIGN` | **APTO** | `.git/HEAD` → `refs/heads/fix/aut-270` ≡ prompt / docs |
| `F3_TECH_GATE` | **APTO** | Proxy `TECH_FORMAL_EXECUTE_PROCESS` APTO + custodia oráculos Tekton |

## git_changes

Fuente: MCP `git_status` (git-manager) sesión Argos + superficie `implementation.md` / `execution.md`. **Sin inventar** `validated_*_sha` / `diff_digest`.

**Superficie de entrega:**

- `SddIA/tools/sddia-qa/src/rollup_path.rs` — helper DA-2 + vacunas `aut270_*`
- `SddIA/tools/sddia-qa/src/lib.rs` — `pub mod rollup_path`
- `SddIA/tools/sddia-qa/src/telemetry_rollup.rs` — `rollup_path` relativo + belt
- `SddIA/tools/sddia-qa/src/telemetry_session_close.rs` — `rollup_path` relativo + belt anidado
- `docs/audits/AUT-270.md` — auditoría LLM (no KM)
- `docs/fixes/aut-270/` — persist_ref (+ este `validacion.md`)

**Observacional:** `.git/HEAD` → `refs/heads/fix/aut-270`.

**KM:** ningún path `docs/todos/**` en superficie → `RBAC_AUTHORING_KM_POLICY: APTO`.

## branch

| Campo | Valor |
|-------|-------|
| branch_name | `fix/aut-270` |
| Origen | prompt runtime / `objectives.md` / `spec.md` / `implementation.md` / `execution.md` / `.git/HEAD` |
| Alineación | inject ≡ ref local ≡ docs |
| validated_* SHAs | **no materializados** — no inventados |

## Hallazgos no bloqueantes

1. `VALIDATED_SHAS_NOT_MATERIALIZED` — sin tip SHAs live de cápsula en sesión Argos.
2. `ARGOS_ORACLE_RERUN_MCP_DENY` — `run_check` `cargo` denegado por Cerbero; se usa custodia Tekton sin inventar stdout.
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

**ok** — `APTO`. Evidence Bridge (`prosthesis_subprocess`) R1/R2 y KM R3 en verde; AC-1…AC-4 con relativización DA-2 de `rollup_path` (helper + composition roots), vacunas `aut270_*` y custodia Tekton de oráculos/sellado (re-run Argos MCP no disponible).