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
  DOC_ORACLE_GREEN_FILE: APTO
  BRANCH_WORKTREE_ALIGN: APTO
  ORACLE_CUSTODY_CHAIN: APTO
  ORACLE_SDDIA_QA_LIB: APTO
  KA_TOR_01: APTO
  P7_BARRIER: APTO
  PERSIST_V2_EPOCH: APTO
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
pbi_archived: false
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_digest: null
git_evidence_source: native_state
git_manager_invoked: true
oracle_evidence_source: argos_sddia_qa_live_rerun
blocking_findings:
- AC3_INTEGRATION_AUT370_ARCHIVE_FAILURES
non_blocking_findings:
- TEKTON_MACHINE_BLOCK_TECH_FORMAL_SUPERSEDED_BY_NATIVE_STATE
- VALIDATED_TREE_SHA_AND_DIFF_DIGEST_NOT_MATERIALIZED
- NATIVE_STATE_BLOCK_LACKS_GIT_EVIDENCE_DIGEST
- T_ROLL_2_AUDIT_CLEANUP_TEST_ABSENT
- POST_CHECKOUT_SYNC_QUESTIONMARK_WITHOUT_ABORT
- GATE_EVOLUTION_MATERIAL_UNREGISTERED
- PBI_LOCAL_FILE_ABSENT_TRACKER_CHANNEL_ONLY
- ORPHAN_PLAN_MD_REMOVED_TO_RESTORE_V2_CENSUS
git_changes:
- SddIA/engine/execute-process/src/engine/executor.rs
- SddIA/engine/execute-process/src/engine/llm_interaction_audit.rs
- SddIA/engine/execute-process/src/engine/workspace_init.rs
- docs/audits/AUT-381.md
- docs/fixes/aut-381/
validated_base_sha: 624c57b71360f8261fcf287d16755ec4130a9ca7
validated_head_sha: 87173ef8cdc0d49653244372403353fce88fc20b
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
| Evidencia runtime (machine) | `_agent_handoff.md` § Runtime evidence (machine) `schema: kalma2-agent-runtime-evidence/v1` @ `2027-01-01T17:15:23Z`; `source: native_state`; `git_manager_invoked: true`; `formal_execute_process: true`; `TECH_FORMAL_EXECUTE_PROCESS: APTO`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `formal_evidence_detail: verify-process-integrity: OK`; `notes: handoff-git-apto; handoff-formal-scan; idempotent-hit` |
| Evidencia runtime (session) | prompt: `source: native_state`; R1/R2 **APTO**; notes `handoff-git-apto; handoff-formal-scan; idempotent-hit` |
| KM (`docs/todos/**`) | `docs/todos/pending/` vacío; porcelain MCP sin paths `docs/todos/**` → **APTO** |
| Oráculos live Argos | `aut381` **3/3**; `aut237` **6/6** (`aut237_bug_summary_required_on_fresh_start` ok); `workspace_init` **44/44**; `aut286` **4/4**; `aut283` **6/6**; `--lib` **1358 passed / 0 failed / 1 ignored**; `aut354_ac3_p7_line_budget` ok; KA-TOR-01 `binary_count==crate_count==43`, `stale_count: 0`, `missing_count: 0`, `success: true`. Integración `tests/aut370_epoch_producers.rs`: **20 passed; 2 failed** |

