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
  AC-5: APTO
  AC-6: APTO
  AC-7: APTO
  DOC_SPEC: APTO
  DOC_PLAN: APTO
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  DOC_ORACLE_RED_FILE: APTO
  DOC_ORACLE_GREEN_FILE: APTO
  P7_SCOPE: APTO
  KA-TOR-01: APTO
git_changes:
- SddIA/contracts/sddia.process.execution-telemetry.schema.json
- SddIA/sddia-io/src/execution_telemetry_build.rs
- SddIA/sddia-io/src/execution_telemetry_contracts.rs
- docs/audits/AUT-365.md
- docs/fixes/aut-365/
branch: fix/aut-365
branch_name: fix/aut-365
feature_name: aut-365
created: 2026-12-31
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-365
tracker_ref: AUT-365
pbi_ref: AUT-365
execution_id: 12ef72dc-f4d3-4b0a-8a1f-000a4bec55c7
agent: argos
runtime_evidence_source: prosthesis_subprocess
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_digest: 866475b9e16886721dfd9a2449fb177c
git_manager_invoked: true
blocking_findings: []
non_blocking_findings:
- 'PBI_FILE_NOT_MATERIALIZED: fichero PBI AUT-365 no materializado en piloto; alcance anclado en semilla y objectives.md'
- 'PARAPHRASED_UNIT_FIXTURES_P3_P6: AUT365_P3 y AUT365_P6 conservan prefijos/tokens y ellipsis multibyte pero parafrasean el tramo final; verificado en vivo contra literales exactos del ledger 2026-12-30/31 con sddia-qa telemetry-rollup (0 UNCLASSIFIED)'
- 'DA2_TEST_PARTIAL_PREFIX_ASSERTIONS: vacuna DA-2 ejercita ruta host, .SddIA/workspaces/ y timestamp; implementacion auditada cubre tambien ~/..., C:\/C:/, .SddIA/telemetry/ y .SddIA/state/'
- 'EVOL_AUTO_SEAL_PENDING_DCC: gate-evolution --range reporta EVOL_MATERIAL_UNREGISTERED en los 3 ficheros de producto; correlato de evolucion corresponde al cierre DCC'
- 'DOCS_AUDITS_AUT365_PRESENT: docs/audits/AUT-365.md corresponde al artefacto automatico llm-interaction-audit'
- 'COMMIT_HISTORY_TWO_COMMITS_ON_BRANCH: execution.md cita 70914cfe; HEAD actual en fix/aut-365 es c5ddecb1 (commit documental posterior de cierre T4)'
validated_base_sha: 68b89d3d8e6ada866b6d40f403d4f9c52156c55b
validated_head_sha: 0efbb0f9837654ab018363e62c25cffe47958982
validated_tree_sha: 31039a6c8810eb95b6484befb53f669aa75742e1
diff_digest: sha256:c7343b8ba12ffaabdcef1b41dbe9e51cb7aabf411ad2e8953a59585f4aa7ce03
---

# Validación — AUT-365 (Argos / Verificación)

## Dictamen

**global: APTO** / **verdict: ok** — Auditoría completa de `fix/aut-365` (`68b89d3d..c5ddecb1`) sin mutación de producto. La entrega añade la variante aditiva `AgentVerdictBlocked` (`AGENT_VERDICT_BLOCKED`) manteniendo ABI `1.1.0` y sincronía de schema JSON, normaliza `raw_code` en fases `blocked` mediante `normalize_friction_prose` (sin markdown, viñetas ni fugas DA-2 y con corte seguro en 200 caracteres por frontera de `char`) y extrae tokens canónicos en el builder (`execution_telemetry_build.rs`), clasificando las prosas libres y literales `gate-entity-no-anemia failed` / `SNAPSHOT_DIRTY_SKIPPED` en `map_friction_code`. La re-verificación independiente vía `sddia-qa` confirma 11/11 vacunas `aut365_`, 62/62 tests `--lib` en `sddia-io`, 88/88 en `sddia-telemetry-rollup`, paridad de contratos 19/19, KA-TOR-01 43/43 (`stale_count: 0`) y **0 entradas `UNCLASSIFIED`** en la consulta en vivo de las ventanas `2026-12-30` y `2026-12-31`.

## Aduana Argos — Evidence Bridge y KM (R1/R2/R3)

| Check | Veredicto | Evidencia |
|-------|-----------|-----------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | Copiado del bloque `### Runtime evidence (machine)` (`schema: kalma2-agent-runtime-evidence/v1`, `source: prosthesis_subprocess`, `formal_execute_process: true`, `formal_evidence_detail: "verify-process-integrity: OK"`). Reconfirmado en vivo vía MCP `run_check`: `sddia-qa verify-process-integrity` → `verify-process-integrity: OK`. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Copiado del bloque `### Runtime evidence (machine)` (`git_manager_invoked: true`, `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`, `git_evidence_digest: "866475b9e16886721dfd9a2449fb177c"`). Estado en vivo confirmado mediante MCP `git_status` y `sddia-qa repo-baseline-status --json`. |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | 0 escrituras bajo `docs/todos/**` según `git_status`, `repo-baseline-status` y `fs_list` de `docs/todos/pending` (`[]`). |

