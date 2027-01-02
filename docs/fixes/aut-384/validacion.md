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
  DOC_ORACLE_RED_FILE: APTO
  DOC_ORACLE_GREEN_FILE: APTO
  BRANCH_WORKTREE_ALIGN: APTO
  ORACLE_CUSTODY_CHAIN: APTO
  ORACLE_SDDIA_QA_LIB: APTO
  KA_TOR_01: APTO
  P7_BARRIER: APTO
  PERSIST_V2_EPOCH: APTO
git_changes:
- SddIA/sddia-io/src/execution_telemetry_contracts.rs
- docs/fixes/aut-384/
- docs/audits/AUT-384.md
branch: fix/aut-384
branch_name: fix/aut-384
feature_name: aut-384
created: 2027-01-02
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-384
tracker_ref: AUT-384
pbi_ref: AUT-384
agent: argos
pbi_archived: false
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_digest: 22bf816c6fd13d1c531bf151e0470166
git_evidence_source: prosthesis_subprocess
git_manager_invoked: true
oracle_evidence_source: argos_sddia_qa_live_rerun
blocking_findings: []
non_blocking_findings:
- SPEC_D2_APTO_V2_MAPPED_TO_APTO_COHERENCE_OPEN_PHASES
- IMPLEMENTATION_MD_NARRATES_DOC_COHERENCE_FOR_APTO_V2
- EXECUTION_MD_VERDICT_BLOCKED_STALE_VS_LIVE_KA_TOR_01
- PLAN_JSON_PHASES_STILL_PENDING
- EVOLUTION_MATERIAL_UNREGISTERED_DCC_GATE
- PBI_LOCAL_FILE_ABSENT_TRACKER_CHANNEL_AND_REFINE
- ORIGIN_FIX_BRANCH_ABSENT
- WORKTREE_DIRTY_HANDOFF_DURING_VERIFICATION
- VALIDATED_TREE_SHA_AND_DIFF_DIGEST_NOT_MATERIALIZED
- EXECUTION_PHASE_SKIPPED_FORGE_ALREADY_PRESENT
- HISTORICAL_ROLLUP_FILE_STILL_STORES_UNCLASSIFIED
- MCP_MATERIALIZE_READS_JSON_SSOT_NOT_MD_FRONTMATTER
validated_base_sha: 9eb1d701d34136d81cbd8031849ff1967dba61f9
validated_head_sha: f0c419d36b7ded551e80d86a2e1e6c2aefa31c62
execution_id: "095eec21-868f-4aaa-a382-e07e33fb571d"
---
# Validación — AUT-384 (Argos / Verificación)

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **ok** (`APTO`) |
| process / phase | `bug-fix` / Verificación |
| execution_id | `095eec21-868f-4aaa-a382-e07e33fb571d` |
| branch_name | `fix/aut-384` |
| persist_ref | `docs/fixes/aut-384` (PersistKind::Fix) |
| Evidencia runtime (machine) | `_agent_handoff.md` § Runtime evidence (machine) `schema: kalma2-agent-runtime-evidence/v1` @ `2027-01-02T14:52:47Z`; `source: prosthesis_subprocess`; `git_manager_invoked: true`; `formal_execute_process: true`; `TECH_FORMAL_EXECUTE_PROCESS: APTO`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `git_evidence_digest: 22bf816c6fd13d1c531bf151e0470166`; `formal_evidence_detail: verify-process-integrity: OK` |
| Evidencia runtime (session) | prompt: `source: prosthesis_subprocess`; R1/R2 **APTO**; notes `(none)` |
| KM (`docs/todos/**`) | `docs/todos/pending/` vacío; porcelain MCP sin paths `docs/todos/**`; sin fichero AUT-384 bajo `docs/todos/` → **APTO** |
| Oráculos live Argos | `aut384` **5/5**; `sddia-io --lib` **67/67**; `sddia-telemetry-rollup --lib` **91/91**; `verify-contracts-parity` `ok: true` (`checked_schemas: 19`); KA-TOR-01 `binary_count==crate_count==43`, `stale_count: 0`, `missing_count: 0`, `success: true`; P7 `aut354_ac3_p7_line_budget` ok; `verify-process-integrity: OK`; `telemetry-rollup` ventana `2027-01-01` **0 UNCLASSIFIED** |

**Síntesis:** Evidence Bridge R1/R2 (`prosthesis_subprocess` @ `2027-01-02T14:52:47Z`) + KM R3 en verde. AC-1..AC-3 cubiertos por código + re-aduana live. HEAD `f0c419d3` sobre base `9eb1d701`. `blocking_findings` vacío → `global: APTO`.

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` machine @ `2027-01-02T14:52:47Z` `source: prosthesis_subprocess`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`. Session prompt: APTO. Reconfirmación Argos `sddia-qa verify-process-integrity` → `verify-process-integrity: OK`. **Sin** stdout adicional inventado. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque `prosthesis_subprocess` (`git_manager_invoked: true`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `git_evidence_digest: 22bf816c6fd13d1c531bf151e0470166`). Porcelain adicional vía MCP `git_status` (abajo). |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Solo autoría `docs/todos/**`: `pending/` vacío; porcelain sin `docs/todos/**`; 0 hits AUT-384. Cumulo / `Kaizen_Alert_Required` no usados. Forja Core ≠ este check. |

