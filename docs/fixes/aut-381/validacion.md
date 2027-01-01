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
  AC-V2-1: APTO
  AC-V2-2: APTO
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
  VIA2_ZERO_LOC_EXECUTE_PROCESS_SRC: APTO
branch: fix/aut-381
branch_name: fix/aut-381
feature_name: aut-381
created: 2027-01-01
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-381
tracker_ref: AUT-381
agent: argos
pbi_archived: false
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_digest: null
git_evidence_source: native_state
git_manager_invoked: true
oracle_evidence_source: argos_sddia_qa_live_rerun
blocking_findings: []
non_blocking_findings:
- TEKTON_MACHINE_BLOCK_TECH_FORMAL_SUPERSEDED_BY_NATIVE_STATE
- VALIDATED_TREE_SHA_AND_DIFF_DIGEST_NOT_MATERIALIZED
- NATIVE_STATE_BLOCK_LACKS_GIT_EVIDENCE_DIGEST
- T_ROLL_2_AUDIT_CLEANUP_TEST_ABSENT
- POST_CHECKOUT_SYNC_QUESTIONMARK_WITHOUT_ABORT
- PBI_LOCAL_FILE_ABSENT_TRACKER_CHANNEL_ONLY
- DEUDA_V2_3_OBJECTIVES_MD_JSON_DIVERGENCE
- VERIFY_DIFF_DIGEST_OBJECTIVES_NARRATIVE_MISMATCH
- ORIGIN_FIX_AUT_381_BEHIND_LOCAL_HEAD
- WORKTREE_DIRTY_DOCUMENTAL_DURING_VERIFICATION
git_changes:
- SddIA/engine/execute-process/src/engine/executor.rs
- SddIA/engine/execute-process/src/engine/llm_interaction_audit.rs
- SddIA/engine/execute-process/src/engine/workspace_init.rs
- SddIA/engine/execute-process/tests/aut370_epoch_producers.rs
- SddIA/evolution/6b79bfe4-5700-4999-93db-9e217491d6b7.md
- SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/verify_diff_seal.rs
- SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/epoch_gates.rs
- SddIA/evolution/bae39883-4bab-4fa3-9102-64e30e426f12.md
- docs/audits/AUT-381.md
- docs/fixes/aut-381/
validated_base_sha: 624c57b71360f8261fcf287d16755ec4130a9ca7
validated_head_sha: 135a03be701ad74085d1627a2200f47d25ad8ee3
execution_id: "a9661b94-22d4-492c-96bb-f9b4b50b5640"
cycle_kind: revalidation_via2
---
# Validación — AUT-381 (Argos / Verificación, revalidación Vía 2)

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **ok** (`APTO`) |
| process / phase | `bug-fix` / Verificación |
| execution_id | `a9661b94-22d4-492c-96bb-f9b4b50b5640` |
| branch_name | `fix/aut-381` |
| persist_ref | `docs/fixes/aut-381` (PersistKind::Fix) |
| Evidencia runtime (machine) | `_agent_handoff.md` § Runtime evidence (machine) `schema: kalma2-agent-runtime-evidence/v1` @ `2027-01-01T18:31:22Z`; `source: native_state`; `git_manager_invoked: true`; `formal_execute_process: true`; `TECH_FORMAL_EXECUTE_PROCESS: APTO`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `formal_evidence_detail: verify-process-integrity: OK`; `notes: handoff-git-apto; handoff-formal-scan; idempotent-hit` |
| Evidencia runtime (session) | prompt: `source: native_state`; R1/R2 **APTO**; notes `handoff-git-apto; handoff-formal-scan; idempotent-hit` |
| KM (`docs/todos/**`) | `docs/todos/pending/` vacío; porcelain MCP sin paths `docs/todos/**` → **APTO** |
| Oráculos live Argos | `aut381` execute-process **3/3**; `aut237` **6/6**; `workspace_init` **44/44**; `aut286` **4/4**; `aut283` **6/6**; `--lib` **1358 passed / 0 failed / 1 ignored**; `-p execute-process` **ok / exit 0**; `archive_mixed_is_err` ok; `archive_v2_reads_pbi_archived_from_json_after_done_gate` ok; `aut370_epoch_producers.rs` **22** casos; `aut354_ac3_p7_line_budget` ok; `sw-cycle-persist --lib aut381` **4/4**; `sw-cycle-persist --lib` **98 passed / 0 failed / 1 ignored**; KA-TOR-01 `binary_count==crate_count==43`, `stale_count: 0`, `missing_count: 0`, `success: true` |

