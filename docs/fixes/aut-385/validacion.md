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
  CODE_TOUCHPOINT_PRESENT: APTO
  DOC_SPEC: APTO
  DOC_PLAN: APTO
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  DOC_ORACLE_RED_FILE: N/A
  DOC_ORACLE_GREEN_FILE: APTO
  BRANCH_WORKTREE_ALIGN: APTO
  ORACLE_CUSTODY_CHAIN: APTO
  ORACLE_SDDIA_QA_LIB: APTO
  KA_TOR_01: APTO
  P7_BARRIER: APTO
  PERSIST_V2_EPOCH: APTO
git_changes:
- SddIA/tools/sw-cycle-persist/src/capsule_ops.rs
- SddIA/tools/sw-cycle-persist/src/main.rs
- SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/agent_writers.rs
- docs/fixes/aut-385/
- docs/audits/AUT-385.md
branch: fix/aut-385
branch_name: fix/aut-385
feature_name: aut-385
created: 2027-01-02
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-385
tracker_ref: AUT-385
pbi_ref: AUT-385
agent: argos
pbi_archived: false
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_digest: 69bcc01050ef0ab33ea451777ab9867b
git_evidence_source: prosthesis_subprocess
git_manager_invoked: true
oracle_evidence_source: argos_sddia_qa_live_rerun
blocking_findings: []
non_blocking_findings:
- ORACLE_RED_LOG_ABSENT
- EXECUTION_MD_VERDICT_OK_VS_HANDOFF_BLOCKED
- EXECUTION_MD_KA_TOR_TABLE_STALE_VS_LIVE_GREEN
- ORACLE_GREEN_CLAIMS_STALE_0_WHILE_TEKTON_REPORTED_STALE_5
- EXECUTION_JSON_HEADER_TAREA_STALE_PROJECTION
- PLAN_JSON_PHASES_STILL_PENDING
- EVOLUTION_MATERIAL_UNREGISTERED_DCC_GATE
- PBI_LOCAL_FILE_ABSENT_TRACKER_CHANNEL_AND_REFINE
- ORIGIN_FIX_BRANCH_ABSENT
- WORKTREE_DIRTY_HANDOFF_DURING_VERIFICATION
- VALIDATED_TREE_SHA_AND_DIFF_DIGEST_NOT_MATERIALIZED
- MCP_MATERIALIZE_READS_JSON_SSOT_NOT_MD_FRONTMATTER
validated_base_sha: aacd9cdb015cd5aa5b79269705eb321a156edb97
validated_head_sha: 2cd8b8110f9543fa56eccf835bd7d3e8de71cb41
execution_id: "9443fb5c-ce4e-4d88-9d1f-7f72e8e373da"
---
# Validación — AUT-385 (Argos / Verificación)

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **ok** (`APTO`) |
| process / phase | `bug-fix` / Verificación |
| execution_id | `9443fb5c-ce4e-4d88-9d1f-7f72e8e373da` |
| branch_name | `fix/aut-385` |
| persist_ref | `docs/fixes/aut-385` (PersistKind::Fix) |
| Evidencia runtime (machine) | `_agent_handoff.md` § Runtime evidence (machine) `schema: kalma2-agent-runtime-evidence/v1` @ `2027-01-02T16:47:56Z`; `source: prosthesis_subprocess`; `git_manager_invoked: true`; `formal_execute_process: true`; `TECH_FORMAL_EXECUTE_PROCESS: APTO`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `git_evidence_digest: 69bcc01050ef0ab33ea451777ab9867b`; `formal_evidence_detail: verify-process-integrity: OK` |
| Evidencia runtime (session) | prompt: `source: prosthesis_subprocess`; R1/R2 **APTO**; notes `(none)` |
| KM (`docs/todos/**`) | `docs/todos/pending/` vacío; porcelain MCP sin paths `docs/todos/**`; sin fichero AUT-385 bajo `docs/todos/` → **APTO** |
| Oráculos live Argos | `aut385` lib **4/4**; `sw-cycle-persist --lib` **114 passed / 0 failed / 1 ignored**; cápsula `aut385` **5/5**; cápsula suite **11/11**; `aut354_ac3_p7_line_budget` ok; `verify-contracts-parity` `ok: true` (`checked_schemas: 19`); KA-TOR-01 `binary_count==crate_count==43`, `stale_count: 0`, `missing_count: 0`, `success: true`; `verify-process-integrity: OK` |