### Criterios de aceptación

| ID | Criterio | Resultado | Evidencia |
|----|----------|-----------|-----------|
| AC-1 | `map_friction_code` clasifica los seis literales SSOT/rollup sin `UNCLASSIFIED`, reutilizando variantes existentes | **APTO** | Ramas exactas en `execution_telemetry_contracts.rs`: `Plan v2 con fases abiertas` y `APTO v2 con criterios o checks abiertos` → `AptoCoherenceOpenPhases`; tres Display de integridad + `global no apto se exige apto` / `global no apto; se exige apto` → `DocCoherence`. Live `aut384_six_persistence_v2_literals_are_classified` ok; `aut384_seal_ssot_semicolon_form_maps_doc_coherence` ok. `sddia-qa telemetry-rollup --since 2027-01-01T00:00:00Z --until 2027-01-01T23:59:59Z --json` → **0 UNCLASSIFIED** (`APTO_COHERENCE_OPEN_PHASES` freq 6, `DOC_COHERENCE` freq 4). |
| AC-2 | Tests unitarios `--lib` en `sddia-io` cubren los seis literales y affixes rechazados | **APTO** | Cinco tests `aut384_*` presentes. Live filtro `aut384`: **5 passed / 0 failed**. Incluye padding (`aut384_trimmed_padding_still_classifies`) y rechazo de prefijo/sufijo (`aut384_exact_literals_reject_affixes`). Regresión `--lib` **67/67**. |
| AC-3 | `SCHEMA_VERSION` 1.1.0 y DTOs sin cambios (retrocompat ABI) | **APTO** | `ProcessExecutionTelemetryDto::SCHEMA_VERSION == "1.1.0"`; schema `x-sddia.version: "1.1.0"`; enum `FrictionCodeDto` sin variantes nuevas. Live `aut384_schema_version_and_dto_abi_unchanged` ok; `schema_version_is_v110` ok; `verify-contracts-parity --json` → `ok: true`, `checked_schemas: 19`, `errors: []`. |

### Documentación / alineación / higiene

| Check | Veredicto | Nota |
|-------|-----------|------|
| `DOC_SPEC` / `DOC_PLAN` / `DOC_IMPLEMENTATION` / `DOC_EXECUTION` | **APTO** | Presentes bajo `docs/fixes/aut-384`. `execution.md` narra Tekton `blocked` por KA-TOR-01 de aquella sesión; la re-aduana Argos live cierra cápsulas (ver hallazgo no bloqueante). |
| `DOC_ORACLE_RED_FILE` / `DOC_ORACLE_GREEN_FILE` | **APTO** | `oracle-red.log` (3 failed pre-L1) y `oracle-green.log` presentes; Argos reejecutó oráculos live. |
| `CODE_TOUCHPOINT_PRESENT` | **APTO** | Único path material de producto: `SddIA/sddia-io/src/execution_telemetry_contracts.rs` (`gate-evolution --range`). |
| `BRANCH_WORKTREE_ALIGN` | **APTO** | `.git/HEAD` → `refs/heads/fix/aut-384` ≡ prompt / docs. `repo-baseline-status`: `branch: fix/aut-384`, `head_full: f0c419d36b7ded551e80d86a2e1e6c2aefa31c62`. |
| `ORACLE_CUSTODY_CHAIN` | **APTO** | Rojo Ola 0 + verde Tekton + re-aduana Argos live. |
| `ORACLE_SDDIA_QA_LIB` | **APTO** | Filtros `--lib` citados `ok: true`. |
| `P7_BARRIER` | **APTO** | Live `aut354_ac3_p7_line_budget` ok. `gate-evolution --range` paths materiales: solo `execution_telemetry_contracts.rs`. 0 `sddia-core/`; 0 `execute-process/Cargo.toml`. |
| `KA_TOR_01` | **APTO** | Live `verify-compiled-capsules --json`: 43/43, `stale_count: 0`, `missing_count: 0`, `success: true`, perfiles `release`+`debug`. |
| `PERSIST_V2_EPOCH` | **APTO** | Pares `objectives`/`plan`/`execution`/`validacion`; `spec.md` unpaired. |

## git_changes

Fuente R2: bloque `prosthesis_subprocess` (veredicto APTO; digest `22bf816c6fd13d1c531bf151e0470166`) **sin** inventar stdout de cápsula. Porcelain live: MCP `git_status` (git-manager). Superficie de producto: `implementation.md` + `sddia-qa gate-evolution --range` (paths materiales). SHAs: MCP `fs_read` `.git/refs/heads/*` y `repo-baseline-status --json`. `validated_tree_sha` / `diff_digest` **no materializados** (`verify-diff-digest`: `ok: true`, `checked: []`; aún no había `validacion.md` al consultar).

