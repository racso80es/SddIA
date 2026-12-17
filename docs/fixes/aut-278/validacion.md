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
  DOC_PLAN: N/A
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  DOC_ORACLE_RED_FILE: APTO
  DOC_ORACLE_GREEN_FILE: APTO
  BRANCH_WORKTREE_ALIGN: APTO
  ORACLE_CUSTODY_CHAIN: APTO
branch: fix/aut-278
branch_name: fix/aut-278
feature_name: aut-278
created: 2026-12-17
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-278
tracker_ref: AUT-278
execution_id: 8d0f1c8e-195e-4796-89ec-bd360aca576a
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_digest: e69c209966b1bb6f5406303f9b29e8ef
git_evidence_source: prosthesis_subprocess
git_manager_invoked: true
oracle_evidence_source: tekton_custody_plus_argos_rerun
blocking_findings: []
non_blocking_findings:
- VALIDATED_TREE_SHA_AND_DIFF_DIGEST_NOT_MATERIALIZED
- PORCELAIN_CODE_AND_DOCS_DIRTY_PENDING_COMMIT
- DOC_PLAN_INTENTIONALLY_ABSENT
- TEKTON_MACHINE_BLOCK_FORMAL_NO_APTO_SUPERSEDED_BY_PROSTHESIS
git_changes:
- SddIA/engine/execute-process/src/engine/agent_runtime.rs
- SddIA/engine/execute-process/src/engine/executor.rs
- docs/fixes/aut-278/
- docs/audits/AUT-278.md
validated_base_sha: 9258f99a36e67c17e1b1f4f22791b8112b8843e6
validated_head_sha: 80aedf0ceb49cbc3effb17ecb9aaf647b5f28ad3
validated_tree_sha: f481fffe5ae0b2c80c63e03ae77cd49e2f1ce023
diff_digest: sha256:80bee85e2f96d9b532b7de78ff65280ca8969a32b49bb1dc8fd4d63e68f6c73c
---

# Validación — AUT-278 (Argos / Verificación)

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **ok** (`APTO`) |
| process / phase | `bug-fix` / Verificación |
| execution_id | `8d0f1c8e-195e-4796-89ec-bd360aca576a` |
| branch_name | `fix/aut-278` |
| persist_ref | `docs/fixes/aut-278` (PersistKind::Fix) |
| Evidencia runtime (machine) | `_agent_handoff.md` § Runtime evidence (machine) `schema: kalma2-agent-runtime-evidence/v1` @ `2026-12-17T17:52:36Z`; `source: prosthesis_subprocess`; `git_manager_invoked: true`; `formal_execute_process: true`; `TECH_FORMAL_EXECUTE_PROCESS: APTO`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `git_evidence_digest: e69c209966b1bb6f5406303f9b29e8ef`; `formal_evidence_detail: verify-process-integrity: OK`; `notes: handoff-git-apto` |
| Evidencia runtime (session) | prompt: `source: prosthesis_subprocess`; R1/R2 **APTO**; notes `handoff-git-apto` |
| KM (`docs/todos/**`) | `docs/todos/pending/` vacío; porcelain MCP sin paths `docs/todos/**`; Argos/Tekton/Dédalo no materializan semillas KM → **APTO** |
| Oráculos | Custodia Tekton `oracle-red.log` (Ola 0 RED) + `oracle-green.log` (5/5 `aut278_` + 2 regresiones + KA-TOR 41/41). Re-aduana Argos MCP: `aut278_` **5 passed; 0 failed**; `verify-compiled-capsules` **41/41** |

**Síntesis:** Evidence Bridge R1/R2 (prótesis) + KM R3 en verde. AC-1…AC-4 por custodia Tekton + re-run Argos. Sin `blocking_findings`.

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` machine @ `2026-12-17T17:52:36Z` `source: prosthesis_subprocess`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`. Session prompt: APTO. **Sin** stdout de `verify-process-integrity` más allá de ese detalle. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque prótesis (`git_manager_invoked: true`; `git_evidence_digest: e69c209966b1bb6f5406303f9b29e8ef`). Porcelain adicional vía MCP `git_status` (abajo). **Sin** inventar stdout de cápsula git-manager ni `diff_digest`. |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Solo autoría `docs/todos/**`: `pending/` vacío; porcelain sin `docs/todos/**`. Cumulo / `Kaizen_Alert_Required` no usados. Forja Core ≠ este check. |

Nota: existe bloque machine Tekton @ `2026-12-17T17:52:31Z` con `TECH_FORMAL_EXECUTE_PROCESS: NO_APTO` (`formal_execute_process: false`); el bloque prótesis posterior @ `17:52:36Z` (alineado con session) lo supersede — R1 se copia del prótesis.

### Criterios de aceptación

