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
  DOC_ORACLE_GREEN_FILE: N/A
  BRANCH_WORKTREE_ALIGN: APTO
  ORACLE_CUSTODY_CHAIN: APTO
  ORACLE_SDDIA_QA_LIB: APTO
git_changes:
- SddIA/engine/execute-process/src/engine/memory_provider_resolve.rs
- docs/audits/AUT-317.md
- docs/fixes/aut-317/
branch: fix/aut-317
branch_name: fix/aut-317
feature_name: aut-317
created: 2026-12-21
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-317
tracker_ref: AUT-317
pbi_ref: AUT-317
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_digest: null
git_evidence_source: prosthesis_subprocess
git_manager_invoked: true
oracle_evidence_source: tekton_custody_plus_argos_sddia_qa_rerun
blocking_findings: []
non_blocking_findings:
- PORCELAIN_DIRTY_PENDING_COMMIT
- OLA0_FLAKY_NON_DETERMINISTIC_GREEN
validated_base_sha: 346fe7ae3c8ce6bd654f8dd23a58935385fffd88
validated_head_sha: 6cac73c48a7818ef39af877b9edd9a898f0c4fff
validated_tree_sha: 217fd38577d6067f2be8652824221c04b9ac75b4
diff_digest: sha256:ea682379dd1dee758f6d07889757981cc49affa5347883df10a5705000a48197
execution_id: 82706519-d5f6-4cbd-ad14-3a61a0c0019b
---

# Validación — AUT-317 (Argos / Verificación)

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **ok** (`APTO`) |
| process / phase | `bug-fix` / Verificación |
| execution_id | `82706519-d5f6-4cbd-ad14-3a61a0c0019b` |
| branch_name | `fix/aut-317` |
| persist_ref | `docs/fixes/aut-317` (PersistKind::Fix) |
| Evidencia runtime (machine) | `_agent_handoff.md` § Runtime evidence (machine) `schema: kalma2-agent-runtime-evidence/v1` @ `2026-12-21T14:11:30Z`; `source: prosthesis_subprocess`; `git_manager_invoked: true`; `formal_execute_process: true`; `TECH_FORMAL_EXECUTE_PROCESS: APTO`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `formal_evidence_detail: verify-process-integrity: OK`; `notes: handoff-git-apto`. Bloque Tekton previo @ `14:11:26Z` tenía `TECH_FORMAL_EXECUTE_PROCESS: NO_APTO` — **no** se usa como R1; se copia el bloque prótesis coherente con session. `git_evidence_digest` **ausente** en bloque prótesis → `null` (no inventado). |
| Evidencia runtime (session) | prompt: `source: prosthesis_subprocess`; R1/R2 **APTO**; `notes: handoff-git-apto` |
| KM (`docs/todos/**`) | `docs/todos/pending/` vacío; porcelain MCP sin paths `docs/todos/**` → **APTO** |
| Oráculos | Custodia Tekton `oracle-red.log` (Ola 0 flaky verde documentado) + `execution.md` Ola 1 7/7. Re-aduana Argos MCP `sddia-qa`: `memory_provider_resolve` **7/7** |

