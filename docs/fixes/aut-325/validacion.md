---
global: NO_APTO
verdict: blocked
checks:
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC-1: APTO
  AC-2: APTO
  AC-3: APTO
  AC-4: APTO
  AC-5: APTO
  DOC_SPEC: APTO
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  DOC_ORACLE_RED_FILE: APTO
  DOC_ORACLE_GREEN_FILE: APTO
  DOC_PLAN_PHASES: NO_APTO
git_changes:
  - SddIA/engine/execute-process/src/engine/cycle_persist/git_rev_resolver.rs
  - SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/reseal_validacion.rs
  - docs/audits/AUT-325.md
  - docs/fixes/aut-325/
branch: fix/aut-325
branch_name: fix/aut-325
feature_name: aut-325
created: 2026-12-22
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-325
tracker_ref: AUT-325
pbi_ref: AUT-325
document_id: PBI-PERS-0b
execution_id: f893bfe5-33ca-4245-be23-f584763fc945
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_source: prosthesis_subprocess
git_manager_invoked: true
oracle_evidence_source: tekton_custody_plus_argos_sddia_qa_rerun
blocking_findings:
  - PLAN_PHASES_PENDING_T0_T4
non_blocking_findings:
  - PORCELAIN_DIRTY_PENDING_COMMIT
  - HEAD_EQ_MAIN_WORKTREE_DIRTY
  - RG_INVENTORY_CERBERO_DENY_PROXY_FS_READ
  - LINEAR_ISSUE_BODY_NOT_MATERIALIZED
  - TREE_AND_DIGEST_NOT_MATERIALIZED
  - DOCS_AUDITS_AUT325_OUTSIDE_DOCS_FIXES
  - ORACLE_GREEN_FIRST_PASS_REBUILD_THEN_HOST_RESUME
validated_base_sha: 72793b065496479be3632d7f1f8a46ecec73e4e4
validated_head_sha: 72793b065496479be3632d7f1f8a46ecec73e4e4
---

# Validación — AUT-325 (Argos / Verificación)

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **blocked** (`NO_APTO`) |
| process / phase | `bug-fix` / Verificación |
| execution_id | `f893bfe5-33ca-4245-be23-f584763fc945` |
| branch_name | `fix/aut-325` |
| persist_ref | `docs/fixes/aut-325` (PersistKind::Fix) |
| Evidencia runtime (machine) | `_agent_handoff.md` § Runtime evidence (machine) `schema: kalma2-agent-runtime-evidence/v1` @ `2026-12-22T07:54:25Z`; `source: prosthesis_subprocess`; `git_manager_invoked: true`; `formal_execute_process: true`; `TECH_FORMAL_EXECUTE_PROCESS: APTO`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `git_evidence_digest: d059774bb2b22cb9c9e5b6ab253b3c00`; `formal_evidence_detail: verify-process-integrity: OK` |
| Evidencia runtime (session) | prompt: `source: prosthesis_subprocess`; R1/R2 **APTO**; `notes: (none)` |
| KM (`docs/todos/**`) | porcelain MCP sin paths `docs/todos/**` → **APTO** |
| Oráculos | Custodia Tekton `oracle-red.log` / `oracle-green.log`. Re-aduana Argos MCP `sddia-qa`: vacunas `aut325_*` verdes; `verify-compiled-capsules` 41/41 `stale_count: 0` |

