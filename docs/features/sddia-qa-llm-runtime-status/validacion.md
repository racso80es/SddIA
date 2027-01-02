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
  DOC_SPEC: NO_APTO
  DOC_PLAN: NO_APTO
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  DOC_ORACLE_RED_FILE: NO_APTO
  DOC_ORACLE_GREEN_FILE: APTO
  KA_TOR_01: APTO
  P7_BARRIER: APTO
  PERSIST_V2_EPOCH: NO_APTO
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
evidence_source: prosthesis_subprocess
formal_evidence_detail: 'verify-process-integrity: OK'
git_manager_invoked: true
git_evidence_digest: cc1c08d86107ee0c26fb7bf7540d8199
blocking_findings:
- DOC_SPEC_MISSING
- DOC_PLAN_MISSING
- DOC_ORACLE_RED_MISSING
- PERSIST_V2_PLAN_PAIR_MISSING
- ARGOS_CANNOT_CONSUME_SPEC
non_blocking_findings:
- DESIGN_AND_EXECUTION_SKIPPED_FORGE_ALREADY_PRESENT
- IMPLEMENTATION_READS_LLM_RUNTIME_LOCAL_WITHOUT_SANITIZED_CONFIG_MODULE
- F5_SCHEMA_ID_REGISTERED_WITHOUT_JSONSCHEMA_FILE
- AC1_INVOCATION_WITHOUT_SDDIA_ALLOW_STALE_RUNTIME_ENV
- TIMING_CARGO_GRANULARITY_0_01S
- EVOL_MATERIAL_UNREGISTERED_PENDING_DCC
- GATE_EVOLUTION_STALE_BASE_ORIGIN_MAIN
- WORKTREE_DIRTY_HANDOFF_AUDIT_AND_OBJECTIVES_DURING_VERIFICATION
- OBJECTIVES_JSON_CRITERIA_STILL_OPEN
- IMPLEMENTATION_FRONTMATTER_ITEMS_ABSENT
- EXECUTION_FRONTMATTER_ITEMS_APPLIED_ABSENT
- EXECUTION_JSON_PHASES_CLOSED_EMPTY
- ORACLE_GREEN_HEAD_01F29EE9_SUPERSEDED_BY_B58558FD
- VALIDATED_TREE_SHA_AND_DIFF_DIGEST_NOT_MATERIALIZED
validated_base_sha: 7d73e9ab3c07cd1b08a94d696ed755195be9c081
validated_head_sha: b58558fdb7c854cd5b02d77e1f35b0672cce6f84
---

# Validación Argos — AUT-380 (`feat/sddia-qa-llm-runtime-status`)

## Dictamen

**`global: NO_APTO` / `verdict: fail`** — Auditoría independiente de fase **Verificación** (`process: feature`, `execution_id: c1f86c42-7bec-40fa-b0d1-190e4a593a55`, `persist_ref: docs/features/sddia-qa-llm-runtime-status`, PersistKind::Feature).

La primitiva `sddia-qa llm-runtime-status --json` está cableada y los oráculos mecánicos de AC-1..AC-3 re-ejecutados en esta sesión salen verdes. Evidence Bridge R1/R2 (`prosthesis_subprocess` @ `2027-01-02T12:39:19Z`) y KM R3 en verde. El expediente documental **no** cierra la cascada `features-documentation-pattern`: faltan `spec.md`, `plan.md`/`plan.json` y `oracle-red.log`. El proceso `feature` exige que Argos derive criterios del contexto unificado `objectives.md` + `spec.md`. Sin spec no hay oráculo primero (`KZ-PRM-01`) ni blueprint Dedalo. `blocking_findings` no vacío → **NO_APTO**.

## 1. Aduana Argos — Evidence Bridge + KM (R1/R2/R3)

