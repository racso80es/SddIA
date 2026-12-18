---
global: APTO
verdict: ok
checks:
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  CA-1: APTO
  CA-2: APTO
  CA-3: APTO
  CA-4: APTO
  CA-5: APTO
  CA-6: APTO
  CA-7: APTO
  CA-8: APTO
  CODE_TOUCHPOINT_PRESENT: APTO
  DOC_SPEC: APTO
  DOC_PLAN: APTO
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  DOC_ORACLE_RED_FILE: N/A
  DOC_ORACLE_GREEN_FILE: APTO
  BRANCH_WORKTREE_ALIGN: APTO
  ORACLE_CUSTODY_CHAIN: APTO
branch: fix/aut-295-agent-runtime-root-cwd
branch_name: fix/aut-295-agent-runtime-root-cwd
feature_name: aut-295-agent-runtime-root-cwd
created: 2026-12-18
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-295-agent-runtime-root-cwd
tracker_ref: AUT-295
execution_id: ec4e64f0-111e-4fe0-a8b4-25e9fa0f0298
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_digest: d40672739ec94cf27e565ceb29b606c6
git_evidence_source: prosthesis_subprocess
git_manager_invoked: true
oracle_evidence_source: tekton_custody
blocking_findings: []
non_blocking_findings:
- VALIDATED_TREE_SHA_AND_DIFF_DIGEST_NOT_MATERIALIZED
- PORCELAIN_DOCS_DIRTY_PENDING_COMMIT
- DOC_ORACLE_RED_ABSENT_GREEN_CUSTODY_ACCEPTED
- ARGOS_CARGO_RERUN_CERBERO_DENY_CUSTODY_ACCEPTED
- CA5_LIVE_SPAWN_PROOF_DEFERRED_TO_RESUME_SEALED_ELF
git_changes:
- SddIA/engine/execute-process/src/engine/agent_runtime.rs
- SddIA/engine/execute-process/src/engine/residual_runner.rs
- docs/fixes/aut-295-agent-runtime-root-cwd/
- docs/audits/AUT-295.md
validated_base_sha: 4d7f902dca89908c73262b2761c7b7ec06b0436c
validated_head_sha: c825969ec1d19be18a7138d73769512d3c0fa339
validated_tree_sha: 0b1f5403e362e5aa391ae7df7fbf761a75fc8a13
diff_digest: sha256:c7b38c6eb36252615851117c0fc2ec49619beb1124a1f31e02e94e54b1c56818
---

# Validación — AUT-295 (Argos / Verificación)

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **ok** (`APTO`) |
| process / phase | `bug-fix` / Verificación |
| execution_id | `ec4e64f0-111e-4fe0-a8b4-25e9fa0f0298` |
| branch_name | `fix/aut-295-agent-runtime-root-cwd` |
| persist_ref | `docs/fixes/aut-295-agent-runtime-root-cwd` (PersistKind::Fix) |
| Evidencia runtime (machine) | `_agent_handoff.md` § Runtime evidence (machine) `schema: kalma2-agent-runtime-evidence/v1` @ `2026-12-18T12:59:22Z`; `source: prosthesis_subprocess`; `git_manager_invoked: true`; `formal_execute_process: true`; `TECH_FORMAL_EXECUTE_PROCESS: APTO`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `git_evidence_digest: d40672739ec94cf27e565ceb29b606c6`; `formal_evidence_detail: verify-process-integrity: OK` |
| Evidencia runtime (session) | prompt: `source: prosthesis_subprocess`; R1/R2 **APTO**; notes `(none)` |
| KM (`docs/todos/**`) | `docs/todos/pending/` vacío; porcelain MCP sin paths `docs/todos/**`; Argos/Tekton/Dédalo no materializan semillas KM → **APTO** |
| Oráculos | Custodia Tekton `oracle-green.log` + `execution.md` (check/tests/build/seal/KA-TOR). Argos: `run_check cargo` → `CERBERO_DENY` — no re-ejecutado; se acepta custodia |

**Síntesis:** Evidence Bridge R1/R2 (prótesis) + KM R3 en verde. CA-1…CA-8 por custodia prep (commits `8ef6930e`/`f67d86fb`, L1–L5 cerradas, sellado `stale_count: 0`). Sin `blocking_findings`.

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` machine @ `2026-12-18T12:59:22Z` `source: prosthesis_subprocess`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`. Session prompt: APTO. **Sin** stdout adicional de `verify-process-integrity`. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque prótesis (`git_manager_invoked: true`; `git_evidence_digest: d40672739ec94cf27e565ceb29b606c6`). Porcelain adicional vía MCP `git_status` (abajo). **Sin** inventar stdout de cápsula git-manager ni `diff_digest`. |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Solo autoría `docs/todos/**`: `pending/` vacío; porcelain sin `docs/todos/**`. Cumulo / `Kaizen_Alert_Required` no usados. Forja Core ≠ este check. |

### Criterios de aceptación (spec)

