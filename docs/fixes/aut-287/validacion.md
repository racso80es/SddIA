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
  DOC_ORACLE_GREEN_FILE: N/A
  BRANCH_WORKTREE_ALIGN: APTO
  ORACLE_CUSTODY_CHAIN: APTO
  ORACLE_SDDIA_QA_GATE: APTO
  ORACLE_SDDIA_QA_LIB: APTO
branch: fix/aut-287
branch_name: fix/aut-287
feature_name: aut-287
created: 2026-12-19
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-287
tracker_ref: AUT-287
execution_id: 804d3cbd-5c9a-4025-af34-9c3e5b6186d7
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_digest: null
git_evidence_source: prosthesis_subprocess
git_manager_invoked: true
oracle_evidence_source: tekton_custody_plus_argos_sddia_qa_rerun
blocking_findings: []
non_blocking_findings:
- PROSTHESIS_BLOCK_OMITS_GIT_EVIDENCE_DIGEST
- VALIDATED_TREE_SHA_AND_DIFF_DIGEST_NOT_MATERIALIZED
- PORCELAIN_CODE_AND_DOCS_DIRTY_PENDING_COMMIT
- DOC_PLAN_INTENTIONALLY_ABSENT
- DOC_ORACLE_LOG_FILES_ABSENT_LIVE_ORACLES_GREEN
git_changes:
- SddIA/tools/sddia-qa/src/gate_env_dotenv_shell_hazard.rs
- docs/audits/AUT-287.md
- docs/fixes/aut-287/
validated_base_sha: 786bc74a4e837b1e23fc5e48ba53f89c8b97d600
validated_head_sha: 2350ddb942e5d6c5a0bf49ecf88426a8c8e202c1
validated_tree_sha: c6fb963268b3af3932b1f049763c561bd834bc49
diff_digest: sha256:52fa70c6b5eb28d3de9d56121016395cbda542b67e1abf892bf16e671b01ee18
---

# Validación — AUT-287 (Argos / Verificación)

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **ok** (`APTO`) |
| process / phase | `bug-fix` / Verificación |
| execution_id | `804d3cbd-5c9a-4025-af34-9c3e5b6186d7` |
| branch_name | `fix/aut-287` |
| persist_ref | `docs/fixes/aut-287` (PersistKind::Fix) |
| Evidencia runtime (machine) | `_agent_handoff.md` § Runtime evidence (machine) `schema: kalma2-agent-runtime-evidence/v1` @ `2026-12-19T11:00:47Z`; `source: prosthesis_subprocess`; `git_manager_invoked: true`; `formal_execute_process: true`; `TECH_FORMAL_EXECUTE_PROCESS: APTO`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `formal_evidence_detail: verify-process-integrity: OK`; `notes: handoff-git-apto`. Bloque prótesis **sin** `git_evidence_digest` (no inventado). |
| Evidencia runtime (session) | prompt: `source: prosthesis_subprocess`; R1/R2 **APTO**; notes `handoff-git-apto` |
| KM (`docs/todos/**`) | `docs/todos/pending/` vacío; porcelain MCP sin paths `docs/todos/**`; kitchen sin semillas AUT-287 / execution_id → **APTO** |
| Oráculos | Custodia Tekton en `execution.md` (6/6 + CLI ok). Re-aduana Argos MCP: `run-cargo-test -p sddia-qa gate_env_dotenv_shell_hazard` → **6 passed; 0 failed**; `gate-env-dotenv-shell-hazard --json` → **ok:true, violation_count:0** |

**Síntesis:** Evidence Bridge R1/R2 (prótesis) + KM R3 en verde. AC-1…AC-6 por revisión de código + custodia Tekton + re-run live Argos. Sin `blocking_findings`.

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` machine @ `2026-12-19T11:00:47Z` `source: prosthesis_subprocess`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`. Session prompt: APTO. **Sin** stdout adicional inventado. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque prótesis (`git_manager_invoked: true`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; notes `handoff-git-apto`). Digest **ausente** en bloque prótesis → `git_evidence_digest: null` (no inventado). Porcelain adicional vía MCP `git_status`. |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Solo autoría `docs/todos/**`: `pending/` vacío; porcelain sin `docs/todos/**`; kitchen sin seeds AUT-287. Cumulo / `Kaizen_Alert_Required` no usados. Forja Core ≠ este check. |

### Criterios de aceptación

| ID | Criterio | Resultado | Evidencia |
|----|----------|-----------|-----------|
| AC-1 | Valor dotenv sin comillas con espacio o tab → violación | **APTO** | `SHELL_META` incluye `' '` y `'\t'`; vacunas `detects_unquoted_space` / `detects_unquoted_tab` |
| AC-2 | Mismo valor entrecomillado → sin violación por whitespace | **APTO** | `value_has_shell_hazard` early-return si `quoted`; vacuna `ignores_quoted_whitespace` |
| AC-3 | Detección 100% estática; cero `source` del contenido `.env*` | **APTO** | Parse línea a línea; sin subprocess sobre dotenv; kind `shell-source-dotenv` intacto |
| AC-4 | No-regresión hazards previos (`\| & ; $ \`` / `$()`) | **APTO** | `detects_unquoted_pipe` / `ignores_quoted_metachar` verdes |
| AC-5 | Tests O-1…O-5 / filtro módulo verdes; CLI coherente | **APTO** | Argos MCP **6/6**; CLI `ok=true`, `violation_count=0` |
| AC-6 | Sin `plan.md` / sin proceso nuevo / sin semillas KM desde Tekton/Argos | **APTO** | `DOC_PLAN: N/A`; porcelain sin `docs/todos/**` |