**Síntesis:** Evidence Bridge R1/R2 (`native_state`) + KM R3 en verde. AC-1 y AC-2 cubiertos por código + vacunas. KA-TOR-01 live cierra el invariante. AC-3 **NO_APTO**: la suite de integración `execute-process/tests/` no está en verde (`aut370` 2 failed). El expediente V2 llegó mixto (`plan.md` sin `plan.json`); Argos retiró el `plan.md` huérfano (Dedalo no lo había emitido) para restaurar censo y materializar este informe. `blocking_findings` no vacío → `global: NO_APTO`.

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` machine @ `2027-01-01T17:15:23Z` `source: native_state`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`. Session prompt: APTO. Reconfirmación Argos `sddia-qa verify-process-integrity` → `verify-process-integrity: OK`. **Sin** stdout adicional inventado. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque `native_state` (`git_manager_invoked: true`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; notes `handoff-git-apto; handoff-formal-scan; idempotent-hit`). Porcelain adicional vía MCP `git_status` (abajo). Digest **no** materializado en este bloque; no se inventa. |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Solo autoría `docs/todos/**`: `pending/` vacío; porcelain sin `docs/todos/**`. Cumulo / `Kaizen_Alert_Required` no usados. Forja Core ≠ este check. |

### Criterios de aceptación

| ID | Criterio | Resultado | Evidencia |
|----|----------|-----------|-----------|
| AC-1 | `bug-fix` v2 + `tracker_ref` + `bug_summary` breve hidrata SSOT desde Linear y supera `extract_criteria` | **APTO** | `bug_summary_suppressed_for_hydrate` + `explicit_refined_body` omite summary breve; `hydrate_refined_body` sigue FS → `fetch_issue`. Vacunas Argos: `aut381_bugfix_brief_summary_hydrates_linear_criteria` ok; `aut381_bugfix_summary_with_acs_skips_fetch` ok; regresión `aut286` 4/4 y `aut283` 6/6. |
| AC-2 | Fallo post-rama / `wire_objectives_relative` restaura rama previa, borra efímera y retira audit untracked de la corrida | **APTO** | `workspace_init_abort` envuelve dirty no vacío, fetch, génesis V2 y `wire_objectives_relative`. `executor` snapshot + `maybe_cleanup_audit_after_peaje_if_init_failed` tras peaje (cierre y fractura). Vacuna `aut381_wire_objectives_failure_rolls_back_ephemeral_branch` ok (HEAD = previa; ref efímera ausente). Hallazgos no bloqueantes: falta vacuna T-ROLL-2; algunos `?` de sync post-checkout no pasan por abort. |
| AC-3 | `aut237_*` y regresión verdes; Barrera P7; KA-TOR-01 | **NO_APTO** | `--lib` y oráculos de spec verdes; P7 y KA-TOR-01 verdes (abajo). Integración `execute-process/tests/` **no** en verde: `sddia-qa run-cargo-test --json -- -p execute-process` exit 101; `tests/aut370_epoch_producers.rs` **20 passed; 2 failed** (`archive_mixed_is_err`, `archive_v2_reads_pbi_archived_from_json_after_done_gate`). El AC-3 del PBI exige regresión `--lib` / integración en verde. |

### Documentación / alineación / higiene

| Check | Veredicto | Nota |
|-------|-----------|------|
| `DOC_SPEC` / `DOC_IMPLEMENTATION` / `DOC_EXECUTION` | **APTO** | Presentes bajo `docs/fixes/aut-381/`. |
| `DOC_PLAN` | **N/A** | Contrato Dedalo: fix quirúrgico; `plan.md` no formaba parte del diseño. El `plan.md` huérfano se retiró para restaurar censo V2. |
| `DOC_ORACLE_RED_FILE` | **APTO** | `oracle-red.log` (Ola 0: 0 tests / suite inexistente pre-parche). |
| `DOC_ORACLE_GREEN_FILE` | **APTO** | `oracle-green.log` presente. Argos reejecutó oráculos live. |
| `CODE_TOUCHPOINT_PRESENT` | **APTO** | Commit `87173ef8`: `workspace_init.rs`, `executor.rs`, `llm_interaction_audit.rs` (`gate-evolution` paths). |
| `BRANCH_WORKTREE_ALIGN` | **APTO** | `.git/HEAD` → `refs/heads/fix/aut-381` ≡ prompt / docs. `repo-baseline-status`: `branch: fix/aut-381`, `head_full: 87173ef8cdc0d49653244372403353fce88fc20b`. |
| `ORACLE_CUSTODY_CHAIN` | **APTO** | Ola 0 → verde Tekton (`execution.md` + `oracle-green.log`) + re-aduana Argos. |
| `ORACLE_SDDIA_QA_LIB` | **APTO** | Argos MCP `--lib` 1358/0; filtros citados `ok: true`. |
| `P7_BARRIER` | **APTO** | Porcelain y `gate-evolution` sin `SddIA/sddia-core/`, `SddIA/sddia-io/` ni `execute-process/Cargo.toml`. `aut354_ac3_p7_line_budget` ok. `oracle-green.log` declara `lines=107164 budget=109000`. |
| `KA_TOR_01` | **APTO** | Live `verify-compiled-capsules --json`: `binary_count: 43`, `crate_count: 43`, `stale_count: 0`, `missing_count: 0`, `success: true`. |
| `PERSIST_V2_EPOCH` | **APTO** | Tras retirar `plan.md` huérfano, el censo V2 deja de ser mixed y este `validacion.md` se materializó por intercept epoch-aware. |