**Síntesis:** Evidence Bridge R1/R2 (`prosthesis_subprocess` @ `2027-01-02T16:47:56Z`) + KM R3 en verde. AC-1..AC-3 cubiertos por código + re-aduana live. HEAD `2cd8b811` sobre base `aacd9cdb`. `blocking_findings` vacío → `global: APTO`.

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` machine @ `2027-01-02T16:47:56Z` `source: prosthesis_subprocess`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`. Session prompt: APTO. Reconfirmación Argos `sddia-qa verify-process-integrity` → `verify-process-integrity: OK`. **Sin** stdout adicional inventado. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque `prosthesis_subprocess` (`git_manager_invoked: true`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `git_evidence_digest: 69bcc01050ef0ab33ea451777ab9867b`). Porcelain adicional vía MCP `git_status` (abajo). |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Solo autoría `docs/todos/**`: `pending/` vacío; porcelain sin `docs/todos/**`; 0 hits AUT-385. Cumulo / `Kaizen_Alert_Required` no usados. Forja Core ≠ este check. |

### Criterios de aceptación

| ID | Criterio | Resultado | Evidencia |
|----|----------|-----------|-----------|
| AC-1 | Write o PatchState de `ArtifactSlot::Validacion` con `global: apto` en V2 invoca close idempotente; criteria matching dejan de estar `open` | **APTO** | `capsule_ops.rs`: tras `store.write` / `store.patch_state` exitoso, si `is_validacion` invoca `close_objectives_criteria_from_validacion` y propaga `Err`. Live cápsula: `aut385_capsule_write_validacion_apto_closes_matching_criteria` ok; `aut385_capsule_patch_validacion_apto_closes_matching_criteria` ok; `aut385_capsule_write_validacion_apto_idempotent` ok; `aut385_capsule_write_validacion_no_apto_leaves_open` ok; `aut385_capsule_write_objectives_does_not_close` ok. Suite cápsula **11/11**. |
| AC-2 | Extractor excluye tablas `## Git` y filas ajenas a tareas/fases; tests de regresión en `sw-cycle-persist` | **APTO** | `extract_execution_payload_from_md` usa `operative_table_rows_from_body`: exclusión `## Git` / `## Git …`; tabla operativa (cabecera Tarea/Fase/Task/Phase o ids tipo `L0`); omite cabecera y filas no-tarea. `parse_table_rows` global intacto. Live `--lib aut385`: **4/4** (`aut385_git_table_first_does_not_pollute_execution_payload`, `aut385_git_table_after_tasks_does_not_pollute`, `aut385_oracle_table_is_not_execution_items`, `aut385_frontmatter_phases_closed_inline_preserved`). Regresión `extract_execution_phases_closed_from_done_rows` en suite **114/0/1**. |
| AC-3 | P7 + KA-TOR-01 | **APTO** | Live `aut354_ac3_p7_line_budget` ok. `gate-evolution --range` paths materiales: `agent_writers.rs`, `capsule_ops.rs`, `main.rs` (0 `execute-process/src`, 0 `sddia-core/`, 0 `execute-process/Cargo.toml`). Live `verify-compiled-capsules --json`: 43/43, `stale_count: 0`, `missing_count: 0`, `success: true`. |

### Documentación / alineación / higiene