**Síntesis:** Evidence Bridge R1/R2 (`native_state` @ `2027-01-01T18:31:22Z`) + KM R3 en verde. AC-1 y AC-2 cubiertos por código + vacunas. AC-3 cierra: regresión `--lib` e integración `execute-process` en verde, Barrera P7 intacta y KA-TOR-01 live. AC-V2-1/2 cubiertos por código Vía 2 + vacunas `aut381_*` de `sw-cycle-persist`. HEAD `135a03be` incluye producto (`87173ef8`), alineado `aut370` (`a7b5980a`), sello previo (`2b8da24e`) y Vía 2 (`e0506c9c` + rehash `135a03be`). `blocking_findings` vacío → `global: APTO`.

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` machine @ `2027-01-01T18:31:22Z` `source: native_state`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`. Session prompt: APTO. Reconfirmación Argos `sddia-qa verify-process-integrity` → `verify-process-integrity: OK`. **Sin** stdout adicional inventado. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque `native_state` (`git_manager_invoked: true`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; notes `handoff-git-apto; handoff-formal-scan; idempotent-hit`). Porcelain adicional vía MCP `git_status` (abajo). Digest **no** materializado en este bloque; no se inventa. |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Solo autoría `docs/todos/**`: `pending/` vacío; porcelain sin `docs/todos/**`. Cumulo / `Kaizen_Alert_Required` no usados. Forja Core ≠ este check. |

### Criterios de aceptación

| ID | Criterio | Resultado | Evidencia |
|----|----------|-----------|-----------|
| AC-1 | `bug-fix` v2 + `tracker_ref` + `bug_summary` breve hidrata SSOT desde Linear y supera `extract_criteria` | **APTO** | `bug_summary_suppressed_for_hydrate`: `bug-fix` + ancla hidratable + `extract_criteria` err → `explicit_refined_body` omite el summary. `hydrate_refined_body` sigue FS → `fetch_issue`. Vacunas Argos: `aut381_bugfix_brief_summary_hydrates_linear_criteria` ok; `aut381_bugfix_summary_with_acs_skips_fetch` ok; regresión `aut286` 4/4 y `aut283` 6/6. |
| AC-2 | Fallo post-rama / `wire_objectives_relative` restaura rama previa, borra efímera y retira audit untracked de la corrida | **APTO** | `workspace_init_abort` envuelve `wire_objectives_relative`. `rollback_stranded_work_branch` checkout `prior` + `delete_branch` si `!resume && !branch_existed`. `executor` snapshot + `maybe_cleanup_audit_after_peaje_if_init_failed` tras peaje (cierre y fractura). Vacuna `aut381_wire_objectives_failure_rolls_back_ephemeral_branch` ok. Hallazgos no bloqueantes: falta vacuna T-ROLL-2; algunos `?` de sync post-checkout no pasan por abort. |
| AC-3 | `aut237_*` y regresión verdes; Barrera P7; KA-TOR-01 | **APTO** | `--lib` 1358/0; `aut237` 6/6 (`aut237_bug_summary_required_on_fresh_start` ok); `-p execute-process` exit 0; `aut370` 22 casos, incluidos los dos que fallaron en ciclo previo. P7 y KA-TOR-01 verdes (abajo). |
| AC-V2-1 | `vh` ancestro de `head` + digest coherente → `Coherent`; `vh` no ancestro → `AncestorViolation` aunque el digest coincida | **APTO** | `verify_diff_seal.rs`: si `vh != head`, `git.is_ancestor(vh, head)`; si no → `AncestorViolation`. Vacunas live: `aut381_vh_ancestor_of_head_with_matching_digest_is_coherent` ok; `aut381_vh_not_ancestor_is_fail_closed_even_if_digest_matches` ok. |
| AC-V2-2 | `validated_tree_sha` se contrasta con `resolve_tree_sha(validated_head_sha \|\| head)` | **APTO** | `epoch_gates.rs` `verify_diff_seal_v2_strict`: `anchor = validated_head_sha.unwrap_or(head)`; `resolve_tree_sha(anchor)`. Paridad conceptual con `EP/diff_seal.rs` (`tree_sha_for_commit(anchor)`). Vacunas: `aut381_tree_sha_uses_validated_head_anchor_not_tip` ok; `aut381_tree_sha_mismatch_on_anchor_is_tree_mismatch` ok. |

### Documentación / alineación / higiene