## Matriz de Criterios de Aceptación

| AC | Estado | Evidencia auditada |
|----|--------|--------------------|
| **AC-1** | **APTO** | `map_friction_code` clasifica P1, P3 y P6 en `AgentVerdictBlocked`, P2 en `KaTor01Drift` (precedencia de `stale_count`/`rebuild release`), P4 en `EntityAnemiaViolation` y P5 en `DirtyWorktreeUnclosed`, preservando `raw_code` original. Re-ejecutado vía `sddia-qa run-cargo-test -- -p sddia-io --lib aut365_` (`aut365_pareto_prose_maps_to_canonical_codes`, `aut365_stale_rebuild_precedes_verdict`) y validado en vivo sobre los literales verbatim del ledger con `sddia-qa telemetry-rollup --since/--until` para `2026-12-30` y `2026-12-31` → **0 `UNCLASSIFIED`**. |
| **AC-2** | **APTO** | En `execution_telemetry_build.rs`, solo la rama `message` cuando `status == "blocked"` invoca `normalize_friction_raw_message` → `normalize_friction_prose` (sin `**`, `__`, backticks ni viñeta inicial; ≤ 200 caracteres con `cap_chars` por frontera de `char`). Fases no `blocked` ignoran `message`; `collect_friction_codes` deduplica `Veredicto: **blocked**.` y `Veredicto: blocked.`. Cubierto por `aut365_builder_blocked_message_normalized_raw_code`, `aut365_builder_dedups_typographic_variants`, `aut365_builder_non_blocked_message_ignored` y `aut365_normalize_prose_caps_on_char_boundary`. |
| **AC-3** | **APTO** | `normalize_friction_prose` filtra `token_is_absolute_host_path` (`/…`, `~/…`, `C:\…`/`C:/…`), `token_is_timestamp` y `token_is_ephemeral_instance_path` (`.SddIA/workspaces/`, `.SddIA/telemetry/`, `.SddIA/state/`). Idempotencia validada en `aut365_normalize_prose_strips_markdown_and_bullets`; la vacuna `aut365_normalize_prose_drops_da2_paths` construye la ruta de host por concatenación de `char` sin literales de host en el código fuente. |
| **AC-4** | **APTO** | `normalize_friction_raw_message` en el builder escanea tokens recortando puntuación y extrae el primer token canónico cuando la prosa completa queda `Unclassified` (`aut365_builder_extracts_canonical_token_from_prose` verde: `HEADLESS_SHELL_DENIED`). El mapper conserva literales estrictos con rechazo de afijos (`aut365_exact_literals_reject_affixes` y `aut333_exact_literals_reject_affixes` verdes). |
| **AC-5** | **APTO** | `ProcessExecutionTelemetryDto::SCHEMA_VERSION == "1.1.0"`, serde de `FrictionCodeDto::AgentVerdictBlocked` == `"AGENT_VERDICT_BLOCKED"`, `deny_unknown_fields` intacto en DTOs (`aut365_agent_verdict_blocked_serde_token_abi_110` verde). `SddIA/contracts/sddia.process.execution-telemetry.schema.json` conserva `x-sddia.version: "1.1.0"` e incluye `"AGENT_VERDICT_BLOCKED"` antes de `"UNCLASSIFIED"`. Reconfirmado vía `sddia-qa verify-contracts-parity --json` → `ok: true`, `checked_schemas: 19`, `errors: []`. |
| **AC-6** | **APTO** | Regresión completa `sddia-qa run-cargo-test --json -- -p sddia-io --lib` → `62 passed; 0 failed` (incluye `aut209_`, `aut225_`, `aut227_`, `aut232_`, `aut245_`, `aut253_`, `aut261_`, `aut263_`, `aut264_`, `aut333_`, `aut365_`, `friction_*` y `build_includes_friction_dedup`). Consumidor `sddia-telemetry-rollup --lib` → `88 passed; 0 failed`. |
| **AC-7** | **APTO** | KA-TOR-01 reconfirmado vía `sddia-qa verify-compiled-capsules --json` → `success: true`, `binary_count: 43`, `crate_count: 43`, `profiles_checked: ["release", "debug"]`, `stale_count: 0`, `missing_count: 0`. Alcance del diff confirmado por `gate-evolution --range`: exactamente los 3 ficheros de producto (`execution_telemetry_contracts.rs`, `execution_telemetry_build.rs`, `sddia.process.execution-telemetry.schema.json`) + `docs/fixes/aut-365/` (y `docs/audits/AUT-365.md` automático). 0 cambios en `sddia-core`, `execute-process`, `.SddIA/telemetry/` ni `docs/todos/`. |

## Re-verificación independiente (Argos vía MCP `run_check`)

