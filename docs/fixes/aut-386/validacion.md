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
- SddIA/sddia-io/src/execution_telemetry_build.rs
- SddIA/sddia-io/src/execution_telemetry_contracts.rs
- SddIA/engine/execute-process/tests/aut383_ppr_attestation_order.rs
- docs/fixes/aut-386/
- docs/audits/AUT-386.md
branch: fix/aut-386
branch_name: fix/aut-386
feature_name: aut-386
created: 2027-01-02
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-386
tracker_ref: AUT-386
pbi_ref: AUT-386
agent: argos
pbi_archived: false
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_source: prosthesis_subprocess
git_manager_invoked: true
oracle_evidence_source: argos_sddia_qa_live_rerun
blocking_findings: []
non_blocking_findings:
- ORACLE_RED_LOG_ABSENT
- PLAN_JSON_PHASES_STILL_PENDING
- EVOLUTION_MATERIAL_UNREGISTERED_DCC_GATE
- PBI_LOCAL_FILE_ABSENT_TRACKER_CHANNEL_ONLY
- ORIGIN_FIX_BRANCH_ABSENT
- WORKTREE_DIRTY_HANDOFF_DURING_VERIFICATION
- VALIDATED_TREE_SHA_AND_DIFF_DIGEST_NOT_MATERIALIZED
- HISTORICAL_ROLLUP_FILE_STILL_STORES_UNCLASSIFIED
- GIT_EVIDENCE_DIGEST_ABSENT_IN_PROSTHESIS_BLOCK
- TEKTON_SESSION_FORMAL_EXECUTE_PROCESS_NO_APTO_SUPERSEDED
- OBJECTIVES_STILL_OPEN_PENDING_VALIDACION_CLOSE
- MCP_MATERIALIZE_READS_JSON_SSOT_NOT_MD_FRONTMATTER
validated_base_sha: e4820dccaa77dbeaa81d7a0a04c4a989ee0ea814
validated_head_sha: 89dd4df3b26e66675050b44bdaeeb8dc98befe54
execution_id: "f633d27f-f692-4363-a834-05055114b963"
---
# Validación — AUT-386 (Argos / Verificación)

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **ok** (`APTO`) |
| process / phase | `bug-fix` / Verificación |
| execution_id | `f633d27f-f692-4363-a834-05055114b963` |
| branch_name | `fix/aut-386` |
| persist_ref | `docs/fixes/aut-386` (PersistKind::Fix) |
| Evidencia runtime (machine) | `_agent_handoff.md` § Runtime evidence (machine) `schema: kalma2-agent-runtime-evidence/v1` @ `2027-01-02T17:30:00Z`; `source: prosthesis_subprocess`; `git_manager_invoked: true`; `formal_execute_process: true`; `TECH_FORMAL_EXECUTE_PROCESS: APTO`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `formal_evidence_detail: verify-process-integrity: OK`; `notes: handoff-git-apto`. El bloque previo `tekton_session_subprocess` @ `2027-01-02T17:29:58Z` tenía `TECH_FORMAL_EXECUTE_PROCESS: NO_APTO`; Argos copia el bloque prosthesis de sesión. |
| Evidencia runtime (session) | prompt: `source: prosthesis_subprocess`; R1/R2 **APTO**; notes `handoff-git-apto` |
| KM (`docs/todos/**`) | `docs/todos/pending/` vacío; porcelain MCP sin paths `docs/todos/**`; sin fichero AUT-386 bajo `docs/todos/` → **APTO** |
| Oráculos live Argos | `aut386` **3/3**; `sddia-io --lib` **70/70**; `aut383` **8/8**; `aut365_normalize_prose_strips_markdown_and_bullets` ok; P7 `aut354_ac3_p7_line_budget` ok; `verify-contracts-parity` `ok: true` (`checked_schemas: 19`); KA-TOR-01 `binary_count==crate_count==43`, `stale_count: 0`, `missing_count: 0`, `success: true`; `verify-process-integrity: OK`; `telemetry-rollup` ventana `2027-01-02` **0 UNCLASSIFIED** (`DOC_COHERENCE` freq 1) |