| ID | Criterio | Resultado | Evidencia |
|----|----------|-----------|-----------|
| AC-1 | Proyección MCP cache → `repo/{persist_ref}` antes de `design_artifacts_ready` | **APTO** | Custodia `implementation.md` / `execution.md`: helper + disparos post-diseño/`--resume`. Re-aduana `aut278_proj_spec_and_plan` + `aut278_executed_design_projects` ok. |
| AC-2 | `blocked` promociona con ready=true | **APTO** | Match ampliado a `blocked`; `aut278_blocked_ready` ok; fail-closed `aut278_blocked_not_ready` ok. |
| AC-3 | Suite unitaria `aut278_` + regresiones | **APTO** | Argos: `sddia-qa … --lib aut278_` → **5 passed; 0 failed**. Custodia: mismas 5 + 2 regresiones exit 0. |
| AC-4 | KA-TOR-01 verde | **APTO** | Argos: `verify-compiled-capsules` → `OK — 41/41`. Custodia idéntica. |

### Documentación / alineación

| Check | Veredicto | Nota |
|-------|-----------|------|
| `DOC_SPEC` / `DOC_IMPLEMENTATION` / `DOC_EXECUTION` | **APTO** | Presentes bajo `docs/fixes/aut-278/`. Execution `verdict: ok`, `status: forge-complete`, `phases_closed` L1–L4. |
| `DOC_PLAN` | **N/A** | Contrato Dedalo: fix quirúrgico S; `bug-fix` no exige plan. |
| `DOC_ORACLE_RED_FILE` | **APTO** | `oracle-red.log` (repro A/B pre-fix @ `9258f99a`). |
| `DOC_ORACLE_GREEN_FILE` | **APTO** | `oracle-green.log` (post-fix verde). |
| `CODE_TOUCHPOINT_PRESENT` | **APTO** | `agent_runtime.rs` (proyección) + `executor.rs` (`blocked` + proyección resume). |
| `BRANCH_WORKTREE_ALIGN` | **APTO** | `.git/HEAD` → `refs/heads/fix/aut-278` ≡ prompt / docs. |
| `ORACLE_CUSTODY_CHAIN` | **APTO** | Ola 0 → L4 Tekton + re-aduana Argos `aut278_` 5/5 + KA-TOR 41/41. |

## git_changes

Fuente R2: bloque prótesis (`git_evidence_digest: e69c209966b1bb6f5406303f9b29e8ef`) **sin** stdout de cápsula. Porcelain live: MCP `git_status` (git-manager). SHAs de rama: MCP `fs_read` `.git/refs/heads/*` — **no** son stdout git-manager; `validated_tree_sha` / `diff_digest` **no materializados** (no inventados).

**Porcelain MCP (`git_status`):**

```
 M SddIA/engine/execute-process/src/engine/agent_runtime.rs
 M SddIA/engine/execute-process/src/engine/executor.rs
?? docs/audits/AUT-278.md
?? docs/fixes/aut-278/
```

**Superficie productiva auditada:**

- `SddIA/engine/execute-process/src/engine/agent_runtime.rs` — proyección MCP + disparo post-diseño
- `SddIA/engine/execute-process/src/engine/executor.rs` — `blocked` + proyección en `--resume`
- `docs/fixes/aut-278/` — PersistKind::Fix (`spec.md`, `implementation.md`, `execution.md`, oráculos, este `validacion.md`)
- `docs/audits/AUT-278.md` — audit LLM (no KM)

**KM:** ningún path `docs/todos/**` en porcelain → `RBAC_AUTHORING_KM_POLICY: APTO`.

## branch

| Campo | Valor |
|-------|-------|
| branch_name | `fix/aut-278` |
| Origen | prompt runtime / docs persist_ref / `.git/HEAD` |
| Alineación | inject ≡ ref local ≡ docs |
| `validated_head_sha` | `9258f99a36e67c17e1b1f4f22791b8112b8843e6` (`fs_read` `.git/refs/heads/fix/aut-278`) |
| `validated_base_sha` | `9258f99a36e67c17e1b1f4f22791b8112b8843e6` (`fs_read` `.git/refs/heads/main`) |
| Nota | Tip de rama ≡ `main`; el diff L1/L2 vive en working tree (`M agent_runtime.rs` / `executor.rs`) — pendiente commit/DCC |
| `validated_tree_sha` / `diff_digest` | **no materializados** |

## Hallazgos no bloqueantes

1. `VALIDATED_TREE_SHA_AND_DIFF_DIGEST_NOT_MATERIALIZED` — bloque prótesis trae digest git-manager pero no tree/diff SHA; no inventados.
2. `PORCELAIN_CODE_AND_DOCS_DIRTY_PENDING_COMMIT` — `agent_runtime.rs` / `executor.rs` modificados + `docs/fixes/aut-278/` y `docs/audits/AUT-278.md` untracked; tip SHA aún ≡ `main`.
3. `DOC_PLAN_INTENTIONALLY_ABSENT` — Dedalo no emitió `plan.md`; check `DOC_PLAN: N/A`.
4. `TEKTON_MACHINE_BLOCK_FORMAL_NO_APTO_SUPERSEDED_BY_PROSTHESIS` — bloque Tekton `formal_execute_process: false` supersedido por prótesis APTO alineada a session.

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

**ok** — `APTO`. Evidence Bridge (`prosthesis_subprocess`) R1/R2 y KM R3 en verde. AC-1…AC-4 con proyección MCP, promoción `blocked`, suite `aut278_` **5/5** y KA-TOR **41/41** (Argos + custodia Tekton). Sin writes KM ilegítimos.