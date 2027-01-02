---
global: NO_APTO
verdict: fail
checks:
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC-1: APTO
  AC-2: APTO
  AC-3: APTO
  DOC_OBJECTIVES: APTO
  DOC_CLARIFY: APTO
  DOC_SPEC: APTO
  DOC_PLAN: APTO
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: NO_APTO
  DOC_ORACLE_RED_FILE: APTO
  DOC_ORACLE_GREEN_FILE: APTO
  KA_TOR_01: APTO
  P7_BARRIER: APTO
  PERSIST_V2_EPOCH: APTO
  BRANCH_WORKTREE_ALIGN: APTO
git_changes:
- SddIA/Cargo.lock
- SddIA/tools/sddia-qa/Cargo.toml
- SddIA/tools/sddia-qa/src/capabilities_manifest.rs
- SddIA/tools/sddia-qa/src/lib.rs
- SddIA/tools/sddia-qa/src/llm_runtime_status.rs
- SddIA/tools/sddia-qa/src/main.rs
- docs/audits/AUT-380.md
- docs/features/sddia-qa-llm-runtime-status/
branch: feat/sddia-qa-llm-runtime-status
branch_name: feat/sddia-qa-llm-runtime-status
feature_name: sddia-qa-llm-runtime-status
created: 2027-01-02
updated: 2027-01-02
process: feature
phase: Verificación
persist_ref: docs/features/sddia-qa-llm-runtime-status
tracker_ref: AUT-380
pbi_ref: AUT-380
execution_id: c1f86c42-7bec-40fa-b0d1-190e4a593a55
agent: argos
norm_ref: features-documentation-pattern
pbi_archived: false
evidence_source: native_state
formal_evidence_detail: 'verify-process-integrity: OK'
git_manager_invoked: true
blocking_findings:
- EXECUTION_MD_FORBIDDEN_LITERALS
- EXECUTION_ORACLES_DECLARED_NOT_RUN
- EXECUTION_JSON_CONTRADICTS_NARRATIVE
non_blocking_findings:
- DESIGN_PHASE_SKIPPED_SPEC_PLAN_AUTHORED_BY_TEKTON
- IMPLEMENTATION_READS_LLM_RUNTIME_LOCAL_WITHOUT_SANITIZED_CONFIG_MODULE
- F5_SCHEMA_ID_REGISTERED_WITHOUT_JSONSCHEMA_FILE
- AC1_INVOCATION_WITHOUT_SDDIA_ALLOW_STALE_RUNTIME_ENV
- TIMING_CARGO_GRANULARITY_0_00S
- EVOL_MATERIAL_UNREGISTERED_PENDING_DCC
- GATE_EVOLUTION_STALE_BASE_ORIGIN_MAIN
- WORKTREE_DIRTY_HANDOFF_AUDIT_EXECUTION_IMPLEMENTATION
- OBJECTIVES_JSON_CRITERIA_STILL_OPEN
- IMPLEMENTATION_FRONTMATTER_ITEMS_ABSENT
- EXECUTION_JSON_PHASES_CLOSED_NOT_PLAN_IDS
- ORACLE_RED_RETROSPECTIVE_NOT_LIVE_CAPTURE
- ORACLE_GREEN_HEAD_01F29EE9_SUPERSEDED_BY_4A533F8B
- NATIVE_STATE_BLOCK_LACKS_GIT_EVIDENCE_DIGEST
- VALIDATED_TREE_SHA_AND_DIFF_DIGEST_NOT_MATERIALIZED
- TEKTON_MACHINE_BLOCK_TECH_FORMAL_SUPERSEDED_BY_NATIVE_STATE
- EXECUTION_JSON_PRODUCER_MCP_FS_WRITE
validated_base_sha: 7d73e9ab3c07cd1b08a94d696ed755195be9c081
validated_head_sha: 4a533f8bc4f80e172bb048e24d8d3227aa267b61
---

# Validación Argos — AUT-380 (`feat/sddia-qa-llm-runtime-status`)

## Dictamen

**`global: NO_APTO` / `verdict: fail`** — Auditoría independiente de fase **Verificación** (`process: feature`, `execution_id: c1f86c42-7bec-40fa-b0d1-190e4a593a55`, `persist_ref: docs/features/sddia-qa-llm-runtime-status`, PersistKind::Feature).