**Síntesis:** Evidence Bridge R1/R2 (`prosthesis_subprocess` @ `2027-01-02T17:30:00Z`) + KM R3 en verde. AC-1..AC-4 cubiertos por código + re-aduana live. HEAD `89dd4df3` sobre base `e4820dcc`. `blocking_findings` vacío → `global: APTO`.

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` machine @ `2027-01-02T17:30:00Z` `source: prosthesis_subprocess`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`. Session prompt: APTO. Reconfirmación Argos `sddia-qa verify-process-integrity` → `verify-process-integrity: OK`. **Sin** stdout adicional inventado. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque `prosthesis_subprocess` (`git_manager_invoked: true`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`). El bloque prosthesis **no** materializa `git_evidence_digest`; Argos no lo inventa. Porcelain adicional vía MCP `git_status` (abajo). |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Solo autoría `docs/todos/**`: `pending/` vacío; porcelain sin `docs/todos/**`; 0 hits AUT-386. Cumulo / `Kaizen_Alert_Required` no usados. Forja Core ≠ este check. |

### Criterios de aceptación

| ID | Criterio | Resultado | Evidencia |
|----|----------|-----------|-----------|
| AC-1 | `CODE_KEYS` incluye `friction_id` y prioriza el id estructurado de origen frente a la prosa `blocked` | **APTO** | `execution_telemetry_build.rs` L9–L16: primera clave `"friction_id"`. Live `aut386_structured_friction_id_before_blocked_message_prose` ok: fase `blocked` con `friction_id=apto_coherence_v2_narrative_integrity` → `DocCoherence`; `raw_code` = el id estructurado. |
| AC-2 | `strip_initial_bullet` usa `strip_prefix`; clippy sin `starts_with` + slicing en esa función | **APTO** | `execution_telemetry_contracts.rs` `strip_initial_bullet`: `strip_prefix` sobre `"- "`, `"* "`, `"> "`. Live `aut365_normalize_prose_strips_markdown_and_bullets` ok. |
| AC-3 | Tests `--lib` cubren prioridad de `friction_id`, fallback textual NarrativeIntegrityMismatch y mapper del id v2 | **APTO** | Tres tests `aut386_*` presentes. Live filtro `aut386`: **3 passed / 0 failed**. Incluye `aut386_blocked_message_narrative_integrity_fallback_when_no_friction_id` y `aut386_apto_coherence_v2_narrative_integrity_friction_id_maps_doc_coherence`. Mapper exacto: `apto_coherence_v2_narrative_integrity` y `plan: NarrativeIntegrityMismatch: narrative integrity mismatch: narrative_sha256` → `DocCoherence`. Regresión `--lib` **70/70**. Rollup live 2027-01-02: **0 UNCLASSIFIED**. |
| AC-4 | `0` LOC en `EP/src/`; alcance `sddia-io/` + test aut383; unused aut383 eliminado; P7 + KA-TOR-01 | **APTO** | `gate-evolution --range` paths materiales: `execution_telemetry_build.rs`, `execution_telemetry_contracts.rs`, `aut383_ppr_attestation_order.rs`. Porcelain sin `execute-process/src`. Test aut383 sin binding unused; live **8 passed**. Live `aut354_ac3_p7_line_budget` ok. KA-TOR-01 `stale_count: 0`. Schema telemetry `1.1.0`; `FrictionCodeDto` sin variantes nuevas. |

### Documentación / alineación / higiene

| Check | Veredicto | Nota |
|-------|-----------|------|
| `DOC_SPEC` / `DOC_PLAN` / `DOC_IMPLEMENTATION` / `DOC_EXECUTION` | **APTO** | Presentes bajo `docs/fixes/aut-386`. `execution.md` narra Tekton `verdict: ok` en reentrada. |
| `DOC_ORACLE_RED_FILE` | **N/A** | `oracle-red.log` ausente. Reentrada con HEAD `89dd4df3` ya verde; prohibido inventar rojo. |
| `DOC_ORACLE_GREEN_FILE` | **APTO** | `oracle-green.log` presente; Argos reejecutó oráculos live. |
| `CODE_TOUCHPOINT_PRESENT` | **APTO** | `CODE_KEYS` + mapper + `strip_prefix` + unused aut383 + tests `aut386_*`. |
| `BRANCH_WORKTREE_ALIGN` | **APTO** | `.git/HEAD` → `refs/heads/fix/aut-386` ≡ prompt / docs. `repo-baseline-status`: `branch: fix/aut-386`, `head_full: 89dd4df3b26e66675050b44bdaeeb8dc98befe54`. |
| `ORACLE_CUSTODY_CHAIN` | **APTO** | Verde Tekton (`oracle-green.log`) + re-aduana Argos live. Ola 0 sin log rojo (no bloqueante). |
| `ORACLE_SDDIA_QA_LIB` | **APTO** | Filtros `--lib` citados `ok: true`. |
| `P7_BARRIER` | **APTO** | Ver AC-4. |
| `KA_TOR_01` | **APTO** | Live `verify-compiled-capsules --json`: 43/43, `stale_count: 0`, `missing_count: 0`, `success: true`, perfiles `release`+`debug`. |
| `PERSIST_V2_EPOCH` | **APTO** | Pares `objectives`/`plan`/`execution`/`validacion`; `spec.md` unpaired. |

## git_changes

Fuente R2: bloque `prosthesis_subprocess` (veredicto APTO) **sin** inventar stdout de cápsula ni digest ausente. Porcelain live: MCP `git_status` (git-manager). Superficie de producto: `implementation.md` + `sddia-qa gate-evolution --range` (paths materiales). SHAs: MCP `fs_read` `.git/refs/heads/*` y `repo-baseline-status --json`. `validated_tree_sha` / `diff_digest` **no materializados** (`verify-diff-digest`: `ok: true`, `checked: []`; aún no había `validacion.md` al consultar).

**Porcelain MCP de esta pasada (`git_status`), antes de materializar validacion:**

```
 M docs/fixes/aut-386/oracle-green.log
?? docs/audits/AUT-386.md
?? docs/fixes/aut-386/_agent_handoff.md
?? docs/fixes/aut-386/execution.json
?? docs/fixes/aut-386/execution.md
?? docs/fixes/aut-386/implementation.md
?? docs/fixes/aut-386/objectives.json
?? docs/fixes/aut-386/objectives.md
?? docs/fixes/aut-386/plan.json
?? docs/fixes/aut-386/plan.md
?? docs/fixes/aut-386/spec.md
```

**`repo-baseline-status --json`:** `porcelain_paths` documentales (audit + persist); `head_eq_main_eq_origin: false`; `stash@{0}` presente (no tocado).

**Reflog `fix/aut-386`:** `e4820dcc` (creada desde HEAD) → `89dd4df3` (`fix(sddia-io): priorizar friction_id y clasificar plan NarrativeIntegrityMismatch`).

**Superficie productiva auditada:**

- `SddIA/sddia-io/src/execution_telemetry_build.rs` — `friction_id` primero en `CODE_KEYS`; tests `aut386_*` de builder
- `SddIA/sddia-io/src/execution_telemetry_contracts.rs` — mapper DocCoherence; `strip_prefix`; test mapper `aut386_*`
- `SddIA/engine/execute-process/tests/aut383_ppr_attestation_order.rs` — unused eliminado; 8 tests
- `docs/fixes/aut-386/` — PersistKind::Fix
- `docs/audits/AUT-386.md` — audit LLM de ciclo (no KM)

**KM:** ningún path `docs/todos/**` en porcelain → `RBAC_AUTHORING_KM_POLICY: APTO`.

**P7 / genoma:** `gate-evolution --range` no lista `sddia-core`, `execute-process/src`, schema telemetry, `Cargo.toml` ni genoma `bug-fix.md`.

## branch

| Campo | Valor |
|-------|-------|
| branch_name | `fix/aut-386` |
| Origen | prompt runtime / `objectives.md` / `spec.md` / `.git/HEAD` / `repo-baseline-status` |
| Alineación | inject ≡ ref local ≡ docs |
| `validated_head_sha` | `89dd4df3b26e66675050b44bdaeeb8dc98befe54` |
| `validated_base_sha` | `e4820dccaa77dbeaa81d7a0a04c4a989ee0ea814` (`main` = `origin/main`) |
| `origin/fix/aut-386` | ausente (push = operador) |
| `validated_tree_sha` / `diff_digest` | **no materializados** |

## Hallazgos bloqueantes

Ninguno.

## Hallazgos no bloqueantes

1. `ORACLE_RED_LOG_ABSENT` — `oracle-red.log` no está en el censo; reentrada con tests `aut386_*` ya verdes. No se inventa captura Ola 0.
2. `PLAN_JSON_PHASES_STILL_PENDING` — `plan.json` L0–L5 siguen `pending`; no es AC de producto.
3. `EVOLUTION_MATERIAL_UNREGISTERED_DCC_GATE` — `gate-evolution --range` exit 2 sobre los 3 paths de producto; no es AC de este PBI; aduana DCC/pre-PR.
4. `PBI_LOCAL_FILE_ABSENT_TRACKER_CHANNEL_ONLY` — fichero `AUT-386` ausente; canal `.SddIA/state/tracker-outbound/AUT-386.jsonl` (solo operaciones). Cuerpo SSOT: `objectives.md` + semilla.
5. `ORIGIN_FIX_BRANCH_ABSENT` — rama local no empujada.
6. `WORKTREE_DIRTY_HANDOFF_DURING_VERIFICATION` — porcelain documental de persist/handoff/audit durante la auditoría.
7. `VALIDATED_TREE_SHA_AND_DIFF_DIGEST_NOT_MATERIALIZED` — no inventados; DCC reseala.
8. `HISTORICAL_ROLLUP_FILE_STILL_STORES_UNCLASSIFIED` — `.SddIA/telemetry/rollups/2027-01-02.json` conserva UNCLASSIFIED del Display de plan; la reclasificación live de la misma ventana ya da 0 `UNCLASSIFIED` y 1 `DOC_COHERENCE`. El spec deja el rollup fuera de alcance.
9. `GIT_EVIDENCE_DIGEST_ABSENT_IN_PROSTHESIS_BLOCK` — el bloque prosthesis no incluye `git_evidence_digest`; Argos no lo inventa. Veredicto R2 copiado: APTO.
10. `TEKTON_SESSION_FORMAL_EXECUTE_PROCESS_NO_APTO_SUPERSEDED` — bloque `tekton_session_subprocess` @ `17:29:58Z` tenía `TECH_FORMAL_EXECUTE_PROCESS: NO_APTO`; el bloque de sesión `prosthesis_subprocess` @ `17:30:00Z` es APTO y es el que Argos copia.
11. `OBJECTIVES_STILL_OPEN_PENDING_VALIDACION_CLOSE` — `objectives.*` siguen `open`; el cierre lo aplica la cápsula Validacion, no Argos a mano.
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
  "AC-4": "APTO",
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

**ok** — `APTO`. Evidence Bridge (`prosthesis_subprocess` @ `2027-01-02T17:30:00Z`) R1/R2 y KM R3 en verde. AC-1..AC-4 aptos (código + re-aduana `aut386` 3/3, `sddia-io --lib` 70/70, aut383 8/8, P7 intacta, KA-TOR-01 live, rollup 2027-01-02 con 0 `UNCLASSIFIED`). Sin writes KM ilegítimos.