| Check | Veredicto | Nota |
|-------|-----------|------|
| `DOC_SPEC` / `DOC_PLAN` / `DOC_IMPLEMENTATION` / `DOC_EXECUTION` | **APTO** | Presentes bajo `docs/fixes/aut-385`. `execution.md` narra `verdict: ok` y L4 applied, con tabla de oráculos aún en `stale_count: 5`; el handoff Tekton cerró `blocked`. La re-aduana Argos live cierra cápsulas (hallazgos no bloqueantes). |
| `DOC_ORACLE_RED_FILE` | **N/A** | `oracle-red.log` ausente en el censo. No se inventa rojo. Los tests `aut385_*` live pasan; L0 no es AC del PBI. |
| `DOC_ORACLE_GREEN_FILE` | **APTO** | `oracle-green.log` presente; Argos reejecutó oráculos live. |
| `CODE_TOUCHPOINT_PRESENT` | **APTO** | Close en `capsule_ops.rs`; extractor en `agent_writers.rs`; tests cápsula en `main.rs`. |
| `BRANCH_WORKTREE_ALIGN` | **APTO** | `.git/HEAD` → `refs/heads/fix/aut-385` ≡ prompt / docs. `repo-baseline-status`: `branch: fix/aut-385`, `head_full: 2cd8b8110f9543fa56eccf835bd7d3e8de71cb41`. |
| `ORACLE_CUSTODY_CHAIN` | **APTO** | Verde Tekton (`oracle-green.log`) + re-aduana Argos live. Ola 0 sin log rojo (no bloqueante). |
| `ORACLE_SDDIA_QA_LIB` | **APTO** | Argos MCP `--lib` 114/0/1; filtros citados `ok: true`. |
| `P7_BARRIER` | **APTO** | Ver AC-3. |
| `KA_TOR_01` | **APTO** | Live `verify-compiled-capsules --json`: 43/43, `stale_count: 0`, `missing_count: 0`, `success: true`, perfiles `release`+`debug`. |
| `PERSIST_V2_EPOCH` | **APTO** | Pares `objectives`/`plan`/`execution`/`validacion`; `spec.md` unpaired. |

## git_changes

Fuente R2: bloque `prosthesis_subprocess` (veredicto APTO; digest `69bcc01050ef0ab33ea451777ab9867b`) **sin** inventar stdout de cápsula. Porcelain live: MCP `git_status` (git-manager). Superficie de producto: `implementation.md` + `sddia-qa gate-evolution --range` (paths materiales). SHAs: MCP `fs_read` `.git/refs/heads/*` y `repo-baseline-status --json`. `validated_tree_sha` / `diff_digest` **no materializados** (`verify-diff-digest`: `ok: true`, `checked: []`; aún no había `validacion.md` al consultar).

**Porcelain MCP de esta pasada (`git_status`), antes de materializar validacion:**

```
?? docs/audits/AUT-385.md
?? docs/fixes/aut-385/_agent_handoff.md
?? docs/fixes/aut-385/execution.json
?? docs/fixes/aut-385/plan.json
```

**`repo-baseline-status --json`:** `porcelain_paths` documentales (audit + persist json/handoff); `head_eq_main_eq_origin: false`; `stash@{0}` presente (no tocado).

**Reflog `fix/aut-385`:** `aacd9cdb` (creada desde HEAD) → `2cd8b811` (`fix(aut-385): cerrar objectives en cápsula Validacion y acotar extractor execution`).

**Superficie productiva auditada:**

- `SddIA/tools/sw-cycle-persist/src/capsule_ops.rs` — close tras Write/PatchState Validacion
- `SddIA/tools/sw-cycle-persist/src/main.rs` — tests `aut385_capsule_*`
- `SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/agent_writers.rs` — extractor acotado + tests `aut385_*`
- `docs/fixes/aut-385/` — PersistKind::Fix
- `docs/audits/AUT-385.md` — audit LLM de ciclo (no KM)

**KM:** ningún path `docs/todos/**` en porcelain → `RBAC_AUTHORING_KM_POLICY: APTO`.

**P7 / genoma:** `gate-evolution --range` no lista `sddia-core`, `execute-process/src`, `Cargo.toml` ni genoma `bug-fix.md`.

## branch