**Síntesis:** El parche L1 y el reseal conservador cumplen AC-1…AC-5. Evidence Bridge R1/R2 y KM R3 en verde. `plan.md` declara T0–T4 con `status: pending`. `apto_coherence` C3 trata `pending` como fase abierta y, con `global: APTO`, rechazaría el cierre documental (`apto_coherence_open_phases`). Por eso el dictamen de ciclo es **NO_APTO** / **blocked** hasta que Tekton cierre esas fases en el frontmatter de `plan.md` (precedente AUT-324: T0–T5 `status: done`).

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | Bloque autoritativo `_agent_handoff.md` machine @ `2026-12-22T07:54:25Z` `source: prosthesis_subprocess`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`. Session prompt: APTO. Argos reconfirmó live MCP `sddia-qa verify-process-integrity` → `verify-process-integrity: OK`. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque prótesis (`git_manager_invoked: true`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; digest `d059774bb2b22cb9c9e5b6ab253b3c00`). Porcelain adicional vía MCP `git_status` (abajo). |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Solo autoría `docs/todos/**`: porcelain sin `docs/todos/**`. `docs/todos/pending/` vacío. Cumulo / `Kaizen_Alert_Required` no usados. Forja Core ≠ este check. |

### Criterios de aceptación

| ID | Criterio | Resultado | Evidencia |
|----|----------|-----------|-----------|
| AC-1 | `RepoGitRevResolver::diff_digest` usa `-c diff.renames=false`, excluye `{persist}/validacion.md` y `docs/**/validacion.md`, emite `sha256:` + hex | **APTO** | `fs_read` post-fix: `diff_digest` delega en `recompute_digest_excluding_validacion`. SSOT `diff_seal.rs` conserva argv canónico. Argos MCP `run-cargo-test -p execute-process --lib aut325_`: 3 passed (`aut325_repo_digest_matches_canonical_excluding_validacion`, `aut325_repo_digest_invariant_across_diff_renames_config`, `aut325_repo_digest_without_persist_fails_closed`). |
| AC-2 | Digest L1 == SSOT para el mismo `(repo, base, head, persist)`. Sin persist, fail-closed. Callers de digest usan `for_persist` | **APTO** | Vacuna de igualdad verde. `new(root).diff_digest` → `GitRevError::Graph`. `GitRevResolverPort::diff_digest(base, head)` intacto. Inventario Argos por `fs_read`: `mod.rs` solo `pub use`; `resolve.rs` recibe `&dyn GitRevResolverPort`; cápsula usa `RequestGit` / fake; `store_adapter.rs` no instancia el adaptador. `rg` vía MCP `run_check` → **CERBERO_DENY** (whitelist); stdout no inventado. Regresión `aut191_` 1 passed. |
| AC-3 | Reseal L1 conserva el cuerpo Markdown original de `validacion.md` | **APTO** | `fs_read` `reseal_validacion.rs`: fusión YAML + sufijo de cuerpo; sin plantilla. Argos MCP `run-cargo-test -p sw-cycle-persist --lib aut325_`: `aut325_reseal_preserves_body_and_extra_frontmatter` passed. |
| AC-4 | Reseal L1 conserva claves extra de frontmatter; sellos y checks canónicos se actualizan | **APTO** | Vacuna `aut325_reseal_canonicalizes_legacy_checks_without_dropping_extras` passed. Suite `--lib` sw-cycle-persist 28 passed. `reseal_` 3 passed, incluye legado `reseal_writes_canonical_sequence_and_seal`. |
| AC-5 | Alcance cerrado: cero diffs en `sddia-core`, `sddia-io`, `lancedb-memory-adapter`; puerto y ops de cápsula intactos; cero `docs/todos/`; rebuild KA-TOR-01 | **APTO** | Porcelain: solo los dos fuentes tocados + `docs/audits/AUT-325.md` + `docs/fixes/aut-325/`. `diff_seal.rs` fuera del porcelain. Argos MCP `verify-compiled-capsules --json`: `success: true`, `binary_count: 41`, `stale_count: 0`. `gate-allowlist-ratchet`: `violations: []`. |

### Documentación / alineación

| Check | Veredicto | Nota |
|-------|-----------|------|
| `DOC_SPEC` | **APTO** | `spec.md` D1–D7 y AC-1…AC-5; `plan.md` presente como blueprint |
| `DOC_IMPLEMENTATION` / `DOC_EXECUTION` | **APTO** | Presentes; `execution.md` `verdict: ok-oracles` y tabla T0–T4 `done` |
| `DOC_ORACLE_RED_FILE` | **APTO** | `oracle-red.log`: digest L1 `--binary` / hex desnudo; reseal plantilla |
| `DOC_ORACLE_GREEN_FILE` | **APTO** | `oracle-green.log` con re-cierre host; Argos reejecutó vacunas y KA-TOR-01 |
| `DOC_PLAN_PHASES` | **NO_APTO** | Frontmatter `plan.md`: T0, T1, T2, T3, T4 `status: pending`. C3 `open_status` incluye `pending` y no consulta `execution.md` cuando el plan ya marca la fase abierta. |
| `CODE_TOUCHPOINT_PRESENT` | **APTO** | Working tree: `git_rev_resolver.rs` + `reseal_validacion.rs` |
| `BRANCH_WORKTREE_ALIGN` | **APTO** | `.git/HEAD` → `refs/heads/fix/aut-325` ≡ prompt / docs |
| `ORACLE_CUSTODY_CHAIN` | **APTO** | Tekton logs + re-run Argos `sddia-qa` |

## git_changes

Fuente R2: bloque prótesis (`GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; digest `d059774bb2b22cb9c9e5b6ab253b3c00`). Porcelain live: MCP `git_status` (git-manager). SHAs de rama: MCP `fs_read` `.git/refs/heads/*` y `sddia-qa repo-baseline-status --json`. `validated_tree_sha` / `diff_digest` **no materializados** (HEAD = `main`; el parche vive en working tree).