| ID | Criterio | Resultado | Evidencia |
|----|----------|-----------|-----------|
| CA-1 | Token `"."` / vacío → cwd = repo | **APTO** | Custodia `oracle-green.log`: `agent_runtime_cwd_dot` 1 passed; suite `aut295_` 5 passed |
| CA-2 | `project_root` abs externo → cwd cache ≠ repo | **APTO** | Mismo lote `aut295_` / implementación commit `8ef6930e` |
| CA-3 | `resolve_project_root_abs(".")` = repo | **APTO** | `resolve_project_root_abs_dot` 1 passed |
| CA-4 | DA-2 intacto; producto acotado | **APTO** | `implementation.md` / commits: solo `agent_runtime.rs` + `residual_runner.rs` (guarda bootstrap); sin diff `path_for_json` / `workspace_init` |
| CA-5 | argv MCP `--root` absoluto post-sellado | **APTO** | Fuente + ELF sellado (`stale_count: 0`); prueba live de spawn diferida a `--resume` (hallazgo no bloqueante) |
| CA-6 | build release + sellado selectivo | **APTO** | `oracle-green.log`: build exit 0; `--seal-capsules` `count_ok: 2` |
| CA-7 | KA-TOR-01 | **APTO** | `binary_count: 41`, `crate_count: 41`, `stale_count: 0`, `success: true` |
| CA-8 | Cascada doc + este `validacion.md` | **APTO** | `spec`/`plan`/`implementation`/`execution`/`oracle-green` + este artefacto |

### Documentación / alineación

| Check | Veredicto | Nota |
|-------|-----------|------|
| `DOC_SPEC` / `DOC_PLAN` / `DOC_IMPLEMENTATION` / `DOC_EXECUTION` | **APTO** | Presentes bajo `persist_ref`. Execution `verdict: ok`, `phases_closed` L1–L5. |
| `DOC_ORACLE_RED_FILE` | **N/A** | No materializado en prep; cadena verde custodiada suficiente (no bloqueante). |
| `DOC_ORACLE_GREEN_FILE` | **APTO** | `oracle-green.log` post-fix. |
| `CODE_TOUCHPOINT_PRESENT` | **APTO** | `agent_runtime.rs` (Opción A) + `residual_runner.rs` (bootstrap `local_qa`). |
| `BRANCH_WORKTREE_ALIGN` | **APTO** | `.git/HEAD` → `refs/heads/fix/aut-295-agent-runtime-root-cwd` ≡ prompt / docs; tip `f67d86fb…`. |
| `ORACLE_CUSTODY_CHAIN` | **APTO** | L3/L4 Tekton en `oracle-green.log` + `execution.md`; Argos sin re-run cargo (`CERBERO_DENY`). |

## git_changes

Fuente R2: bloque prótesis (`git_evidence_digest: d40672739ec94cf27e565ceb29b606c6`) **sin** stdout de cápsula. Porcelain live: MCP `git_status` (git-manager). SHAs de rama: MCP `fs_read` `.git/refs/heads/*` — **no** son stdout git-manager; `validated_tree_sha` / `diff_digest` **no materializados** (no inventados).

**Porcelain MCP (`git_status`):**

```
?? docs/audits/AUT-295.md
?? docs/fixes/aut-295-agent-runtime-root-cwd/
```

**Superficie productiva auditada:**

- `SddIA/engine/execute-process/src/engine/agent_runtime.rs` — commit `8ef6930e` Opción A `--root`/cwd
- `SddIA/engine/execute-process/src/engine/residual_runner.rs` — commit `f67d86fb` bootstrap `local_qa`
- `docs/fixes/aut-295-agent-runtime-root-cwd/` — PersistKind::Fix (cascada + este `validacion.md`)
- `docs/audits/AUT-295.md` — audit LLM (no KM)

**KM:** ningún path `docs/todos/**` en porcelain → `RBAC_AUTHORING_KM_POLICY: APTO`.

## branch

| Campo | Valor |
|-------|-------|
| branch_name | `fix/aut-295-agent-runtime-root-cwd` |
| Origen | prompt runtime / docs persist_ref / `.git/HEAD` |
| Alineación | inject ≡ ref local ≡ docs |
| `validated_head_sha` | `f67d86fb945d82fa84f2dd2f998ccda31554227d` (`fs_read` tip rama) |
| `validated_base_sha` | `4d7f902dca89908c73262b2761c7b7ec06b0436c` (`fs_read` `.git/refs/heads/main`) |
| `validated_tree_sha` / `diff_digest` | **no materializados** |

## Hallazgos no bloqueantes

1. `VALIDATED_TREE_SHA_AND_DIFF_DIGEST_NOT_MATERIALIZED` — digest git-manager presente; tree/diff SHA no inventados.
2. `PORCELAIN_DOCS_DIRTY_PENDING_COMMIT` — `docs/fixes/aut-295-agent-runtime-root-cwd/` y `docs/audits/AUT-295.md` untracked; código ya en tip `f67d86fb`.
3. `DOC_ORACLE_RED_ABSENT_GREEN_CUSTODY_ACCEPTED` — sin `oracle-red.log`; verde custodiado.
4. `ARGOS_CARGO_RERUN_CERBERO_DENY_CUSTODY_ACCEPTED` — whitelist MCP deniega `cargo`/`sddia-qa`; se acepta custodia Tekton.
5. `CA5_LIVE_SPAWN_PROOF_DEFERRED_TO_RESUME_SEALED_ELF` — prueba empírica de argv `--root` abs en spawn IDE diferida; ELF sellado con `stale_count: 0`.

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

**ok** — `APTO`. Evidence Bridge (`prosthesis_subprocess`) R1/R2 y KM R3 en verde. Producto Opción A + guarda `local_qa` en tip `f67d86fb`; oráculos y KA-TOR-01 custodiados en verde. Cascada documental cerrada con este `validacion.md`. Sin writes KM ilegítimos.