- `SddIA/target/release/sddia-qa run-cargo-test --json -- -p sddia-io --lib aut365_` → `exit_code: 0`, **11 passed; 0 failed**.
- `SddIA/target/release/sddia-qa run-cargo-test --json -- -p sddia-io --lib` → `exit_code: 0`, **62 passed; 0 failed**.
- `SddIA/target/release/sddia-qa run-cargo-test --json -- -p sddia-telemetry-rollup --lib` → `exit_code: 0`, **88 passed; 0 failed**.
- `SddIA/target/release/sddia-qa verify-contracts-parity --json` → `ok: true`, `checked_schemas: 19`, `errors: []`.
- `SddIA/target/release/sddia-qa verify-compiled-capsules --json` → `success: true`, 43/43, perfiles `["release", "debug"]`, `stale_count: 0`, `missing_count: 0`.
- `SddIA/target/release/sddia-qa verify-process-integrity` → `verify-process-integrity: OK`.
- `SddIA/target/release/sddia-qa gate-entity-no-anemia --json --if-touched` → `ok: true`, `violation_count: 0`.
- `SddIA/target/release/sddia-qa gate-allowlist-ratchet --json` → `ok: true`, `violations: []`.
- `SddIA/target/release/sddia-qa telemetry-rollup --since 2026-12-30T00:00:00Z --until 2026-12-30T23:59:59Z --json` → **0 `UNCLASSIFIED`** (`AGENT_VERDICT_BLOCKED` freq 3, `KA_TOR01_DRIFT` freq 1, `ENTITY_ANEMIA_VIOLATION` freq 1, `DIRTY_WORKTREE_UNCLOSED` freq 1).
- `SddIA/target/release/sddia-qa telemetry-rollup --since 2026-12-31T00:00:00Z --until 2026-12-31T23:59:59Z --json` → **0 `UNCLASSIFIED`** (`KA_TOR01_DRIFT` freq 1, `AGENT_VERDICT_BLOCKED` freq 1, `PARENTAL_CLOSE_GATE_BLOCKED` freq 1).

## git_changes y branch

- **branch**: `fix/aut-365` (`.git/HEAD` → `refs/heads/fix/aut-365`; `repo-baseline-status.branch` ≡ `fix/aut-365`).
- **base (`main`)**: `68b89d3d8e6ada866b6d40f403d4f9c52156c55b` (`verify-diff-digest.merge_base`).
- **HEAD**: `c5ddecb1b85a144d9e7cfe67e87e31bcd5c0402b` (commits `70914cfe` de producto y `c5ddecb1` documental T4).
- **Superficie productiva**: `SddIA/sddia-io/src/execution_telemetry_contracts.rs`, `SddIA/sddia-io/src/execution_telemetry_build.rs`, `SddIA/contracts/sddia.process.execution-telemetry.schema.json`.
- **Artefactos de persistencia**: `docs/fixes/aut-365/` (`objectives.md`, `spec.md`, `plan.md`, `implementation.md`, `execution.md`, `oracle-red.log`, `oracle-green.log`, `validacion.md`) y `docs/audits/AUT-365.md`.
- **Sello diff (`validated_tree_sha` / `diff_digest`)**: pendiente de la fase posterior `Sello diff validacion` en DCC (`verify-diff-digest`: `ok: true`, `checked: []`).

## Auditoría documental bajo `docs/fixes/aut-365/`

- `spec.md`: D1–D9 y AC-1..AC-7 completos (`dedalo_verdict: ok`).
- `plan.md`: T0–T4 todos en `status: done`, 0 fases abiertas.
- `implementation.md` y `execution.md`: presentes, coherentes y libres de literales bloqueantes de `doc_closure`.
- `oracle-red.log` y `oracle-green.log`: presentes y sin rutas absolutas de host.

## Hallazgos bloqueantes

Ninguno.

## Hallazgos no bloqueantes

1. `PBI_FILE_NOT_MATERIALIZED` — el cuerpo del PBI `AUT-365` no está materializado en el piloto; el alcance quedó anclado en la semilla y `objectives.md`.
2. `PARAPHRASED_UNIT_FIXTURES_P3_P6` — `AUT365_P3` y `AUT365_P6` en `execution_telemetry_contracts.rs` parafrasean el cierre de la prosa del rollup manteniendo prefijos, tokens y `…` multibyte; mitigado mediante consulta en vivo `sddia-qa telemetry-rollup --since/--until` sobre el ledger real de 2026-12-30 y 2026-12-31 (0 `UNCLASSIFIED`).
3. `DA2_TEST_PARTIAL_PREFIX_ASSERTIONS` — `aut365_normalize_prose_drops_da2_paths` ejercita ruta host `/…`, `.SddIA/workspaces/` y timestamp; el código auditado cubre también `~/…`, `C:\…`/`C:/…`, `.SddIA/telemetry/` y `.SddIA/state/`.
4. `EVOL_AUTO_SEAL_PENDING_DCC` — `gate-evolution --range` señala `EVOL_MATERIAL_UNREGISTERED` en los 3 ficheros de producto; el sello de evolución se materializa en DCC.
5. `DOCS_AUDITS_AUT365_PRESENT` — `docs/audits/AUT-365.md` es el registro automático `llm-interaction-audit`.
6. `COMMIT_HISTORY_TWO_COMMITS_ON_BRANCH` — `execution.md` referencia `70914cfe`; el reflog muestra además el commit documental `c5ddecb1`.