---
global: APTO
verdict: ok
checks:
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  F2_DOC_GATE: APTO
  F3_TECH_GATE: APTO
  F4_RBAC_GATE: APTO
  ROOT_TOPOLOGY_CLEAN: APTO
  AC-1: APTO
  AC-2: APTO
  AC-3: APTO
  AC-4: APTO
  AC-5: APTO
  AC-6: APTO
  AC-7: APTO
  AC-8: APTO
  AC-9: APTO
  DOC_SPEC: APTO
  DOC_PLAN: APTO
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  DOC_CLOSURE: APTO
  KA-TOR-01: APTO
  GIT_COMMIT_DELIVERY: APTO
  P7_SCOPE: APTO
git_changes:
- SddIA/engine/execute-process/src/engine/phase_invocation_stdio.rs
- SddIA/engine/execute-process/src/engine/workspace.rs
- SddIA/engine/execute-process/tests/phase_invocation_stdio.rs
- SddIA/process/system-deep-audit.md
- SddIA/process/wave-zero-probe.md
- docs/fixes/aut-368/objectives.md
- docs/fixes/aut-368/spec.md
- docs/fixes/aut-368/plan.md
- docs/fixes/aut-368/implementation.md
- docs/fixes/aut-368/execution.md
- docs/fixes/aut-368/oracle-green.log
- docs/fixes/aut-368/validacion.md
branch: fix/aut-368
branch_name: fix/aut-368
feature_name: aut-368
created: 2026-12-31
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-368
tracker_ref: AUT-368
pbi_ref: AUT-368
execution_id: 6efce64e-c991-4c2b-9f34-52bf6bcbb75f
agent: argos
runtime_evidence_source: native_state
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_digest: 7682dd020a025b4f76e86fff3e3baa3a
git_manager_invoked: true
head_sha: 728f85ceb1c0e4dc72dc1cd527bd5d8dfd0e56fb
merge_base: 57bf4f996baa1abe0c4c57bdc8ab58c5c97fb5b7
blocking_findings: []
non_blocking_findings:
- 'EVOLUTION_DEFERRED_TO_DCC: gate-evolution --range reporta EVOL_MATERIAL_UNREGISTERED sobre los 5 ficheros bajo SddIA/ antes de delivery-close-cycle; por contrato (delivery-close-cycle v2.1.0), la fase materializar_evolution ejecuta sddia-qa evolution-write y commitea SddIA/evolution/ antes de aduana_evolution y sello_diff_validacion'
- 'PBI_FILE_NOT_MATERIALIZED: cuerpo del PBI AUT-368 no materializado en piloto (tracker.provider=linear); alcance anclado en semilla y objectives.md'
- 'RESUME_STATE_AS_OF_NOTE: state.as_of_utc es idempotente dentro de la misma corrida (or_insert_with); en reanudaciones entre invocaciones separadas que no rehidraten state en disco se genera un nuevo timestamp UTC'
- 'TRANSIENT_REFINE_TEST_PARALLELISM: en la primera ejecución de execute-process --lib falló ac_0c_creates_tracker_ref_when_missing por EOF en concurrencia; verificado en verde en aislamiento (0.13s) y en re-ejecución completa de execute-process --lib (1435 passed; 0 failed; 1 ignored)'
validated_base_sha: 57bf4f996baa1abe0c4c57bdc8ab58c5c97fb5b7
validated_head_sha: d8350ef876f688fd9066c34103322f28271d355c
validated_tree_sha: 90349e6d1d2d8564af8fadb0db033c0a1b86de75
diff_digest: sha256:e16428e504f6b7ef2631b6552d8f6f1d33a15664055cf1b920a886a19322c183
---

# Validación — AUT-368 (Argos / Verificación)

## Dictamen

**global: APTO** / **verdict: ok** — Re-auditoría independiente completada sobre la rama `fix/aut-368` (`HEAD: 728f85ce`, `merge_base: 57bf4f99`) tras la remediación de los tres bloqueos de la ronda previa (`KA-TOR-01`, `DOC_CLOSURE_EXECUTION_LITERALS` y `GIT_COMMIT_DELIVERY`).

La entrega cumple íntegramente **AC-1..AC-9**, la aduana Argos (**Evidence Bridge + KM R1/R2/R3**), la coherencia de cierre documental (`validate_doc_closure_coherence` / `apto_coherence.rs`), el sellado de cápsulas compiladas (`KA-TOR-01`, `stale_count: 0`), el presupuesto P7 de `execute-process` (`108988/109000 LOC`) y los oráculos de integridad y pruebas del ecosistema.

## Verificación de remediación de bloqueos previos

