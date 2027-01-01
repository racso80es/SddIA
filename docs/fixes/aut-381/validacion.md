---
global: NO_APTO
verdict: fail
checks:
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC-1: APTO
  AC-2: APTO
  AC-3: NO_APTO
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
  KA_TOR_01: NO_APTO
  P7_BARRIER: APTO
branch: fix/aut-381
branch_name: fix/aut-381
feature_name: aut-381
created: 2027-01-01
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-381
tracker_ref: AUT-381
execution_id: cd5623c5-0b37-465b-ba6f-76cb2309fd8e
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_digest: 42ecdc464766ffe1135dedcfb6058583
git_evidence_source: prosthesis_subprocess
git_manager_invoked: true
oracle_evidence_source: tekton_custody_plus_argos_sddia_qa_rerun
blocking_findings:
- KA_TOR_01_STALE_EXECUTE_PROCESS_AND_SDDIA_QA
- AC3_BINARY_COUNT_NE_CRATE_COUNT
non_blocking_findings:
- TEKTON_MACHINE_BLOCK_TECH_FORMAL_SUPERSEDED_BY_PROSTHESIS
- VALIDATED_TREE_SHA_AND_DIFF_DIGEST_NOT_MATERIALIZED
- PORCELAIN_CODE_AND_DOCS_DIRTY_PENDING_COMMIT
- DOC_PLAN_INTENTIONALLY_ABSENT
- DOC_ORACLE_GREEN_FILE_ABSENT_GREEN_IN_EXECUTION_AND_ARGOS_RERUN
- PROSTHESIS_BLOCK_LACKS_GIT_EVIDENCE_DIGEST_TEKTON_DIGEST_COPIED
- T_ROLL_2_AUDIT_CLEANUP_TEST_ABSENT
- POST_CHECKOUT_SYNC_QUESTIONMARK_WITHOUT_ABORT
- TEKTON_DECLARED_OK_WITH_KA_TOR_01_UNVERIFIED
git_changes:
- SddIA/engine/execute-process/src/engine/executor.rs
- SddIA/engine/execute-process/src/engine/llm_interaction_audit.rs
- SddIA/engine/execute-process/src/engine/workspace_init.rs
- docs/audits/AUT-381.md
- docs/fixes/aut-381/
validated_base_sha: 624c57b71360f8261fcf287d16755ec4130a9ca7
validated_head_sha: 624c57b71360f8261fcf287d16755ec4130a9ca7
---

# Validación — AUT-381 (Argos / Verificación)

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **fail** (`NO_APTO`) |
| process / phase | `bug-fix` / Verificación |
| execution_id | `cd5623c5-0b37-465b-ba6f-76cb2309fd8e` |
| branch_name | `fix/aut-381` |
| persist_ref | `docs/fixes/aut-381` (PersistKind::Fix) |
| Evidencia runtime (machine) | `_agent_handoff.md` § Runtime evidence (machine) `schema: kalma2-agent-runtime-evidence/v1` @ `2027-01-01T17:08:07Z`; `source: prosthesis_subprocess`; `git_manager_invoked: true`; `formal_execute_process: true`; `TECH_FORMAL_EXECUTE_PROCESS: APTO`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `formal_evidence_detail: verify-process-integrity: OK`; `notes: handoff-git-apto`. Bloque Tekton previo @ `17:08:03Z` tenía `TECH_FORMAL_EXECUTE_PROCESS: NO_APTO` + digest `42ecdc464766ffe1135dedcfb6058583` — **supersedido** por prótesis. |
| Evidencia runtime (session) | prompt: `source: prosthesis_subprocess`; R1/R2 **APTO**; notes `handoff-git-apto` |
| KM (`docs/todos/**`) | `docs/todos/pending/` vacío; porcelain MCP sin paths `docs/todos/**`; kitchen/historias/DeudaTecnica sin semillas de esta corrida → **APTO** |
| Oráculos | Re-aduana Argos MCP `sddia-qa`: `aut381` **3/3**; `aut237` **6/6**; `aut237_bug_summary_required_on_fresh_start` ok; `workspace_init` **44/44**; `aut286` **4/4**; `aut283` **6/6**; `aut354_ac3_p7_line_budget` ok. `verify-compiled-capsules --json` → `binary_count: 41`, `crate_count: 43`, `stale_count: 2`, `missing_count: 0`, `success: false` |