La primitiva `sddia-qa llm-runtime-status --json` está cableada y los oráculos mecánicos de AC-1..AC-3 re-ejecutados en esta sesión salen verdes. Evidence Bridge R1/R2 (`native_state` @ `2027-01-02T12:50:10Z`) y KM R3 en verde. El expediente documental ya contiene `spec.md`, `plan.md`/`plan.json` y `oracle-red.log`. El cierre no procede: `execution.md` dispara literales prohibidos del proceso `feature` (`Shell Rejected`, `NO EJECUTADO`) y declara P7 y KA-TOR-01 no ejecutados, mientras `execution.json` marca esas mismas filas `applied`. `apto_coherence` / `validate_doc_closure_coherence` invalidarían `global: APTO`. `blocking_findings` no vacío → **NO_APTO**.

## 1. Aduana Argos — Evidence Bridge + KM (R1/R2/R3)

| Check | Resultado | Evidencia |
|-------|-----------|-----------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | Copia del bloque `Runtime evidence (machine)` vigente (`schema: kalma2-agent-runtime-evidence/v1`, `source: native_state`, `materialized_at: 2027-01-02T12:50:10Z`, `formal_execute_process: true`, `TECH_FORMAL_EXECUTE_PROCESS: APTO`, `formal_evidence_detail: "verify-process-integrity: OK"`, `notes: handoff-git-apto; handoff-formal-scan; idempotent-hit`). Session prompt: APTO. Corroborado en vivo: `SddIA/target/release/sddia-qa verify-process-integrity` → `verify-process-integrity: OK`. El bloque Tekton previo (`TECH_FORMAL: NO_APTO` @ `12:50:07Z`) queda supersedido. Sin stdout inventado. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Copia del mismo bloque (`git_manager_invoked: true`, `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`). Corroborado vía MCP `git_status` y `sddia-qa repo-baseline-status --json` (`branch: feat/sddia-qa-llm-runtime-status`, `head_full: 4a533f8bc4f80e172bb048e24d8d3227aa267b61`, `porcelain_count: 5`). `.git/HEAD` → `refs/heads/feat/sddia-qa-llm-runtime-status`. `verify-diff-digest --json --head 4a533f8b… --target-branch main` → `ok: true`, `merge_base: 7d73e9ab3c07cd1b08a94d696ed755195be9c081`. Digest de cápsula no materializado en el bloque native_state; no se inventa. Cápsula `git-manager` no invocada como tool de esta sesión Argos. |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Auditoría solo de autoría bajo `docs/todos/**`. Porcelain MCP sin rutas `docs/todos/`. `docs/todos/pending/` vacío. Sin semillas AUT-380. Argos no escribió TODOs. Cúmulo / `Kaizen_Alert_Required` = vía legítima (no usada). Forja Core ≠ este check. Provider Linear: sin fichero nuevo en pending/done. |

## 2. Matriz de criterios de aceptación (AC-1..AC-3)

Contexto unificado: `objectives.md` + `spec.md` (proceso `feature` §7). PBI canónico: `.SddIA/workspaces/refine-item/f4edfda0-e909-443f-96fd-c8e47dfe0430/item.refined.md`.

| AC | Estado | Evidencia auditada |
|----|--------|--------------------|
| **AC-1** | **APTO** | Live `SddIA/target/release/sddia-qa llm-runtime-status --json` → `success: true`, JSON parseable, `output_schema.$id: sddia.qa.llm-runtime-status.output/1.0.0`. Sin `--json` → stderr `llm-runtime-status requiere --json`, exit 1. `verify-contracts-parity --json`: `ok: true`, `checked_schemas: 19`. `verify-capability-contracts --json`: `ok: true`, `checked_contracts: 21`. Test `aut380_manifest_slug_registered` ok. Live `capabilities-manifest --json` contiene el slug. El schema F5 vive como id en el manifiesto; no hay fichero `.schema.json` materializado. |
| **AC-2** | **APTO** | Live: `runtime_schema_version: 1.0.0` (local vigente sin `schema_version`), proyecciones `feature` con `matched_level: v1_active_provider`, `effort: null`; `wave-zero-probe` y `system-deep-audit` en slot `reasoning`; proveedores `cursor`/`antigravity`/`local-llm`/`test` con disponibilidad pasiva; `config_rel: .SddIA/llm-runtime.local.json`. Live `sanitized-config --json`: mismo perfil `llm_runtime_local`, secretos write_only solo `configured`/`source`. Tests `aut380_v1_matrix_without_schema_version`, `aut380_v2_multi_provider_matrix`, `aut380_da2_rejects_absolute_paths_in_config`, `aut380_output_has_no_secret_values` ok. Live stdout sin secretos ni rutas absolutas de host. |
| **AC-3** | **APTO** | Live `run-cargo-test --json -- -p sddia-qa --lib aut380_`: **5 passed; 0 failed; finished in 0.00s**. Suite `--lib` completa: **192 passed; 0 failed; finished in 0.44s**. Live `aut354_ac3_p7_line_budget`: **1 passed**. `gate-evolution --range 7d73e9ab..4a533f8b` no lista `SddIA/sddia-core/` ni `SddIA/sddia-io/` ni `execute-process/src`. `verify-compiled-capsules --json`: `success: true`, `binary_count: 43`, `crate_count: 43`, `stale_count: 0`, `missing_count: 0`. |