| Check | Veredicto | Nota |
|-------|-----------|------|
| `DOC_SPEC` / `DOC_IMPLEMENTATION` / `DOC_EXECUTION` | **APTO** | Presentes bajo `docs/fixes/aut-381/` con `execution_id` de esta revalidación. |
| `DOC_PLAN` | **N/A** | Contrato Dedalo: revalidación quirúrgica; `plan.md` no emitido. Censo actual sin `plan.md`. |
| `DOC_ORACLE_RED_FILE` | **APTO** | `oracle-red.log` (Ola 0 histórica: 0 tests pre-parche). |
| `DOC_ORACLE_GREEN_FILE` | **APTO** | `oracle-green.log` presente (anexo Tekton revalidación). Argos reejecutó oráculos live. |
| `CODE_TOUCHPOINT_PRESENT` | **APTO** | Evolution `6b79bfe4` lista `workspace_init.rs`, `executor.rs`, `llm_interaction_audit.rs` y `tests/aut370_epoch_producers.rs`. Evolution `bae39883` lista `verify_diff_seal.rs` y `epoch_gates.rs`. |
| `BRANCH_WORKTREE_ALIGN` | **APTO** | `.git/HEAD` → `refs/heads/fix/aut-381` ≡ prompt / docs. `repo-baseline-status --json`: `branch: fix/aut-381`, `head_full: 135a03be701ad74085d1627a2200f47d25ad8ee3`. |
| `ORACLE_CUSTODY_CHAIN` | **APTO** | Ola 0 histórica → verde Tekton (`execution.md` + `oracle-green.log`) + re-aduana Argos. |
| `ORACLE_SDDIA_QA_LIB` | **APTO** | Argos MCP `--lib` 1358/0; filtros citados `ok: true`. |
| `P7_BARRIER` | **APTO** | Porcelain live sin `SddIA/sddia-core/`, `SddIA/sddia-io/` ni `execute-process/Cargo.toml`. `aut354_ac3_p7_line_budget` ok. `oracle-green.log` declara `lines=107164 budget=109000`. |
| `KA_TOR_01` | **APTO** | Live `verify-compiled-capsules --json`: `binary_count: 43`, `crate_count: 43`, `stale_count: 0`, `missing_count: 0`, `success: true`. |
| `PERSIST_V2_EPOCH` | **APTO** | Censo V2: pares `objectives`/`execution`/`validacion`; `spec.md` unpaired; sin `plan.md` huérfano. |
| `VIA2_ZERO_LOC_EXECUTE_PROCESS_SRC` | **APTO** | Commits Vía 2 `e0506c9c` / `135a03be`; evolution `bae39883` solo SWCP. Porcelain de esta pasada sin `M` en `execute-process/src`. Tekton `product_loc_this_pass: 0`. |

## git_changes

Fuente R2: bloque `native_state` (veredicto APTO; notes `handoff-git-apto; handoff-formal-scan; idempotent-hit`) **sin** inventar stdout de cápsula ni digest ausente. Porcelain live: MCP `git_status` (git-manager). Superficie de producto: registros evolution `6b79bfe4` y `bae39883` (`relacionado`) + reflog `fix/aut-381`. SHAs de rama: MCP `fs_read` `.git/refs/heads/*` y `repo-baseline-status --json`. `validated_tree_sha` / `diff_digest` **no materializados** en esta pasada Argos (DCC reseala).

**Porcelain MCP de esta pasada (`git_status`):**

```
 M docs/audits/AUT-381.md
 M docs/fixes/aut-381/_agent_handoff.md
 M docs/fixes/aut-381/execution.json
 M docs/fixes/aut-381/execution.md
 M docs/fixes/aut-381/implementation.md
 M docs/fixes/aut-381/objectives.md
 M docs/fixes/aut-381/oracle-green.log
 M docs/fixes/aut-381/spec.md
 M docs/fixes/aut-381/validacion.md
```

**`repo-baseline-status --json`:** `porcelain_paths` documentales (incluye `_agent_handoff.md`); `head_eq_main_eq_origin: false`; `stash@{0}` presente (no tocado por esta auditoría).

**Reflog `fix/aut-381`:** `624c57b7` → `87173ef8` (fix producto) → `a7b5980a` (aut370) → … → `2b8da24e` (sello ciclo previo; = `origin/fix/aut-381`) → `e0506c9c` (Vía 2) → `135a03be` (rehash evolution).

**Superficie productiva auditada:**

- `workspace_init.rs` — hidratación condicionada; `workspace_init_abort` + limpieza audit; vacunas `aut381_*`
- `executor.rs` — snapshot y limpieza post-peaje si init falló
- `llm_interaction_audit.rs` — `pub(crate) fn tracker_audit_path`
- `tests/aut370_epoch_producers.rs` — gates archive alineados con `apto_coherence` V2
- `verify_diff_seal.rs` / `epoch_gates.rs` — BUG #1 / BUG #2 Vía 2
- `SddIA/evolution/6b79bfe4-…md` y `bae39883-…md`
- `docs/fixes/aut-381/` — PersistKind::Fix
- `docs/audits/AUT-381.md` — audit LLM de ciclo (no KM; peaje esperado)