**Porcelain MCP de esta pasada (`git_status`), antes de materializar validacion:**

```
 M docs/fixes/aut-384/_agent_handoff.md
```

**`repo-baseline-status --json`:** `porcelain_paths`: `_agent_handoff.md`; `head_eq_main_eq_origin: false`; `stash@{0}` presente (no tocado).

**Reflog `fix/aut-384`:** `9eb1d701` (creada desde HEAD) → `f0c419d3` (`fix(AUT-384): clasificar literales de fricción Persistencia v2 en telemetry.`).

**Superficie productiva auditada:**

- `SddIA/sddia-io/src/execution_telemetry_contracts.rs` — ramas exactas Persistencia v2 + tests `aut384_*`
- `docs/fixes/aut-384/` — PersistKind::Fix
- `docs/audits/AUT-384.md` — audit LLM de ciclo (no KM)

**KM:** ningún path `docs/todos/**` en porcelain → `RBAC_AUTHORING_KM_POLICY: APTO`.

**P7 / genoma:** `gate-evolution --range` no lista `sddia-core`, schema telemetry, `Cargo.toml` ni genoma `bug-fix.md`.

## branch

| Campo | Valor |
|-------|-------|
| branch_name | `fix/aut-384` |
| Origen | prompt runtime / `objectives.md` / `spec.md` / `.git/HEAD` / `repo-baseline-status` |
| Alineación | inject ≡ ref local ≡ docs |
| `validated_head_sha` | `f0c419d36b7ded551e80d86a2e1e6c2aefa31c62` |
| `validated_base_sha` | `9eb1d701d34136d81cbd8031849ff1967dba61f9` (`main` = `origin/main`) |
| `origin/fix/aut-384` | ausente (push = operador) |
| `validated_tree_sha` / `diff_digest` | **no materializados** |

## Hallazgos bloqueantes

Ninguno.

## Hallazgos no bloqueantes

1. `SPEC_D2_APTO_V2_MAPPED_TO_APTO_COHERENCE_OPEN_PHASES` — spec D2 asignaba `APTO v2 con criterios o checks abiertos` a `DocCoherence`; el mapper vivo y el test `aut384_six_*` usan `AptoCoherenceOpenPhases`. El PBI admite ambas variantes existentes; AC-1 exige ausencia de `UNCLASSIFIED`, no la cubeta D2. Rollup live: ese raw entra en `APTO_COHERENCE_OPEN_PHASES`.
2. `IMPLEMENTATION_MD_NARRATES_DOC_COHERENCE_FOR_APTO_V2` — `implementation.md` narra `DocCoherence` para ese literal; el código auditado usa `AptoCoherenceOpenPhases`.
3. `EXECUTION_MD_VERDICT_BLOCKED_STALE_VS_LIVE_KA_TOR_01` — Tekton cerró `blocked` por `stale_count: 40`; live Argos `verify-compiled-capsules` → `stale_count: 0`, `success: true`.
4. `PLAN_JSON_PHASES_STILL_PENDING` — `plan.json` L0–L3 siguen `pending`; no es AC de producto.
5. `EVOLUTION_MATERIAL_UNREGISTERED_DCC_GATE` — `gate-evolution --range` exit 2 sobre `execution_telemetry_contracts.rs`; no es AC de este PBI; aduana DCC/pre-PR.
6. `PBI_LOCAL_FILE_ABSENT_TRACKER_CHANNEL_AND_REFINE` — fichero `AUT-384` ausente; cuerpo en refine `item.refined.md`; canal `.SddIA/state/tracker-outbound/AUT-384.jsonl` (solo operaciones).
7. `ORIGIN_FIX_BRANCH_ABSENT` — rama local no empujada.
8. `WORKTREE_DIRTY_HANDOFF_DURING_VERIFICATION` — porcelain documental de handoff durante la auditoría.
9. `VALIDATED_TREE_SHA_AND_DIFF_DIGEST_NOT_MATERIALIZED` — no inventados; DCC reseala.
10. `EXECUTION_PHASE_SKIPPED_FORGE_ALREADY_PRESENT` — `phase_reports.json` marca Ejecución `skipped` / `forge_already_present` en resume; Argos auditó el producto ya materializado y commit `f0c419d3`.
11. `HISTORICAL_ROLLUP_FILE_STILL_STORES_UNCLASSIFIED` — `.SddIA/telemetry/rollups/2027-01-01.json` conserva las cubetas persistidas; la reclasificación live de la misma ventana ya da 0 `UNCLASSIFIED`. El PBI deja el rollup fuera de alcance.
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

**ok** — `APTO`. Evidence Bridge (`prosthesis_subprocess` @ `2027-01-02T14:52:47Z`) R1/R2 y KM R3 en verde. AC-1..AC-3 aptos (código + re-aduana `aut384` 5/5, `sddia-io --lib` 67/67, ABI 1.1.0, P7 intacta, KA-TOR-01 live, rollup 2027-01-01 con 0 `UNCLASSIFIED`). Sin writes KM ilegítimos.