| Check | Resultado | Evidencia |
|-------|-----------|-----------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | Copia del bloque `Runtime evidence (machine)` (`schema: kalma2-agent-runtime-evidence/v1`, `source: prosthesis_subprocess`, `formal_execute_process: true`, `TECH_FORMAL_EXECUTE_PROCESS: APTO`, `formal_evidence_detail: "verify-process-integrity: OK"`). Session prompt: APTO. Corroborado en vivo: `SddIA/target/release/sddia-qa verify-process-integrity` → `verify-process-integrity: OK`. Sin stdout inventado. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Copia del mismo bloque (`git_manager_invoked: true`, `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`, `git_evidence_digest: cc1c08d86107ee0c26fb7bf7540d8199`). Corroborado vía MCP `git_status` y `sddia-qa repo-baseline-status --json` (`branch: feat/sddia-qa-llm-runtime-status`, `head_full: b58558fdb7c854cd5b02d77e1f35b0672cce6f84`, `porcelain_count: 6`). Cápsula `git-manager` no invocada como tool de esta sesión Argos. |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Auditoría solo de autoría bajo `docs/todos/**`. Porcelain MCP sin rutas `docs/todos/`. `docs/todos/pending/` vacío. Sin semillas AUT-380. Argos no escribió TODOs. Cúmulo / `Kaizen_Alert_Required` = vía legítima (no usada). Forja Core ≠ este check. Provider Linear: sin fichero nuevo en pending/done. |

## 2. Matriz de criterios de aceptación (AC-1..AC-3)

| AC | Estado | Evidencia auditada |
|----|--------|--------------------|
| **AC-1** | **APTO** | Live `SddIA/target/release/sddia-qa llm-runtime-status --json` → `success: true`, JSON parseable, `output_schema.$id: sddia.qa.llm-runtime-status.output/1.0.0`. Sin `--json` → stderr `llm-runtime-status requiere --json`, exit 1. Live `capabilities-manifest --json`: slug `llm-runtime-status`, `io_contracts: [sddia.qa.llm-runtime-status.output/1.0.0]`, flag `--json`. `verify-contracts-parity --json`: `ok: true`, `checked_schemas: 19`. `verify-capability-contracts --json`: `ok: true`, `checked_contracts: 21`. Test `aut380_manifest_slug_registered` ok. El schema F5 vive como id en el manifiesto (mismo patrón que otros subcomandos QA); no hay fichero `.schema.json` materializado. |
| **AC-2** | **APTO** | Live: `runtime_schema_version: 1.0.0` (local vigente sin `schema_version`), proyecciones `feature` con `matched_level: v1_active_provider`, `effort: null`; `wave-zero-probe` y `system-deep-audit` en slot `reasoning`; proveedores `cursor`/`antigravity`/`local-llm`/`test` con disponibilidad pasiva; `config_rel: .SddIA/llm-runtime.local.json`. Live `sanitized-config --json`: mismo perfil `llm_runtime_local`, secretos write_only solo `configured`/`source`. Tests `aut380_v1_matrix_without_schema_version`, `aut380_v2_multi_provider_matrix`, `aut380_da2_rejects_absolute_paths_in_config`, `aut380_output_has_no_secret_values` ok. Live stdout sin secretos ni rutas absolutas de host. |
| **AC-3** | **APTO** | Live `run-cargo-test --json -- -p sddia-qa --lib aut380_`: **5 passed; 0 failed; finished in 0.01s**. Suite `--lib` completa: **192 passed; 0 failed; finished in 0.43s**. Live `aut354_ac3_p7_line_budget`: **1 passed**. `gate-evolution --range 7d73e9ab..b58558fd` no lista `SddIA/sddia-core/` ni `SddIA/sddia-io/`. `verify-compiled-capsules --json`: `success: true`, `binary_count: 43`, `crate_count: 43`, `stale_count: 0`, `missing_count: 0`. |

## 3. Re-verificación independiente (Argos vía MCP `run_check`)