## 3. Re-verificación independiente (Argos vía MCP `run_check`)

- `SddIA/target/release/sddia-qa verify-process-integrity` → `verify-process-integrity: OK`.
- `llm-runtime-status --json` → exit 0, `success: true`.
- `llm-runtime-status` (sin `--json`) → exit 1.
- `verify-contracts-parity --json` → `ok: true`, `checked_schemas: 19`, `errors: []`.
- `verify-capability-contracts --json` → `ok: true`, `checked_contracts: 21`.
- `capabilities-manifest --json` → slug `llm-runtime-status` presente.
- `verify-compiled-capsules --json` → 43/43, `stale_count: 0`, `missing_count: 0`.
- `verify-tools-index --json` → `success: true`, `findings_count: 0`.
- `repo-baseline-status --json` → rama feature, `head_short: 4a533f8b`, porcelain documental.
- `verify-diff-digest --json --head 4a533f8bc4f80e172bb048e24d8d3227aa267b61 --target-branch main` → `ok: true`, `merge_base: 7d73e9ab3c07cd1b08a94d696ed755195be9c081`.
- `run-cargo-test --json -- -p sddia-qa --lib aut380_` → **5 passed**.
- `run-cargo-test --json -- -p sddia-qa --lib` → **192 passed**.
- `run-cargo-test --json -- -p execute-process --lib aut354_ac3_p7_line_budget` → **1 passed**.
- `sanitized-config --json` → perfil local v1, 0 valores write_only.
- `gate-evolution --json --range 7d73e9ab…4a533f8b` → exit 2, `EVOL_MATERIAL_UNREGISTERED` en 6 paths productivos de `sddia-qa`; sello evolution corresponde a DCC.

## 4. Auditoría documental

Presentes: `objectives.md`/`objectives.json`, `clarify.md`, `spec.md`, `plan.md`/`plan.json` (T0–T4 `done`), `implementation.md`, `execution.md`/`execution.json`, `oracle-red.log`, `oracle-green.log`. Pares v2: objectives, plan, execution, validacion.

`spec.md` declara oráculos mecánicos por AC. `oracle-red.log` es snapshot retrospectivo `7d73e9ab` (módulo y slug ausentes). `oracle-green.log` cita HEAD `01f29ee9`; Argos re-aduanó sobre `4a533f8b`.

**Bloqueante:** `execution.md` contiene literales prohibidos por el proceso `feature` (cierre documental / `validate_doc_closure_coherence`): `Shell Rejected` (fila `run_check` `sddia-qa` PATH) y `NO EJECUTADO` (P7 diff `execute-process/src` vs baseline; KA-TOR-01 / seal F5). El frontmatter declara `verdict: ok` pese a oráculos no corridos. `execution.json` marca esas filas `applied` y `phases_closed` con ids de tabla de oráculos, no T0–T4. Argos re-ejecutó P7 y KA-TOR-01 en esta sesión (verdes), pero no reescribe `execution.md` (jurisdicción Tekton) ni degrada el hallazgo a no bloqueante (`KZ-PRM-06`).

`implementation.md` existe y describe la superficie; frontmatter sin `items` (no bloqueante, mismo patrón que pases previos). `pbi_archived: false` — provider linear; cierre Linear fuera de esta fase. `verify-tracker-done-pre-push` → ciclo abierto (`state=In Validation`).

## 5. Hallazgos bloqueantes

1. `EXECUTION_MD_FORBIDDEN_LITERALS` — `execution.md` contiene `Shell Rejected` y `NO EJECUTADO`.
2. `EXECUTION_ORACLES_DECLARED_NOT_RUN` — P7 y KA-TOR-01 declarados no ejecutados en la narrativa de Ejecución.
3. `EXECUTION_JSON_CONTRADICTS_NARRATIVE` — `execution.json` marca esas filas `applied` mientras el `.md` las declara no ejecutadas.