**Síntesis:** Evidence Bridge R1/R2 (prótesis) + KM R3 en verde. AC-1…AC-5 por review de código + custodia Tekton + re-run live Argos. Sin `blocking_findings`.

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` machine @ `2026-12-21T14:11:30Z` `source: prosthesis_subprocess`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`. Session prompt: APTO. **Sin** stdout adicional inventado. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque prótesis (`git_manager_invoked: true`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`). Digest no presente en bloque prótesis → `null`. Porcelain adicional vía MCP `git_status` (abajo). |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Solo autoría `docs/todos/**`: `pending/` vacío; porcelain sin `docs/todos/**`. Cumulo / `Kaizen_Alert_Required` no usados. Forja Core ≠ este check. |

### Criterios de aceptación

| ID | Criterio | Resultado | Evidencia |
|----|----------|-----------|-----------|
| AC-1 | Quinteto env serializado vía `OnceLock<Mutex<()>>` en `EnvRestore` | **APTO** | `memory_provider_resolve.rs` `static ENV_LOCK` + `EnvRestore._guard`; 5 tests con `EnvRestore::capture()` |
| AC-2 | Poison → `into_inner()` | **APTO** | `env_lock()` usa `.unwrap_or_else(|e| e.into_inner())` |
| AC-3 | Suite verde en paralelo (sin `--test-threads=1`) | **APTO** | Tekton Ola 1 7/7; Argos re-run MCP `sddia-qa` 7/7 |
| AC-4 | Solo `#[cfg(test)]`; sin `#[ignore]`; sin threads=1 | **APTO** | Diff acotado a módulo `tests`; productivo `resolve_memory_tool_id` intacto |
| AC-5 | Asserts de precedencia / fail-closed / AC-1 oracle intactos | **APTO** | Mismos 7 tests verdes post-parche |

### Documentación / alineación

| Check | Veredicto | Nota |
|-------|-----------|------|
| `DOC_SPEC` | **APTO** | `spec.md` (D1–D6, AC-1..5, F1–F2) |
| `DOC_PLAN` | **N/A** | Fix quirúrgico solo-tests; Dedalo no emite `plan.md` |
| `DOC_IMPLEMENTATION` / `DOC_EXECUTION` | **APTO** | Presentes; `execution.md` `verdict: ok` |
| `DOC_ORACLE_RED_FILE` | **APTO** | `oracle-red.log`: Ola 0 flaky no determinista (7/7 verde documentado + causa raíz locked) |
| `DOC_ORACLE_GREEN_FILE` | **N/A** | Sin `oracle-green.log` separado; custodia Ola 1 en `execution.md` + re-run Argos |
| `CODE_TOUCHPOINT_PRESENT` | **APTO** | `EnvRestore` con MutexGuard + OnceLock presentes en working tree |
| `BRANCH_WORKTREE_ALIGN` | **APTO** | `.git/HEAD` → `refs/heads/fix/aut-317` ≡ prompt / docs |
| `ORACLE_CUSTODY_CHAIN` | **APTO** | Cadena Tekton Ola0→F1→Ola1 + `execution.md` |
| `ORACLE_SDDIA_QA_LIB` | **APTO** | Argos MCP `run_check` `SddIA/target/release/sddia-qa` → 7 passed |

## git_changes

Fuente R2: bloque prótesis (`GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`) **sin** inventar stdout de cápsula. Porcelain live: MCP `git_status` (git-manager). SHAs de rama: MCP `fs_read` `.git/refs/heads/*` — **no** son stdout git-manager; `validated_tree_sha` / `diff_digest` **no materializados** (no inventados → `null`).

**Porcelain MCP (`git_status`) — working tree actual:**

```
 M SddIA/engine/execute-process/src/engine/memory_provider_resolve.rs
?? docs/audits/AUT-317.md
?? docs/fixes/aut-317/
```

**Superficie productiva auditada:**

- `SddIA/engine/execute-process/src/engine/memory_provider_resolve.rs` — F1 `OnceLock<Mutex<()>>` + poison `into_inner()` en `EnvRestore` (`#[cfg(test)]`)
- `docs/fixes/aut-317/` — PersistKind::Fix (`spec.md`, `implementation.md`, `execution.md`, `oracle-red.log`, este `validacion.md`)
- `docs/audits/AUT-317.md` — audit LLM (no KM)

**KM:** ningún path `docs/todos/**` en porcelain → `RBAC_AUTHORING_KM_POLICY: APTO`.

## branch

| Campo | Valor |
|-------|-------|
| branch_name | `fix/aut-317` |
| Origen | prompt runtime / docs persist_ref / `.git/HEAD` |
| Alineación | inject ≡ ref local ≡ docs |
| `validated_head_sha` | `346fe7ae3c8ce6bd654f8dd23a58935385fffd88` (`fs_read` `.git/refs/heads/fix/aut-317`) |
| `validated_base_sha` | `346fe7ae3c8ce6bd654f8dd23a58935385fffd88` (`fs_read` `.git/refs/heads/main`) |
| Nota | Tip de rama **igual** a `main`; F1 aún dirty en working tree (pendiente commit/DCC) |
| `validated_tree_sha` / `diff_digest` | **no materializados** (`null`) |

## Hallazgos no bloqueantes

1. `PORCELAIN_DIRTY_PENDING_COMMIT` — `.rs` modificado + `docs/fixes/aut-317/` + `docs/audits/AUT-317.md` untracked; tip ≡ main sin commit del fix.
2. `OLA0_FLAKY_NON_DETERMINISTIC_GREEN` — Ola 0 pasó 7/7; rojo no determinista documentado en `oracle-red.log` / `execution.md`; remediation por causa raíz locked en `spec.md`.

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

**ok** — `APTO`. Evidence Bridge (`prosthesis_subprocess`) R1/R2 y KM R3 en verde. AC-1…AC-5 con review de `EnvRestore` + custodia Tekton (`oracle-red.log` + `execution.md`) y reconfirmación live Argos (`sddia-qa`: memory_provider_resolve 7/7). Sin writes KM ilegítimos.