- `SddIA/target/release/sddia-qa verify-process-integrity` → `verify-process-integrity: OK`.
- `llm-runtime-status --json` → exit 0, `success: true`.
- `llm-runtime-status` (sin `--json`) → exit 1.
- `verify-contracts-parity --json` → `ok: true`, `checked_schemas: 19`, `errors: []`.
- `verify-capability-contracts --json` → `ok: true`, `checked_contracts: 21`.
- `capabilities-manifest --json` → slug y contrato F5 registrados.
- `verify-compiled-capsules --json` → 43/43, `stale_count: 0`, `missing_count: 0`.
- `verify-tools-index --json` → `success: true`, `findings_count: 0`.
- `repo-baseline-status --json` → rama feature, `head_short: b58558fd`, porcelain documental + objectives.
- `verify-diff-digest --json --head b58558fd… --target-branch main` → `ok: true`, `merge_base: 7d73e9ab3c07cd1b08a94d696ed755195be9c081`.
- `run-cargo-test --json -- -p sddia-qa --lib aut380_` → **5 passed**.
- `run-cargo-test --json -- -p sddia-qa --lib` → **192 passed**.
- `run-cargo-test --json -- -p execute-process --lib aut354_ac3_p7_line_budget` → **1 passed**.
- `sanitized-config --json` → perfil local v1, 0 valores write_only.
- `gate-evolution --json --range 7d73e9ab…b58558fd` → exit 2, `EVOL_MATERIAL_UNREGISTERED` en 6 paths productivos; sello evolution corresponde a DCC.

## 4. Auditoría documental

Presentes: `objectives.md`/`objectives.json`, `clarify.md`, `implementation.md`, `execution.md`/`execution.json`, `oracle-green.log`.

Ausentes (bloqueantes):

- `spec.md` — fase Diseño de Blueprint. `phase_reports.json`: `design` `skipped` (`forge_already_present`). Proceso `feature` §7: Argos consume `objectives.md` y `spec.md`.
- `plan.md` / `plan.json` — blueprint y par v2 `plan`. `apto_coherence` exige fases de `plan.md` con evidencia de cierre.
- `oracle-red.log` — `KZ-PRM-01` oráculo primero; AUT-378 y `configuracion-saneada` sí lo materializan.

`execution.md` no dispara literales prohibidos (`PARCIAL` / `NO EJECUTADO` / `Shell Rejected` / oráculos pendientes), pero `execution.json` tiene `phases_closed: []` y `items_applied: []`. PBI canónico: `.SddIA/workspaces/refine-item/f4edfda0-e909-443f-96fd-c8e47dfe0430/item.refined.md`. Canal `docs/audits/AUT-380.md` es auditoría de interacciones. `pbi_archived: false` — provider linear; cierre Linear fuera de esta fase.

Época persist: `objectives` y `execution` ya son pares v2; falta el par `plan`. Eso impide declarar `PERSIST_V2_EPOCH` APTO.

## 5. Hallazgos bloqueantes

1. `DOC_SPEC_MISSING` — no existe `docs/features/sddia-qa-llm-runtime-status/spec.md`.
2. `DOC_PLAN_MISSING` — no existen `plan.md` ni `plan.json`.
3. `DOC_ORACLE_RED_MISSING` — no existe `oracle-red.log`.
4. `PERSIST_V2_PLAN_PAIR_MISSING` — expediente v2 incompleto (falta slot pareado `plan`).
5. `ARGOS_CANNOT_CONSUME_SPEC` — el proceso `feature` exige contexto unificado `objectives.md` + `spec.md`.

## 6. Hallazgos no bloqueantes