**Síntesis:** Evidence Bridge R1/R2 (prótesis) + KM R3 en verde. AC-1 y AC-2 cubiertos por código + vacunas. AC-3 **NO_APTO**: KA-TOR-01 falla en vivo (`execute-process:source_drift`, `sddia-qa:source_drift`). Tekton declaró `ok` con KA-TOR-01 no verificado; Argos no inventa éxito. `blocking_findings` no vacío → `global: NO_APTO`.

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` machine @ `2027-01-01T17:08:07Z` `source: prosthesis_subprocess`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`. Session prompt: APTO. Reconfirmación Argos `sddia-qa verify-process-integrity` → `verify-process-integrity: OK`. **Sin** stdout adicional inventado. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque prótesis (`git_manager_invoked: true`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; notes `handoff-git-apto`). Digest `42ecdc464766ffe1135dedcfb6058583` copiado del bloque Tekton @ `17:08:03Z` (prótesis no lo materializó). Porcelain adicional vía MCP `git_status` (abajo). **Sin** inventar stdout de cápsula ni `diff_digest`. |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Solo autoría `docs/todos/**`: `pending/` vacío; porcelain sin `docs/todos/**`. Cumulo / `Kaizen_Alert_Required` no usados. Forja Core ≠ este check. |

### Criterios de aceptación