| Bloqueo previo | Estado actual | Evidencia en vivo |
|----------------|---------------|-------------------|
| `KA_TOR_01_STALE_BINARIES` | **RESUELTO** | `SddIA/target/release/sddia-qa verify-compiled-capsules --json` → `exit_code: 0`, `success: true`, `binary_count: 43`, `crate_count: 43`, `stale_count: 0`, `missing_count: 0`, `profiles_checked: ["release", "debug"]`. |
| `DOC_CLOSURE_EXECUTION_LITERALS` | **RESUELTO** | `docs/fixes/aut-368/execution.md` saneado (0 ocurrencias de literales prohibidos `NO EJECUTADO`, `PARCIAL`, `Shell Rejected`, `oráculos pendientes`), `verdict: ok`, recuento P7 registrado (`108988/109000`) y `plan.md` con las 7 fases (`paso0..paso6`) en `status: done`. |
| `GIT_UNCOMMITTED_DELIVERY` | **RESUELTO** | `sddia-qa repo-baseline-status --json` → `branch: "fix/aut-368"`, `head_eq_main_eq_origin: false`, `head_full: "728f85ceb1c0e4dc72dc1cd527bd5d8dfd0e56fb"`; código, procesos, tests y docs commiteados en rama (`porcelain_count: 2` limitado a artefactos de verificación/runtime en `docs/fixes/aut-368/`). |

## Aduana Argos — Evidence Bridge y KM (R1/R2/R3)