## 6. Hallazgos no bloqueantes

1. `DESIGN_PHASE_SKIPPED_SPEC_PLAN_AUTHORED_BY_TEKTON` — `phase_reports.json`: `design` `skipped` (`forge_already_present`); spec/plan firmados `agent: tekton` en saneamiento documental.
2. `IMPLEMENTATION_READS_LLM_RUNTIME_LOCAL_WITHOUT_SANITIZED_CONFIG_MODULE` — `llm_runtime_status.rs` lee el mismo perfil local que `sanitized_config` expone como `llm_runtime_local`, sin importar ese módulo. AC-2 observable sí se cumple.
3. `F5_SCHEMA_ID_REGISTERED_WITHOUT_JSONSCHEMA_FILE` — contrato registrado por id.
4. `AC1_INVOCATION_WITHOUT_SDDIA_ALLOW_STALE_RUNTIME_ENV` — `run_check` no inyecta env; KA-TOR-01 reporta `stale_count: 0`.
5. `TIMING_CARGO_GRANULARITY_0_00S` — cargo informa `0.00s` para 5 tests.
6. `EVOL_MATERIAL_UNREGISTERED_PENDING_DCC` — 6 paths productivos sin correlato evolution.
7. `GATE_EVOLUTION_STALE_BASE_ORIGIN_MAIN` — gate en modo degradado stale.
8. `WORKTREE_DIRTY_HANDOFF_AUDIT_EXECUTION_IMPLEMENTATION` — porcelain documental esperado.
9. `OBJECTIVES_JSON_CRITERIA_STILL_OPEN` — AC-1..AC-3 siguen `open`; el cierre de criteria corresponde a PPR/DCC.
10. `IMPLEMENTATION_FRONTMATTER_ITEMS_ABSENT` / `EXECUTION_JSON_PHASES_CLOSED_NOT_PLAN_IDS` / `EXECUTION_JSON_PRODUCER_MCP_FS_WRITE`.
11. `ORACLE_RED_RETROSPECTIVE_NOT_LIVE_CAPTURE` / `ORACLE_GREEN_HEAD_01F29EE9_SUPERSEDED_BY_4A533F8B`.
12. `NATIVE_STATE_BLOCK_LACKS_GIT_EVIDENCE_DIGEST` / `VALIDATED_TREE_SHA_AND_DIFF_DIGEST_NOT_MATERIALIZED` — no inventados.
13. `TEKTON_MACHINE_BLOCK_TECH_FORMAL_SUPERSEDED_BY_NATIVE_STATE`.

## 7. git_changes / branch

`git_changes` por inventario: `gate-evolution --range` (touchpoints productivos) + porcelain MCP + `docs/audits/AUT-380.md` + directorio persist. No es stdout de cápsula git-manager de esta sesión Argos (la cápsula no se invocó como tool).

| Campo | Valor |
|-------|-------|
| `branch` | `feat/sddia-qa-llm-runtime-status` |
| `validated_base_sha` | `7d73e9ab3c07cd1b08a94d696ed755195be9c081` |
| `validated_head_sha` | `4a533f8bc4f80e172bb048e24d8d3227aa267b61` |
| `validated_tree_sha` / `diff_digest` | no materializados |

## 8. Blueprint de corrección

Reentrada del proceso `feature` (Argos no reescribe artefactos de Tekton):

1. `agent:tekton` — reescribir `execution.md`/`execution.json` sin literales prohibidos; registrar P7 y KA-TOR-01 como ejecutados o con evidencia de re-aduana; alinear `phases_closed` a T0–T4; baseline hermético si aplica.
2. `agent:argos` — re-verificar con `execution.md` coherente; no elevar `global: APTO` mientras persistan literales prohibidos o contradicción md/json.

Delegaciones: `agent:tekton`, `agent:argos`. Cápsulas de re-aduana: `SddIA/target/release/sddia-qa` (`llm-runtime-status`, `run-cargo-test`, `verify-compiled-capsules`, `verify-process-integrity`).

## 9. Veredicto Argos

**fail** — `NO_APTO`. Evidence Bridge R1/R2 y KM R3 en verde. AC-1..AC-3 aptos por re-aduana live. Expediente de Ejecución incoherente: literales prohibidos y oráculos declarados no corridos. Sin writes KM ilegítimos.
