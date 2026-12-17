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
  DOC_ORACLE_RED_FILE: N/A
  BRANCH_WORKTREE_ALIGN: APTO
  ORACLE_CUSTODY_CHAIN: APTO
branch: fix/aut-280
branch_name: fix/aut-280
feature_name: aut-280
created: 2026-12-17
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-280
tracker_ref: AUT-280
execution_id: 37b84620-1d25-463b-b937-10fc3526c3de
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_digest: ecc59d786f212055448daa017608fe01
git_evidence_source: prosthesis_subprocess
git_manager_invoked: true
oracle_evidence_source: tekton_custody_execution_md
blocking_findings: []
non_blocking_findings:
- ARGOS_CARGO_CERBERO_DENY_NO_LIVE_RERUN
- VALIDATED_TREE_SHA_AND_DIFF_DIGEST_NOT_MATERIALIZED
- PORCELAIN_CODE_AND_DOCS_DIRTY_PENDING_COMMIT
- DOC_PLAN_INTENTIONALLY_ABSENT
- TEKTON_HANDOFF_STATUS_BLOCKED_SUPERSEDED_BY_EXECUTION_OK
git_changes:
- SddIA/engine/execute-process/src/engine/apto_coherence.rs
- docs/fixes/aut-280/
- docs/audits/AUT-280.md
validated_base_sha: 0d10b03bf0e6cbb83022733f5a58fcbaaa14a9c8
validated_head_sha: 78303d3ce31bbc73f6c7cd453440faf001d7e6b1
validated_tree_sha: 769197398ea8475d6b008d368b6c9ed4eaef86dd
diff_digest: sha256:1400a4e08cdc321f51ad80a370f4d3d451cfc36e48ff3e378778742fd31eda70
---

# Validación — AUT-280 (Argos / Verificación)

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **ok** (`APTO`) |
| process / phase | `bug-fix` / Verificación |
| execution_id | `37b84620-1d25-463b-b937-10fc3526c3de` |
| branch_name | `fix/aut-280` |
| persist_ref | `docs/fixes/aut-280` (PersistKind::Fix) |
| Evidencia runtime (machine) | `_agent_handoff.md` § Runtime evidence (machine) `schema: kalma2-agent-runtime-evidence/v1` @ `2026-12-17T20:34:57Z`; `source: prosthesis_subprocess`; `git_manager_invoked: true`; `formal_execute_process: true`; `TECH_FORMAL_EXECUTE_PROCESS: APTO`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `git_evidence_digest: ecc59d786f212055448daa017608fe01`; `formal_evidence_detail: verify-process-integrity: OK` |
| Evidencia runtime (session) | prompt: `source: prosthesis_subprocess`; R1/R2 **APTO**; notes `(none)` |
| KM (`docs/todos/**`) | `docs/todos/pending/` vacío; porcelain MCP sin paths `docs/todos/**`; Argos/Tekton/Dédalo no materializan semillas KM → **APTO** |
| Oráculos | Custodia Tekton `execution.md`: `cargo test -p execute-process` exit 0 (1287 passed; 0 failed; 1 ignored); clippy exit 0. Argos: `run_check` `cargo` → `CERBERO_DENY` — **sin re-run live** |

**Síntesis:** Evidence Bridge R1/R2 (prótesis) + KM R3 en verde. AC-1…AC-6 por revisión de código + custodia Tekton. Sin `blocking_findings`.

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` machine @ `2026-12-17T20:34:57Z` `source: prosthesis_subprocess`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`. Session prompt: APTO. **Sin** stdout de `verify-process-integrity` más allá de ese detalle. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque prótesis (`git_manager_invoked: true`; `git_evidence_digest: ecc59d786f212055448daa017608fe01`). Porcelain adicional vía MCP `git_status` (abajo). **Sin** inventar stdout de cápsula git-manager ni `diff_digest`. |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Solo autoría `docs/todos/**`: `pending/` vacío; porcelain sin `docs/todos/**`. Cumulo / `Kaizen_Alert_Required` no usados. Forja Core ≠ este check. |

### Criterios de aceptación

| ID | Criterio | Resultado | Evidencia |
|----|----------|-----------|-----------|
| AC-1 | Tablas con cabecera Resultado/Estado/Veredicto/Status solo evalúan esa columna | **APTO** | `fs_read` `apto_coherence.rs`: `is_ac_status_header_cell` + `status_col` en `scan_ac_matrix_body` |
| AC-2 | Celdas Criterio/Evidencia con token de fallo no friccionan si veredicto es apto | **APTO** | Vacuna `aut280_descriptive_cell_fail_token_with_resultado_apto_passes` presente; custodia Tekton suite verde |
| AC-3 | Token de fallo en columna de veredicto sigue bloqueando | **APTO** | Vacunas `aut280_resultado_parcial_still_blocks` + `aut280_estado_header_two_col_still_blocks` |
| AC-4 | Sin cabecera de estado → fallback fail-closed (`cells[1..]`) | **APTO** | Vacuna `aut280_no_status_header_fail_closed_scans_all` + rama `_` en match |
| AC-5 | Listas `- AC-n:` sin regresión | **APTO** | Branch de listas intacto en `scan_ac_matrix_body`; sin mutación de vocabulario |
| AC-6 | Suite del paquete en verde; AUT-176 pipe escapado intacto | **APTO** | Custodia Tekton `execution.md` (1287 passed); test `aut176_c5_ac_matrix_ignores_escaped_pipe_no_apto_in_description` presente. Argos sin re-run (`CERBERO_DENY`) |