| Campo | Valor |
|-------|-------|
| branch_name | `fix/aut-385` |
| Origen | prompt runtime / `objectives.md` / `spec.md` / `.git/HEAD` / `repo-baseline-status` |
| Alineación | inject ≡ ref local ≡ docs |
| `validated_head_sha` | `2cd8b8110f9543fa56eccf835bd7d3e8de71cb41` |
| `validated_base_sha` | `aacd9cdb015cd5aa5b79269705eb321a156edb97` (`main` = `origin/main`) |
| `origin/fix/aut-385` | ausente (push = operador) |
| `validated_tree_sha` / `diff_digest` | **no materializados** |

## Hallazgos bloqueantes

Ninguno.

## Hallazgos no bloqueantes

1. `ORACLE_RED_LOG_ABSENT` — `oracle-red.log` no está en el censo; no se inventa captura Ola 0. Tests `aut385_*` live verdes.
2. `EXECUTION_MD_VERDICT_OK_VS_HANDOFF_BLOCKED` — `execution.md` `verdict: ok`; handoff Tekton `blocked` por KA-TOR-01 de aquella sesión.
3. `EXECUTION_MD_KA_TOR_TABLE_STALE_VS_LIVE_GREEN` — tabla de oráculos de `execution.md` conserva `stale_count: 5`; live Argos `verify-compiled-capsules` → `stale_count: 0`, `success: true`.
4. `ORACLE_GREEN_CLAIMS_STALE_0_WHILE_TEKTON_REPORTED_STALE_5` — `oracle-green.log` declara `stale_count=0` y `seal-capsules`; el transcript Tekton reportó `stale_count: 5`. La re-aduana live coincide con el log verde.
5. `EXECUTION_JSON_HEADER_TAREA_STALE_PROJECTION` — `execution.json` incluye `item-Tarea` / `phases_closed: Tarea` (proyección previa al extractor). El código vivo omite cabeceras; AC-2 se oracula con tests `--lib`.
6. `PLAN_JSON_PHASES_STILL_PENDING` — `plan.json` L0–L4 siguen `pending`; no es AC de producto.
7. `EVOLUTION_MATERIAL_UNREGISTERED_DCC_GATE` — `gate-evolution --range` exit 2 sobre los 3 paths de producto; no es AC de este PBI; aduana DCC/pre-PR.
8. `PBI_LOCAL_FILE_ABSENT_TRACKER_CHANNEL_AND_REFINE` — fichero `AUT-385` ausente; cuerpo en refine `item.refined.md`; canal `.SddIA/state/tracker-outbound/AUT-385.jsonl` (solo operaciones).
9. `ORIGIN_FIX_BRANCH_ABSENT` — rama local no empujada.
10. `WORKTREE_DIRTY_HANDOFF_DURING_VERIFICATION` — porcelain documental de persist/handoff/audit durante la auditoría.
11. `VALIDATED_TREE_SHA_AND_DIFF_DIGEST_NOT_MATERIALIZED` — no inventados; DCC reseala.
12. `MCP_MATERIALIZE_READS_JSON_SSOT_NOT_MD_FRONTMATTER` — intercept V2 reescribe narrativa y lee payload json existente; Argos sembró el par antes del `fs_write`.

## Evidencia Bridge (JSON máquina)

```json
{
  "TECH_FORMAL_EXECUTE_PROCESS": "APTO",
  "GIT_EVIDENCE_VIA_GIT_MANAGER": "APTO",
  "RBAC_AUTHORING_KM_POLICY": "APTO",
  "AC-1": "APTO",
  "AC-2": "APTO",
  "AC-3": "APTO",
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

**ok** — `APTO`. Evidence Bridge (`prosthesis_subprocess` @ `2027-01-02T16:47:56Z`) R1/R2 y KM R3 en verde. AC-1..AC-3 aptos (código + re-aduana `aut385` lib 4/4 y cápsula 5/5, `--lib` 114/0/1, P7 intacta, KA-TOR-01 live). Sin writes KM ilegítimos.
