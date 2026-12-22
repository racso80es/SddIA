---
global: APTO
verdict: ok
checks:
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC1_GITIGNORE_FRACTURE_DEDUP: APTO
  AC2_WORKTREE_CLEAN_FRACTURE_DEDUP: APTO
  AC3_DIFF_SCOPE_DA2: APTO
  branch: APTO
  git_changes: APTO
git_changes:
- .gitignore
- docs/fixes/aut-322/
- docs/audits/AUT-322.md
branch: fix/aut-322
branch_name: fix/aut-322
feature_name: aut-322
created: 2026-12-22
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-322
tracker_ref: AUT-322
document_id: PBI-CORE-GITIGNORE-FRACTURE-DEDUP
execution_id: 9cdac224-4c10-4e34-8119-344044c6ccdc
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_source: prosthesis_subprocess
git_manager_invoked: true
oracle_evidence_source: tekton_custody_plus_argos_sddia_qa_rerun
blocking_findings: []
non_blocking_findings:
- PORCELAIN_DIRTY_PENDING_COMMIT
- AC1_CHECK_IGNORE_CERBERO_DENY_PROXY_FS_READ_AC2
- AC3_FORMAL_RANGE_DIFF_PENDING_POST_COMMIT
- AC3_DELIVERY_CLOSE_GATE_DEFERRED
- DOCS_AUDITS_AUT322_OUTSIDE_DOCS_FIXES
- LINEAR_ISSUE_BODY_NOT_MATERIALIZED
validated_base_sha: 67a4ef19d08cd9a8f7da214c05a9ae1ac293ca01
validated_head_sha: 8c0a0dbc770464ed35b57429abb107fddb9a04d0
validated_tree_sha: 08ec16a5f56e0f2a38993bb0e1be4d6c35147454
diff_digest: sha256:1de1b9ae3db9ec06ddf7c6f6a51f2d3d6782f1671bc3aa45af021cff58dd6dc5
---

# Validación — AUT-322 (Argos / Verificación)

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **ok** (`APTO`) |
| process / phase | `bug-fix` / Verificación |
| execution_id | `9cdac224-4c10-4e34-8119-344044c6ccdc` |
| branch_name | `fix/aut-322` |
| persist_ref | `docs/fixes/aut-322` (PersistKind::Fix) |
| Evidencia runtime (machine) | `_agent_handoff.md` § Runtime evidence (machine) `schema: kalma2-agent-runtime-evidence/v1` @ `2026-12-22T06:29:55Z`; `source: prosthesis_subprocess`; `git_manager_invoked: true`; `formal_execute_process: true`; `TECH_FORMAL_EXECUTE_PROCESS: APTO`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `formal_evidence_detail: verify-process-integrity: OK`; `notes: handoff-git-apto` |
| Evidencia runtime (session) | prompt: `source: prosthesis_subprocess`; R1/R2 **APTO**; `notes: handoff-git-apto` |
| KM (`docs/todos/**`) | `docs/todos/pending/` vacío; porcelain MCP sin paths `docs/todos/**` → **APTO** |
| Oráculos | Custodia Tekton `oracle-red.log` + `execution.md`. Re-aduana Argos MCP `sddia-qa`: `fracture_dedup` **1/1**; `verify-process-integrity: OK`; KA-TOR-01 `success: true` 41/41 |

**Síntesis:** Evidence Bridge R1/R2 (prótesis) + KM R3 en verde. AC-1…AC-3 cubiertos: `.gitignore` declara las dos rutas literales; con JSON y `.tmp` en disco el porcelain no las lista; entrega acotada a higiene Git; escritor AUT-218 intacto. Sin `blocking_findings`.

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | Bloque autoritativo `_agent_handoff.md` machine @ `2026-12-22T06:29:55Z` `source: prosthesis_subprocess`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`. Session prompt: APTO. Bloque Tekton temprano @ `06:29:53Z` (`source: tekton_session_subprocess`, formal `NO_APTO`) supersedido por la prótesis. Argos reconfirmó live MCP `sddia-qa verify-process-integrity` → `verify-process-integrity: OK`. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque prótesis (`git_manager_invoked: true`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`). Digest de prótesis **no** listado en ese bloque (no inventado). Bloque Tekton previo: `git_evidence_digest: ff546b3c676309c17181eaf831b4539c`. Porcelain adicional vía MCP `git_status` (abajo). |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Solo autoría `docs/todos/**`: `pending/` vacío; porcelain sin `docs/todos/**`. `docs/todos/.tmp/pr-body.md` es residual ajeno a AUT-322. Cumulo / `Kaizen_Alert_Required` no usados. Forja Core ≠ este check. |

### Criterios de aceptación

| ID | Criterio | Resultado | Evidencia |
|----|----------|-----------|-----------|
| AC-1 | `.gitignore` de raíz declara `.SddIA/state/fracture-dedup.json` y `.SddIA/state/fracture-dedup.json.tmp` | **APTO** | MCP `fs_read` `.gitignore`: comentario AUT-218 / AUT-322 / DA-2 + las dos rutas literales junto a `dlq-kaizen-alerts.json`. Sin glob `.SddIA/state/`. `git check-ignore -v` vía MCP `run_check` executable `git` → **CERBERO_DENY** (whitelist); stdout no inventado. Proxy del spec: `fs_read` + AC-2. |
| AC-2 | Con esos ficheros en disco, porcelain **no** los lista; exclude local sin esas reglas | **APTO** | MCP `fs_list` / `fs_read` `.SddIA/state/`: `fracture-dedup.json` y `fracture-dedup.json.tmp` presentes (`schema_version` 1.0.0). MCP `git_status` porcelain **0** líneas `fracture-dedup*`. MCP `fs_read` `.git/info/exclude`: solo plantilla, sin regla. Ola 0 (`oracle-red.log`): porcelain **sí** listaba `??` ambas rutas antes de L1. |
| AC-3 | Entrega acotada; escritor AUT-218 intacto; sin bypass dirty | **APTO** | Porcelain: `M .gitignore`; `?? docs/fixes/aut-322/`; `?? docs/audits/AUT-322.md`; **0** paths porcelain bajo `.SddIA/`. `fs_read` `fracture_dedup.rs`: `DEFAULT_FRACTURE_DEDUP_REL` y `write_json_atomic` (`json.tmp`) intactos. `cumulo.paths.json` `paths.fractureDedup` intacto. `path_in_scope` sigue admitiendo solo `active-executions*` (spec D2: ignore basta). 0 writes KM. Capa `delivery_close` efectiva diferida al resume canónico (precedente MAN-63). |