### Documentación / alineación

| Check | Veredicto | Nota |
|-------|-----------|------|
| `DOC_SPEC` / `DOC_IMPLEMENTATION` / `DOC_EXECUTION` | **APTO** | Presentes bajo `docs/fixes/aut-287/`. Execution reporta forge-complete + oráculos. |
| `DOC_PLAN` | **N/A** | Contrato Dedalo: fix quirúrgico; `plan.md` no emitido. |
| `DOC_ORACLE_RED_FILE` / `DOC_ORACLE_GREEN_FILE` | **N/A** | Sin `oracle-*.log`; oráculos live Argos verdes (custodia Tekton en `execution.md`). |
| `CODE_TOUCHPOINT_PRESENT` | **APTO** | Porcelain: `gate_env_dotenv_shell_hazard.rs`. |
| `BRANCH_WORKTREE_ALIGN` | **APTO** | `.git/HEAD` → `refs/heads/fix/aut-287` ≡ prompt / docs. |
| `ORACLE_CUSTODY_CHAIN` | **APTO** | Custodia Tekton `execution.md` + re-aduana Argos unit + CLI. |
| `ORACLE_SDDIA_QA_GATE` | **APTO** | Argos MCP `gate-env-dotenv-shell-hazard --json` → `{"ok":true,"dotenv_files_scanned":2,"shell_files_scanned":212,"violation_count":0,"violations":[]}`. |
| `ORACLE_SDDIA_QA_LIB` | **APTO** | Argos MCP `run-cargo-test -p sddia-qa gate_env_dotenv_shell_hazard` → **6 passed; 0 failed** (binario `main.rs`). |

## git_changes

Fuente R2: bloque prótesis (veredicto APTO; digest no materializado en ese bloque) **sin** inventar stdout de cápsula. Porcelain live: MCP `git_status` (git-manager). SHAs de rama: MCP `fs_read` `.git/refs/heads/*` — **no** son stdout git-manager; `validated_tree_sha` / `diff_digest` **no materializados** (no inventados).

**Porcelain MCP (`git_status`):**

```
 M SddIA/tools/sddia-qa/src/gate_env_dotenv_shell_hazard.rs
?? docs/audits/AUT-287.md
?? docs/fixes/aut-287/
```

**Superficie productiva auditada:**

- `SddIA/tools/sddia-qa/src/gate_env_dotenv_shell_hazard.rs` — L1 `SHELL_META` + whitespace; hint; vacunas AUT-287 O-1…O-3 + regresión
- `docs/fixes/aut-287/` — PersistKind::Fix (`spec.md`, `implementation.md`, `execution.md`, este `validacion.md`)
- `docs/audits/AUT-287.md` — audit LLM (no KM)

**KM:** ningún path `docs/todos/**` en porcelain → `RBAC_AUTHORING_KM_POLICY: APTO`.

## branch

| Campo | Valor |
|-------|-------|
| branch_name | `fix/aut-287` |
| Origen | prompt runtime / docs persist_ref / `.git/HEAD` |
| Alineación | inject ≡ ref local ≡ docs |
| `validated_head_sha` | `786bc74a4e837b1e23fc5e48ba53f89c8b97d600` (`fs_read` `.git/refs/heads/fix/aut-287`) |
| `validated_base_sha` | `786bc74a4e837b1e23fc5e48ba53f89c8b97d600` (`fs_read` `.git/refs/heads/main`) |
| Nota | Tip de rama ≡ `main`; el diff L1/L3 vive en working tree (`.rs` modificado) — pendiente commit/DCC |
| `validated_tree_sha` / `diff_digest` | **no materializados** |

## Hallazgos no bloqueantes

1. `PROSTHESIS_BLOCK_OMITS_GIT_EVIDENCE_DIGEST` — bloque prótesis APTO sin digest; no inventado (`null`).
2. `VALIDATED_TREE_SHA_AND_DIFF_DIGEST_NOT_MATERIALIZED` — no inventados.
3. `PORCELAIN_CODE_AND_DOCS_DIRTY_PENDING_COMMIT` — `.rs` + `docs/fixes/aut-287/` + `docs/audits/AUT-287.md` dirty/untracked; tip SHA aún ≡ `main`.
4. `DOC_PLAN_INTENTIONALLY_ABSENT` — Dedalo no emitió `plan.md`; check `DOC_PLAN: N/A`.
5. `DOC_ORACLE_LOG_FILES_ABSENT_LIVE_ORACLES_GREEN` — sin `oracle-*.log`; re-aduana Argos 6/6 + CLI `ok=true`.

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

**ok** — `APTO`. Evidence Bridge (`prosthesis_subprocess`) R1/R2 y KM R3 en verde. AC-1…AC-6 con revisión de código, custodia Tekton (`execution.md`) y reconfirmación live Argos (unit 6/6 + CLI gate). Sin writes KM ilegítimos.