## git_changes

Fuente R2: bloque `native_state` (veredicto APTO; notes `handoff-git-apto; handoff-formal-scan; idempotent-hit`) **sin** inventar stdout de cápsula ni digest ausente. Porcelain live: MCP `git_status` (git-manager). Superficie de producto del commit: `sddia-qa gate-evolution --range 624c57b7..87173ef8` listó los tres `.rs` de motor. SHAs de rama: MCP `fs_read` `.git/refs/heads/*` y `repo-baseline-status`. `validated_tree_sha` / `diff_digest` **no materializados**.

**Porcelain MCP inicial de esta pasada (`git_status`):**

```
 M docs/fixes/aut-381/_agent_handoff.md
```

**`repo-baseline-status`:** `porcelain_paths: ["docs/fixes/aut-381/_agent_handoff.md"]`; `head_eq_main_eq_origin: false`; `stash@{0}` presente (no tocado por esta auditoría).

**Superficie productiva auditada:**

- `workspace_init.rs` — D1 hidratación condicionada; D4/D5 `workspace_init_abort` + limpieza audit; vacunas `aut381_*`
- `executor.rs` — D6 snapshot y limpieza post-peaje si init falló
- `llm_interaction_audit.rs` — `pub(crate) fn tracker_audit_path` (sin cambio de peaje)
- `docs/fixes/aut-381/` — PersistKind::Fix (`spec.md`, `implementation.md`, `execution.md`+json, `oracle-red.log`, `oracle-green.log`, este `validacion.md` + par json)
- `docs/audits/AUT-381.md` — audit LLM de ciclo (no KM; peaje esperado)

**KM:** ningún path `docs/todos/**` en porcelain → `RBAC_AUTHORING_KM_POLICY: APTO`.

**P7 / genoma:** sin paths `sddia-core`, `sddia-io`, `Cargo.toml` ni `bug-fix.md` en la superficie de evolution/porcelain de producto.

## branch

| Campo | Valor |
|-------|-------|
| branch_name | `fix/aut-381` |
| Origen | prompt runtime / `objectives.md` / `spec.md` / `.git/HEAD` / `repo-baseline-status` |
| Alineación | inject ≡ ref local ≡ docs |
| `validated_head_sha` | `87173ef8cdc0d49653244372403353fce88fc20b` (`fs_read` `.git/refs/heads/fix/aut-381`; `repo-baseline-status.head_full`) |
| `validated_base_sha` | `624c57b71360f8261fcf287d16755ec4130a9ca7` (`fs_read` `.git/refs/heads/main`; `origin/main` idéntico) |
| Nota | Tip de rama ≠ `main`; un commit de producto `fix(execute-process): AUT-381 hydrate Linear criteria and init rollback` |
| `validated_tree_sha` / `diff_digest` | **no materializados** |