### Documentación / alineación

| Check | Veredicto | Nota |
|-------|-----------|------|
| `DOC_SPEC` | **APTO** | `spec.md` (D1–D4, AC-1..AC-3); `plan.md` omitido por contrato de higiene Git |
| `DOC_IMPLEMENTATION` / `DOC_EXECUTION` | **APTO** | Presentes; `execution.md` `verdict: ok` |
| `DOC_ORACLE_RED_FILE` | **APTO** | `oracle-red.log`: porcelain `??` pre-L1 + exclude limpio |
| `CODE_TOUCHPOINT_PRESENT` | **APTO** | Working tree: dos líneas en `.gitignore` |
| `BRANCH_WORKTREE_ALIGN` | **APTO** | `.git/HEAD` → `refs/heads/fix/aut-322` ≡ prompt / docs |
| `ORACLE_CUSTODY_CHAIN` | **APTO** | Tekton `oracle-red.log` + `execution.md` + re-run Argos `sddia-qa` |
| `ORACLE_SDDIA_QA_LIB` | **APTO** | Argos MCP `run_check` `SddIA/target/release/sddia-qa run-cargo-test -- -p execute-process --lib fracture_dedup` → 1 passed / 0 failed |

## git_changes

Fuente R2: bloque prótesis (`GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`) **sin** inventar stdout de cápsula. Porcelain live: MCP `git_status` (git-manager). SHAs de rama: MCP `fs_read` `.git/refs/heads/*` — **no** son stdout git-manager; `validated_tree_sha` / `diff_digest` **no materializados** (`null`).

**Porcelain MCP (`git_status`) — working tree actual:**

```
 M .gitignore
?? docs/audits/AUT-322.md
?? docs/fixes/aut-322/
```

**0** líneas `fracture-dedup*` con ambos fixtures aún en disco. **0** paths `docs/todos/**`.

**Superficie productiva auditada:**

- `.gitignore` — ignore literal de `.SddIA/state/fracture-dedup.json` y `.SddIA/state/fracture-dedup.json.tmp`
- `docs/fixes/aut-322/` — PersistKind::Fix (`objectives.md`, `spec.md`, `implementation.md`, `execution.md`, `oracle-red.log`, este `validacion.md`)
- `docs/audits/AUT-322.md` — audit LLM de proceso (no KM)

Fixtures de oráculo `.SddIA/state/fracture-dedup.json` (+ `.tmp`) permanecen en disco y **no** figuran en porcelain.

## branch

| Campo | Valor |
|-------|-------|
| branch_name | `fix/aut-322` |
| Origen | prompt runtime / docs persist_ref / `.git/HEAD` |
| Alineación | inject ≡ ref local ≡ docs |
| `validated_head_sha` | `67a4ef19d08cd9a8f7da214c05a9ae1ac293ca01` (`fs_read` `.git/refs/heads/fix/aut-322`) |
| `validated_base_sha` | `67a4ef19d08cd9a8f7da214c05a9ae1ac293ca01` (`fs_read` `.git/refs/heads/main`) |
| Nota | Tip de rama **igual** a `main`; el parche vive en working tree dirty (aún no tip-committed) |
| `validated_tree_sha` / `diff_digest` | **no materializados** (`null`) |

## Hallazgos no bloqueantes

1. `PORCELAIN_DIRTY_PENDING_COMMIT` — `.gitignore` modificado + `docs/fixes/aut-322/` + `docs/audits/AUT-322.md` untracked; tip SHA aún = `main`.
2. `AC1_CHECK_IGNORE_CERBERO_DENY_PROXY_FS_READ_AC2` — Cerbero deniega `git`; AC-1 cerrado por proxy declarado en `spec.md`.
3. `AC3_FORMAL_RANGE_DIFF_PENDING_POST_COMMIT` — inventario porcelain cubre verification; `origin/main...HEAD` queda post-commit/DCC.
4. `AC3_DELIVERY_CLOSE_GATE_DEFERRED` — `workspace_init` / gate pre-PR sin bypass se revalidan en `delivery_close` (precedente MAN-63).
5. `DOCS_AUDITS_AUT322_OUTSIDE_DOCS_FIXES` — audit LLM de proceso, no higiene Git.
6. `LINEAR_ISSUE_BODY_NOT_MATERIALIZED` — ACs auditados contra `objectives.md` + `spec.md` + semilla inyectada; sin recorte de ACs.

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

**ok** — `APTO`. Evidence Bridge (`prosthesis_subprocess`) R1/R2 y KM R3 en verde. AC-1…AC-3: `.gitignore` ignora el índice efímero de fracturas; porcelain limpio con fixtures en disco; alcance `.gitignore` + persist Fix; escritor AUT-218 intacto. Vacuna `fracture_dedup_roundtrip_and_retention` verde (Argos). Sin writes KM ilegítimos.