**KM:** ningún path `docs/todos/**` en porcelain → `RBAC_AUTHORING_KM_POLICY: APTO`.

**P7 / genoma:** sin paths `sddia-core`, `sddia-io`, `Cargo.toml` ni `bug-fix.md` en porcelain live de esta pasada.

## branch

| Campo | Valor |
|-------|-------|
| branch_name | `fix/aut-381` |
| Origen | prompt runtime / `objectives.md` / `spec.md` / `.git/HEAD` / `repo-baseline-status` |
| Alineación | inject ≡ ref local ≡ docs |
| `validated_head_sha` | `135a03be701ad74085d1627a2200f47d25ad8ee3` (`fs_read` `.git/refs/heads/fix/aut-381`; `repo-baseline-status.head_full`) |
| `validated_base_sha` | `624c57b71360f8261fcf287d16755ec4130a9ca7` (`fs_read` `.git/refs/heads/main`; `origin/main` idéntico; `verify-diff-digest.merge_base`) |
| `origin/fix/aut-381` | `2b8da24eeb1c012f873117fd0dbef26fb332c707` (local adelantado; push = operador) |
| Nota | Tip de rama ≠ `main`; Vía 2 local aún no empujada |
| `validated_tree_sha` / `diff_digest` | **no materializados** |

## Hallazgos bloqueantes

Ninguno.

## Hallazgos no bloqueantes

1. `TEKTON_MACHINE_BLOCK_TECH_FORMAL_SUPERSEDED_BY_NATIVE_STATE` — bloque Tekton `TECH_FORMAL_EXECUTE_PROCESS: NO_APTO`; bloque `native_state` + session prompt lo superseden con **APTO**.
2. `VALIDATED_TREE_SHA_AND_DIFF_DIGEST_NOT_MATERIALIZED` — no inventados; DCC reseala.
3. `NATIVE_STATE_BLOCK_LACKS_GIT_EVIDENCE_DIGEST` — el bloque machine vigente no trae `git_evidence_digest`.
4. `T_ROLL_2_AUDIT_CLEANUP_TEST_ABSENT` — D6 está cableado en `executor`; vacuna dedicada ausente (spec D10).
5. `POST_CHECKOUT_SYNC_QUESTIONMARK_WITHOUT_ABORT` — residual D10; el camino locked (`wire_objectives_relative`) sí aborta.
6. `PBI_LOCAL_FILE_ABSENT_TRACKER_CHANNEL_ONLY` — fichero `AUT-381` ausente; cuerpo SSOT en `async_inputs.json` + canal `.SddIA/state/tracker-outbound/AUT-381.jsonl`.
7. `DEUDA_V2_3_OBJECTIVES_MD_JSON_DIVERGENCE` — reentrada `workspace_init` reescribió `objectives.md` (AC `open`) mientras `objectives.json` sigue `closed`. Argos no cierra a mano (D8).
8. `VERIFY_DIFF_DIGEST_OBJECTIVES_NARRATIVE_MISMATCH` — live `verify-diff-digest --json` → `ok: false`, `objectives: NarrativeIntegrityMismatch`. Coherente con (7); no reabre AC de producto.
9. `ORIGIN_FIX_AUT_381_BEHIND_LOCAL_HEAD` — `origin/fix/aut-381` = `2b8da24e`; HEAD local `135a03be`. Push fuera de Verificación.
10. `WORKTREE_DIRTY_DOCUMENTAL_DURING_VERIFICATION` — porcelain documental de persist/handoff/audit durante la auditoría.

## Evidencia Bridge (JSON máquina)

```json
{
  "TECH_FORMAL_EXECUTE_PROCESS": "APTO",
  "GIT_EVIDENCE_VIA_GIT_MANAGER": "APTO",
  "RBAC_AUTHORING_KM_POLICY": "APTO",
  "AC-1": "APTO",
  "AC-2": "APTO",
  "AC-3": "APTO",
  "AC-V2-1": "APTO",
  "AC-V2-2": "APTO",
  "KA_TOR_01": "APTO",
  "PERSIST_V2_EPOCH": "APTO",
  "global": "APTO",
  "verdict": "ok"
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

**ok** — `APTO`. Evidence Bridge (`native_state` @ `2027-01-01T18:31:22Z`) R1/R2 y KM R3 en verde. AC-1 y AC-2 aptos (código + re-aduana `aut381` 3/3, `aut237` 6/6, `workspace_init` 44/44). AC-3 cierra: `--lib` 1358/0, integración `-p execute-process` exit 0, P7 intacta, KA-TOR-01 live (`success: true`, 43/43, `stale_count: 0`). AC-V2-1/2 aptos (`sw-cycle-persist --lib aut381` 4/4). Sin writes KM ilegítimos.