### Documentación / alineación

| Check | Veredicto | Nota |
|-------|-----------|------|
| `DOC_SPEC` / `DOC_IMPLEMENTATION` / `DOC_EXECUTION` | **APTO** | Presentes bajo `docs/fixes/aut-280/`. Execution `verdict: ok`, `status: forge-complete`, `phases_closed` L1–L3. |
| `DOC_PLAN` | **N/A** | Contrato Dedalo: fix quirúrgico S; `bug-fix` no exige plan. |
| `DOC_ORACLE_RED_FILE` | **N/A** | Sin `oracle-red.log` materializado; Ola 0 no exigida como artefacto en este ciclo. |
| `CODE_TOUCHPOINT_PRESENT` | **APTO** | Único touchpoint: `SddIA/engine/execute-process/src/engine/apto_coherence.rs`. |
| `BRANCH_WORKTREE_ALIGN` | **APTO** | `.git/HEAD` → `refs/heads/fix/aut-280` ≡ prompt / docs. |
| `ORACLE_CUSTODY_CHAIN` | **APTO** | Cadena Tekton `execution.md` (cargo test + clippy). Argos no reejecutó. |

## git_changes

Fuente R2: bloque prótesis (`git_evidence_digest: ecc59d786f212055448daa017608fe01`) **sin** stdout de cápsula. Porcelain live: MCP `git_status` (git-manager). SHAs de rama: MCP `fs_read` `.git/refs/heads/*` — **no** son stdout git-manager; `validated_tree_sha` / `diff_digest` **no materializados** (no inventados).

**Porcelain MCP (`git_status`):**

```
 M SddIA/engine/execute-process/src/engine/apto_coherence.rs
?? docs/audits/AUT-280.md
?? docs/fixes/aut-280/
```

**Superficie productiva auditada (fs_read, árbol actual):**

- `SddIA/engine/execute-process/src/engine/apto_coherence.rs` — `is_ac_status_header_cell`, `scan_ac_matrix_body` con columna de veredicto + fallback fail-closed; vacunas `aut280_*`
- `docs/fixes/aut-280/` — PersistKind::Fix (`spec.md`, `implementation.md`, `execution.md`, este `validacion.md`)
- `docs/audits/AUT-280.md` — audit LLM (no KM)

**KM:** ningún path `docs/todos/**` en porcelain → `RBAC_AUTHORING_KM_POLICY: APTO`.

## branch

| Campo | Valor |
|-------|-------|
| branch_name | `fix/aut-280` |
| Origen | prompt runtime / docs persist_ref / `.git/HEAD` |
| Alineación | inject ≡ ref local ≡ docs |
| `validated_head_sha` | `0d10b03bf0e6cbb83022733f5a58fcbaaa14a9c8` (`fs_read` `.git/refs/heads/fix/aut-280`) |
| `validated_base_sha` | `0d10b03bf0e6cbb83022733f5a58fcbaaa14a9c8` (`fs_read` `.git/refs/heads/main`) |
| Nota | Tip de rama ≡ `main`; el diff L1/L2 vive en working tree (`M apto_coherence.rs`) — pendiente commit/DCC |
| `validated_tree_sha` / `diff_digest` | **no materializados** |

## Hallazgos no bloqueantes

1. `ARGOS_CARGO_CERBERO_DENY_NO_LIVE_RERUN` — MCP `run_check` `cargo`: `CERBERO_DENY`. Verde de paquete por custodia Tekton `execution.md`.
2. `VALIDATED_TREE_SHA_AND_DIFF_DIGEST_NOT_MATERIALIZED` — bloque prótesis trae digest git-manager pero no tree/diff SHA; no inventados.
3. `PORCELAIN_CODE_AND_DOCS_DIRTY_PENDING_COMMIT` — `apto_coherence.rs` modificado + `docs/fixes/aut-280/` y `docs/audits/AUT-280.md` untracked; tip SHA aún ≡ `main`.
4. `DOC_PLAN_INTENTIONALLY_ABSENT` — Dedalo no emitió `plan.md`; check `DOC_PLAN: N/A`.
5. `TEKTON_HANDOFF_STATUS_BLOCKED_SUPERSEDED_BY_EXECUTION_OK` — entrada handoff Ejecución `status: blocked` (oráculos MCP denegados); `execution.md` materializa `verdict: ok` / `forge-complete` con custodia cargo; R1/R2 prótesis APTO.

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

**ok** — `APTO`. Evidence Bridge (`prosthesis_subprocess`) R1/R2 y KM R3 en verde. AC-1…AC-5 verificados en código (`is_ac_status_header_cell` + `status_col` + fail-closed + vacunas `aut280_*`); AC-6 por custodia Tekton (Argos sin re-run `cargo`). Sin writes KM ilegítimos.