| Check | Estado | Evidencia |
|-------|--------|-----------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | Copiado del bloque más reciente `### Runtime evidence (machine)` (`schema: kalma2-agent-runtime-evidence/v1`, `materialized_at: "2026-12-31T15:03:47Z"`, `source: native_state`, `formal_execute_process: true`, `TECH_FORMAL_EXECUTE_PROCESS: APTO`, `formal_evidence_detail: "verify-process-integrity: OK"`, `notes: "handoff-git-apto; handoff-formal-scan; idempotent-hit"`). Reconfirmado en vivo: `verify-process-integrity: OK`. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Copiado del bloque `### Runtime evidence (machine)` (`git_manager_invoked: true`, `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; digest previo: `"7682dd020a025b4f76e86fff3e3baa3a"`). Reconfirmado vía MCP `git_status` y `sddia-qa repo-baseline-status --json`. |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | 0 escrituras bajo `docs/todos/**`; `tracker.provider: linear` (`.SddIA/project.md`) y `docs/todos/pending` vacío (`[]`). |

## Matriz de Criterios de Aceptación

| AC | Estado | Evidencia auditada |
|----|--------|--------------------|
| **AC-1** | **APTO** | Lectura directa vía MCP `fs_read` de `SddIA/process/wave-zero-probe.md` y `SddIA/process/system-deep-audit.md`: 0 ocurrencias de `1970-01-01T00:00:00Z`; snapshot usa `stdin_spec` y tanto snapshot como persist resuelven `as_of: { from_process_state: as_of_utc }`. |
| **AC-2** | **APTO** | `bootstrap_workspace` en `SddIA/engine/execute-process/src/engine/workspace.rs` inserta `as_of_utc` mediante `obj.entry("as_of_utc").or_insert_with(...)` en RFC3339 UTC sin fracción (`SecondsFormat::Secs, true`). Verificado en vivo por `aut368_as_of_utc_idempotent_on_bootstrap`. |
| **AC-3** | **APTO** | `aut368_real_processes_share_as_of_from_state` en `SddIA/engine/execute-process/tests/phase_invocation_stdio.rs` verifica sobre ambos procesos reales del repo que snapshot y persist resuelven `request.as_of == state.as_of_utc`. |
| **AC-4** | **APTO** | `resolve_input_or_workspace_file` y `read_workspace_artifact` en `phase_invocation_stdio.rs` cargan `audit_report_payload.json` (parseado JSON) y `narrative.md` (UTF-8 string) desde `{repo}/{workspace_path}`. Verificado en vivo por `aut368_or_workspace_file_loads_artifacts`. |
| **AC-5** | **APTO** | Si `inputs[from_process_input]` existe y no es `null`, prevalece sobre el fichero del workspace. Verificado en vivo por `aut368_process_input_precedence_over_workspace_file`. |
| **AC-6** | **APTO** | Fichero ausente → `PHASE2_ARTIFACT_MISSING: <rel_ws>/<name>`; nombre con `/`, `\`, `..` o vacío → `or_workspace_file: nombre inválido`; JSON malformado → `workspace JSON inválido`. Verificado en vivo por `aut368_or_workspace_file_errors`. |
| **AC-7** | **APTO** | `aut354_ac3_p7_line_budget` en verde en vivo (`1 passed; 0 failed`); constante `P7_EXECUTE_PROCESS_LINE_BUDGET_OLA0 = 109_000` intacta en `aut354_oracles.rs`; total reportado en `execution.md` y `oracle-green.log` (`108988/109000 LOC`, tests inline migrados a `tests/phase_invocation_stdio.rs`). |
| **AC-8** | **APTO** | `hash_signature` recalculado en `wave-zero-probe.md` (`sha256:37966579139661aa…`) y `system-deep-audit.md` (`sha256:5df150cfe330b481…`). Reconfirmado en vivo: `verify-process-integrity: OK`. |
| **AC-9** | **APTO** | Tests migrados `resolves_stdin_json_for_phase` y `nested_stdin_spec_resolves_persist_request` verdes en vivo; 5/5 tests `aut368` verdes; suite completa `execute-process --lib` verde (`1435 passed; 0 failed; 1 ignored`). |

## Re-verificación independiente (Argos vía MCP `run_check`)

- `SddIA/target/release/sddia-qa repo-baseline-status --json` → `exit_code: 0`, `branch: "fix/aut-368"`, `head_eq_main_eq_origin: false`, `head_short: "728f85ce"`.
- `SddIA/target/release/sddia-qa verify-compiled-capsules --json` → `exit_code: 0`, `success: true`, `binary_count: 43`, `crate_count: 43`, `stale_count: 0`, `missing_count: 0`, `profiles_checked: ["release", "debug"]`.
- `SddIA/target/release/sddia-qa verify-process-integrity` → `exit_code: 0`, `verify-process-integrity: OK`.
- `SddIA/target/release/sddia-qa verify-tools-index` → `exit_code: 0`, `verify-tools-index: OK`.
- `SddIA/target/release/sddia-qa verify-contracts-parity --json` → `exit_code: 0`, `ok: true`, `checked_schemas: 19`, `errors: []`.
- `SddIA/target/release/sddia-qa gate-entity-no-anemia --json --if-touched` → `exit_code: 0`, `ok: true`, `scanned: 2`, `violation_count: 0`.
- `SddIA/target/release/sddia-qa gate-allowlist-ratchet --json` → `exit_code: 0`, `ok: true`, `violations: []`.
- `SddIA/target/release/sddia-qa audit-eda-coverage --scan --json` → `exit_code: 0`, `indexed_entities: 184`, `orphan_count: 0`.
- `SddIA/target/release/sddia-qa verify-diff-digest --json` → `exit_code: 0`, `ok: true`, `merge_base: 57bf4f99…`, `head_sha: 728f85ce…`.
- `SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut354_ac3_p7_line_budget -- --nocapture` → `exit_code: 0`, **1 passed; 0 failed**.
- `SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process aut368` → `exit_code: 0`, **5 passed; 0 failed** (1 unitario `workspace` + 4 integración `tests/phase_invocation_stdio.rs`).
- `SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process resolves_stdin_json_for_phase` → `exit_code: 0`, **1 passed; 0 failed**.
- `SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process nested_stdin_spec_resolves_persist_request` → `exit_code: 0`, **1 passed; 0 failed**.
- `SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib` → `exit_code: 0`, **1435 passed; 0 failed; 1 ignored** (tras confirmar en aislamiento `ac_0c_creates_tracker_ref_when_missing` ok en 0.13s).
- `SddIA/target/release/sddia-qa gate-evolution --json --range` → `exit_code: 2` (`EVOL_MATERIAL_UNREGISTERED` en los 5 ficheros bajo `SddIA/`); comportamiento esperado antes de `delivery-close-cycle` (cuya fase `materializar_evolution` ejecuta `sddia-qa evolution-write` y commitea `SddIA/evolution/` antes de `aduana_evolution` y `sello_diff_validacion`).

## git_changes y branch

- **branch**: `fix/aut-368` (`HEAD: 728f85ceb1c0e4dc72dc1cd527bd5d8dfd0e56fb`, `merge_base: 57bf4f996baa1abe0c4c57bdc8ab58c5c97fb5b7`).
- **Superficie productiva, procesos y tests (5 ficheros commiteados)**:
  - `SddIA/engine/execute-process/src/engine/phase_invocation_stdio.rs`
  - `SddIA/engine/execute-process/src/engine/workspace.rs`
  - `SddIA/engine/execute-process/tests/phase_invocation_stdio.rs`
  - `SddIA/process/wave-zero-probe.md`
  - `SddIA/process/system-deep-audit.md`
- **Artefactos de persistencia en `docs/fixes/aut-368/`**: `objectives.md`, `spec.md`, `plan.md`, `implementation.md`, `execution.md`, `oracle-green.log`, `validacion.md`.