1. `DESIGN_AND_EXECUTION_SKIPPED_FORGE_ALREADY_PRESENT` — Dedalo y Tekton omitidos en esta reentrada; el producto ya estaba en HEAD.
2. `IMPLEMENTATION_READS_LLM_RUNTIME_LOCAL_WITHOUT_SANITIZED_CONFIG_MODULE` — `llm_runtime_status.rs` lee el mismo perfil local que `sanitized_config` expone como `llm_runtime_local`, sin importar ese módulo. AC-2 observable (proyección, disponibilidad, 0 secretos, 0 DA-2) sí se cumple.
3. `F5_SCHEMA_ID_REGISTERED_WITHOUT_JSONSCHEMA_FILE` — contrato registrado por id; no hay JSON Schema en disco para validar el payload live.
4. `AC1_INVOCATION_WITHOUT_SDDIA_ALLOW_STALE_RUNTIME_ENV` — `run_check` no inyecta env; KA-TOR-01 reporta `stale_count: 0`.
5. `TIMING_CARGO_GRANULARITY_0_01S` — cargo informa `0.01s` para 5 tests; no hay medición sub-ms.
6. `EVOL_MATERIAL_UNREGISTERED_PENDING_DCC` — 6 paths productivos sin correlato evolution; sello en DCC.
7. `GATE_EVOLUTION_STALE_BASE_ORIGIN_MAIN` — gate en modo degradado stale.
8. `WORKTREE_DIRTY_HANDOFF_AUDIT_AND_OBJECTIVES_DURING_VERIFICATION` — porcelain documental esperado.
9. `OBJECTIVES_JSON_CRITERIA_STILL_OPEN` — AC-1..AC-3 siguen `open`; el cierre de criteria corresponde a PPR/DCC.
10. `IMPLEMENTATION_FRONTMATTER_ITEMS_ABSENT` / `EXECUTION_FRONTMATTER_ITEMS_APPLIED_ABSENT` / `EXECUTION_JSON_PHASES_CLOSED_EMPTY`.
11. `ORACLE_GREEN_HEAD_01F29EE9_SUPERSEDED_BY_B58558FD` — el log verde cita un HEAD anterior; Argos re-aduanó sobre `b58558fd`.
12. `VALIDATED_TREE_SHA_AND_DIFF_DIGEST_NOT_MATERIALIZED` — no inventados.

## 7. git_changes / branch

`git_changes` por inventario: `gate-evolution --range` (touchpoints productivos) + porcelain MCP + `docs/audits/AUT-380.md` + directorio persist. No es stdout de cápsula git-manager de esta sesión Argos (la cápsula no se invocó como tool).

| Campo | Valor |
|-------|-------|
| `branch` | `feat/sddia-qa-llm-runtime-status` |
| `validated_base_sha` | `7d73e9ab3c07cd1b08a94d696ed755195be9c081` |
| `validated_head_sha` | `b58558fdb7c854cd5b02d77e1f35b0672cce6f84` |
| `validated_tree_sha` / `diff_digest` | no materializados |

## 8. Blueprint de corrección

Reentrada del proceso `feature` (no improvisar artefactos desde Argos):

1. `agent:dedalo` — materializar `spec.md` y par `plan.md`/`plan.json` bajo `persist_ref`, con oráculos mecánicos por AC y decisión explícita sobre consumo de `sanitized_config`.
2. `agent:tekton` — capturar `oracle-red.log` (o justificar captura retrospectiva trazable), completar `execution.md`/`execution.json` (`phases_closed`, baseline hermético) y, si DCC lo exige, correlato evolution de los 6 paths.
3. `agent:argos` — re-verificar con spec+plan+oracle-red presentes; no elevar `global: APTO` mientras esos artefactos falten.

Delegaciones: `agent:dedalo`, `agent:tekton`, `agent:argos`. Cápsulas de re-aduana: `SddIA/target/release/sddia-qa` (`llm-runtime-status`, `run-cargo-test`, `verify-compiled-capsules`, `verify-process-integrity`).

## 9. Veredicto Argos

**fail** — `NO_APTO`. Evidence Bridge R1/R2 y KM R3 en verde. AC-1..AC-3 aptos por re-aduana live. Expediente documental incompleto: faltan spec, plan y oracle-red. Sin writes KM ilegítimos.