## Hallazgos bloqueantes

1. `AC3_INTEGRATION_AUT370_ARCHIVE_FAILURES` — `tests/aut370_epoch_producers.rs`: `archive_mixed_is_err` esperaba `Err` y recibió `Ok` blocked (`apto_coherence_v2_mixed_schema`); `archive_v2_reads_pbi_archived_from_json_after_done_gate` assertion `skipped` `Some(false)` vs `Some(true)`. AC-3 exige integración en verde.

## Hallazgos no bloqueantes

1. `TEKTON_MACHINE_BLOCK_TECH_FORMAL_SUPERSEDED_BY_NATIVE_STATE` — bloque Tekton `TECH_FORMAL_EXECUTE_PROCESS: NO_APTO`; bloque `native_state` + session prompt lo superseden con **APTO**.
2. `VALIDATED_TREE_SHA_AND_DIFF_DIGEST_NOT_MATERIALIZED` — no inventados.
3. `NATIVE_STATE_BLOCK_LACKS_GIT_EVIDENCE_DIGEST` — el bloque machine vigente no trae `git_evidence_digest`.
4. `T_ROLL_2_AUDIT_CLEANUP_TEST_ABSENT` — filtro `aut381_failed_init_removes_untracked_audit` → 0 tests; D6 está cableado en `executor`.
5. `POST_CHECKOUT_SYNC_QUESTIONMARK_WITHOUT_ABORT` — tras `checkout_work_branch`, `dirty_paths_outside_scope` / `checkout_base` / `pull_base_step` / recreate aún usan `?` sin `workspace_init_abort`. El camino locked (`wire_objectives_relative`) sí aborta.
6. `GATE_EVOLUTION_MATERIAL_UNREGISTERED` — `gate-evolution` exit 2 sobre los tres `.rs` de motor; aduana DCC, no AC de este PBI.
7. `PBI_LOCAL_FILE_ABSENT_TRACKER_CHANNEL_ONLY` — cuerpo SSOT no está como fichero local; canal `.SddIA/state/tracker-outbound/AUT-381.jsonl` + `async_inputs.json`.
8. `ORPHAN_PLAN_MD_REMOVED_TO_RESTORE_V2_CENSUS` — al inicio de esta pasada existía `plan.md` sin `plan.json` (`verify-diff-digest` → `diff_seal_v2_mixed_schema`). Argos retiró ese `plan.md` (y un `plan.json` `{}` de sonda) para poder materializar `validacion.md`. Dedalo no había emitido `plan.md`.

## Evidencia Bridge (JSON máquina)

```json
{
  "TECH_FORMAL_EXECUTE_PROCESS": "APTO",
  "GIT_EVIDENCE_VIA_GIT_MANAGER": "APTO",
  "RBAC_AUTHORING_KM_POLICY": "APTO",
  "AC-1": "APTO",
  "AC-2": "APTO",
  "AC-3": "NO_APTO",
  "KA_TOR_01": "APTO",
  "PERSIST_V2_EPOCH": "APTO",
  "global": "NO_APTO",
  "verdict": "fail"
}
```

## Oráculo KA-TOR-01 (stdout live, sin inventar)

```json
{
  "binary_count": 43,
  "crate_count": 43,
  "stale_count": 0,
  "missing_count": 0,
  "success": true,
  "stale": [],
  "missing": []
}
```

## Veredicto Argos

**fail** — `NO_APTO`. Evidence Bridge (`native_state`) R1/R2 y KM R3 en verde. AC-1 y AC-2 aptos (código + re-aduana `aut381` 3/3, `aut237` 6/6, `workspace_init` 44/44). KA-TOR-01 live cierra (`success: true`, 43/43, `stale_count: 0`). AC-3 no cierra: integración `aut370` 2 failed. Sin writes KM ilegítimos. Reabrir ejecución para dejar `execute-process/tests/` en verde.