| ID | Criterio | Resultado | Evidencia |
|----|----------|-----------|-----------|
| AC-1 | `bug-fix` v2 + `tracker_ref` + `bug_summary` breve hidrata SSOT desde Linear y supera `extract_criteria` | **APTO** | `bug_summary_suppressed_for_hydrate` + `explicit_refined_body` omite summary breve; `hydrate_refined_body` sigue FS → `fetch_issue`. Vacunas Argos: `aut381_bugfix_brief_summary_hydrates_linear_criteria` ok; `aut381_bugfix_summary_with_acs_skips_fetch` ok; regresión `aut286` 4/4 y `aut283` 6/6. |
| AC-2 | Fallo post-rama / `wire_objectives_relative` restaura rama previa, borra efímera y retira audit untracked de la corrida | **APTO** | `workspace_init_abort` envuelve dirty, fetch, génesis V2 y `wire_objectives_relative`. `executor` snapshot + `maybe_cleanup_audit_after_peaje_if_init_failed` tras peaje (cierre y fractura). Vacuna `aut381_wire_objectives_failure_rolls_back_ephemeral_branch` ok (HEAD = previa; ref efímera ausente). Hallazgos no bloqueantes: falta vacuna T-ROLL-2; algunos `?` de sync post-checkout no pasan por abort. |
| AC-3 | `aut237_*` y regresión verdes; Barrera P7; KA-TOR-01 | **NO_APTO** | Tests y P7 verdes (abajo). KA-TOR-01 **falla**: `sddia-qa verify-compiled-capsules --json` → `binary_count: 41` ≠ `crate_count: 43`; `stale`: `execute-process:source_drift`, `sddia-qa:source_drift`; `stale_count: 2`; `missing_count: 0`; `success: false`. El invariante exige `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. |

### Documentación / alineación / higiene

| Check | Veredicto | Nota |
|-------|-----------|------|
| `DOC_SPEC` / `DOC_IMPLEMENTATION` / `DOC_EXECUTION` | **APTO** | Presentes bajo `docs/fixes/aut-381/`. Execution Tekton `verdict: ok` con reserva KA-TOR-01; Argos no hereda ese `ok`. |
| `DOC_PLAN` | **N/A** | Contrato Dedalo: fix quirúrgico; `plan.md` no emitido. |
| `DOC_ORACLE_RED_FILE` | **APTO** | `oracle-red.log` (Ola 0: 0 tests / suite inexistente pre-parche). |
| `DOC_ORACLE_GREEN_FILE` | **N/A** | Sin `oracle-green.log`; verde en `execution.md` + re-aduana Argos. |
| `CODE_TOUCHPOINT_PRESENT` | **APTO** | Porcelain: `workspace_init.rs`, `executor.rs`, `llm_interaction_audit.rs`. |
| `BRANCH_WORKTREE_ALIGN` | **APTO** | `.git/HEAD` → `refs/heads/fix/aut-381` ≡ prompt / docs. `repo-baseline-status`: `branch: fix/aut-381`. |
| `ORACLE_CUSTODY_CHAIN` | **APTO** | Ola 0 → verde Tekton (`execution.md`) + re-aduana Argos. |
| `ORACLE_SDDIA_QA_LIB` | **APTO** | Argos MCP filtros `--lib` citados; todos `ok: true` / 0 failed. |
| `P7_BARRIER` | **APTO** | Porcelain sin `SddIA/sddia-core/`, `SddIA/sddia-io/` ni `execute-process/Cargo.toml`. `aut354_ac3_p7_line_budget` ok. Techo 109000 no reimpreso por el test; el oráculo de techo pasó. |
| `KA_TOR_01` | **NO_APTO** | Stdout live copiado del oráculo; no se reconstruyeron binarios en esta fase. |

## git_changes

Fuente R2: bloque prótesis (veredicto APTO; notes `handoff-git-apto`) **sin** inventar stdout de cápsula. Digest `42ecdc46…` solo en bloque Tekton. Porcelain live: MCP `git_status` (git-manager). SHAs de rama: MCP `fs_read` `.git/refs/heads/*` — **no** son stdout git-manager; `validated_tree_sha` / `diff_digest` **no materializados** (no inventados). `verify-diff-digest` no aportó digest de working tree.

**Porcelain MCP (`git_status`):**

```
 M SddIA/engine/execute-process/src/engine/executor.rs
 M SddIA/engine/execute-process/src/engine/llm_interaction_audit.rs
 M SddIA/engine/execute-process/src/engine/workspace_init.rs
?? docs/audits/AUT-381.md
?? docs/fixes/aut-381/
```

**Superficie productiva auditada:**

- `workspace_init.rs` — D1 hidratación condicionada; D4/D5 `workspace_init_abort` + limpieza audit; vacunas `aut381_*`
- `executor.rs` — D6 snapshot y limpieza post-peaje si init falló
- `llm_interaction_audit.rs` — `pub(crate) fn tracker_audit_path` (sin cambio de peaje)
- `docs/fixes/aut-381/` — PersistKind::Fix (`spec.md`, `implementation.md`, `execution.md`, `oracle-red.log`, este `validacion.md` + `validacion.json`)
- `docs/audits/AUT-381.md` — audit LLM de ciclo exitoso (no KM; peaje esperado)

**KM:** ningún path `docs/todos/**` en porcelain → `RBAC_AUTHORING_KM_POLICY: APTO`.

**P7 / genoma:** sin paths `sddia-core`, `sddia-io`, `Cargo.toml` ni `bug-fix.md` en porcelain.

## branch

| Campo | Valor |
|-------|-------|
| branch_name | `fix/aut-381` |
| Origen | prompt runtime / `objectives.md` / `spec.md` / `.git/HEAD` / `repo-baseline-status` |
| Alineación | inject ≡ ref local ≡ docs |
| `validated_head_sha` | `624c57b71360f8261fcf287d16755ec4130a9ca7` (`fs_read` `.git/refs/heads/fix/aut-381`) |
| `validated_base_sha` | `624c57b71360f8261fcf287d16755ec4130a9ca7` (`fs_read` `.git/refs/heads/main`; `origin/main` idéntico) |
| Nota | Tip de rama ≡ `main`; el diff vive en working tree — pendiente commit/DCC |
| `validated_tree_sha` / `diff_digest` | **no materializados** |

## Hallazgos bloqueantes

1. `KA_TOR_01_STALE_EXECUTE_PROCESS_AND_SDDIA_QA` — `verify-compiled-capsules --json` reporta `stale_count: 2` (`SddIA/target/release/execute-process` `execute-process:source_drift`; `SddIA/target/release/sddia-qa` `sddia-qa:source_drift`) y `success: false`. Blast de spec: recompilar `execute-process` (+ `sddia-qa` si aplica) release+debug. Argos no recompila en Verificación.
2. `AC3_BINARY_COUNT_NE_CRATE_COUNT` — `binary_count: 41` ≠ `crate_count: 43`. Dedalo custodió en diseño `binary_count==crate_count==43`, `stale_count: 0`, `success: true`. El invariante AC-3 no se cumple en esta entrega.

## Hallazgos no bloqueantes

1. `TEKTON_MACHINE_BLOCK_TECH_FORMAL_SUPERSEDED_BY_PROSTHESIS` — bloque Tekton `TECH_FORMAL_EXECUTE_PROCESS: NO_APTO`; prótesis + session prompt lo superseden con **APTO**.
2. `VALIDATED_TREE_SHA_AND_DIFF_DIGEST_NOT_MATERIALIZED` — no inventados.
3. `PORCELAIN_CODE_AND_DOCS_DIRTY_PENDING_COMMIT` — tres fuentes de motor + persist + audit dirty/untracked; tip SHA aún ≡ `main`.
4. `DOC_PLAN_INTENTIONALLY_ABSENT` — Dedalo no emitió `plan.md`; check `DOC_PLAN: N/A`.
5. `DOC_ORACLE_GREEN_FILE_ABSENT_GREEN_IN_EXECUTION_AND_ARGOS_RERUN` — sin `oracle-green.log`.
6. `PROSTHESIS_BLOCK_LACKS_GIT_EVIDENCE_DIGEST_TEKTON_DIGEST_COPIED` — digest solo en bloque Tekton.
7. `T_ROLL_2_AUDIT_CLEANUP_TEST_ABSENT` — no existe `aut381_failed_init_removes_untracked_audit_created_this_run`; D6 está cableado en `executor` pero sin vacuna T-ROLL-2.
8. `POST_CHECKOUT_SYNC_QUESTIONMARK_WITHOUT_ABORT` — tras `checkout_work_branch`, `checkout_base` / `pull_base_step` / recreate aún usan `?` sin `workspace_init_abort`. El camino locked (`wire_objectives_relative`) sí aborta.
9. `TEKTON_DECLARED_OK_WITH_KA_TOR_01_UNVERIFIED` — `execution.md` marcó AC-3 parcial y veredicto operativo `ok`; Argos cierra **fail**.

## Evidencia Bridge (JSON máquina)

```json
{
  "TECH_FORMAL_EXECUTE_PROCESS": "APTO",
  "GIT_EVIDENCE_VIA_GIT_MANAGER": "APTO",
  "RBAC_AUTHORING_KM_POLICY": "APTO",
  "AC-1": "APTO",
  "AC-2": "APTO",
  "AC-3": "NO_APTO",
  "KA_TOR_01": "NO_APTO",
  "global": "NO_APTO",
  "verdict": "fail"
}
```

## Oráculo KA-TOR-01 (stdout live, sin inventar)

```json
{
  "binary_count": 41,
  "crate_count": 43,
  "stale_count": 2,
  "missing_count": 0,
  "success": false,
  "stale": [
    {"name": "execute-process", "reason": "execute-process:source_drift"},
    {"name": "sddia-qa", "reason": "sddia-qa:source_drift"}
  ]
}
```

## Veredicto Argos

**fail** — `NO_APTO`. Evidence Bridge (`prosthesis_subprocess`) R1/R2 y KM R3 en verde. AC-1 y AC-2 aptos (código + re-aduana `aut381` 3/3, `aut237` 6/6, `workspace_init` 44/44). AC-3 no cierra: KA-TOR-01 live `success: false`, `stale_count: 2`, `binary_count != crate_count`. Sin writes KM ilegítimos. Reabrir ejecución para reseal de cápsulas release+debug y re-oráculo KA-TOR-01.