**Porcelain MCP (`git_status`) — working tree actual:**

```
 M SddIA/engine/execute-process/src/engine/cycle_persist/git_rev_resolver.rs
 M SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/reseal_validacion.rs
?? docs/audits/AUT-325.md
?? docs/fixes/aut-325/
```

**0** paths `docs/todos/**`. **0** diffs en `sddia-core`, `sddia-io`, `lancedb-memory-adapter`, `diff_seal.rs`.

**Superficie productiva auditada:**

- `SddIA/engine/execute-process/src/engine/cycle_persist/git_rev_resolver.rs` — `persist_ref`, `for_persist`, digest delegado, fail-closed, vacunas `aut325_`
- `SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/reseal_validacion.rs` — fusión YAML + cuerpo, vacunas `aut325_`
- `docs/fixes/aut-325/` — PersistKind::Fix (`objectives.md`, `spec.md`, `plan.md`, `implementation.md`, `execution.md`, `oracle-red.log`, `oracle-green.log`, este `validacion.md`)
- `docs/audits/AUT-325.md` — audit LLM de proceso (no KM)

## branch

| Campo | Valor |
|-------|-------|
| branch_name | `fix/aut-325` |
| Origen | prompt runtime / docs persist_ref / `.git/HEAD` / `repo-baseline-status` |
| Alineación | inject ≡ ref local ≡ docs |
| `validated_head_sha` | `72793b065496479be3632d7f1f8a46ecec73e4e4` (`fs_read` `.git/refs/heads/fix/aut-325`; `repo-baseline-status.head_full`) |
| `validated_base_sha` | `72793b065496479be3632d7f1f8a46ecec73e4e4` (`fs_read` `.git/refs/heads/main`; `head_eq_main_eq_origin: true`) |
| Nota | Tip de rama **igual** a `main`; el parche vive en working tree dirty (aún no tip-committed) |
| `validated_tree_sha` / `diff_digest` | **no materializados** |

## Hallazgos bloqueantes

1. `PLAN_PHASES_PENDING_T0_T4` — `plan.md` frontmatter deja T0–T4 en `status: pending`. `check_c3_open_phases` marca esas fases abiertas aunque `execution.md` liste T0–T4 `done` y `phases_closed` con ids declarativos (`ola0_red`, …). Un `global: APTO` sería incoherente con la aduana MAN-44 / `validate_doc_closure_coherence`. Cierre: Tekton debe pasar esas fases a `done` (como AUT-324).

## Hallazgos no bloqueantes

1. `PORCELAIN_DIRTY_PENDING_COMMIT` — dos fuentes modificados + persist y audit untracked; el proceso aún no ha forjado commits de tarea.
2. `HEAD_EQ_MAIN_WORKTREE_DIRTY` — tip `fix/aut-325` = `main` @ `72793b06…`.
3. `RG_INVENTORY_CERBERO_DENY_PROXY_FS_READ` — inventario de callers vía `fs_read` de touchpoints conocidos; `rg` denegado.
4. `LINEAR_ISSUE_BODY_NOT_MATERIALIZED` — ACs auditados contra semilla inyectada + `spec.md` + árbol.
5. `TREE_AND_DIGEST_NOT_MATERIALIZED` — sello de árbol/digest pendiente de commit de entrega.
6. `DOCS_AUDITS_AUT325_OUTSIDE_DOCS_FIXES` — audit LLM de proceso, no higiene Git.
7. `ORACLE_GREEN_FIRST_PASS_REBUILD_THEN_HOST_RESUME` — el log conserva el primer rebuild denegado y el re-cierre host; Argos revalidó KA-TOR-01 en verde.

## Evidencia Bridge (JSON máquina)

```json
{
  "TECH_FORMAL_EXECUTE_PROCESS": "APTO",
  "GIT_EVIDENCE_VIA_GIT_MANAGER": "APTO",
  "RBAC_AUTHORING_KM_POLICY": "APTO",
  "DOC_PLAN_PHASES": "NO_APTO",
  "global": "NO_APTO",
  "verdict": "blocked"
}
```

## Veredicto Argos

**blocked** — `NO_APTO`. AC-1…AC-5 del parche L1/reseal en verde (vacunas reejecutadas; KA-TOR-01 41/41). Evidence Bridge y KM en verde. El cierre documental queda bloqueado por fases T0–T4 `pending` en `plan.md`.
