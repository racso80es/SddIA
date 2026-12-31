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
  AC-6: NO_APLICABLE
  DOC_SPEC: APTO
  DOC_PLAN: APTO
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  DOC_ORACLE_RED_FILE: APTO
  DOC_ORACLE_GREEN_FILE: APTO
  P7_SCOPE: APTO
  KA-TOR-01: APTO
branch: fix/aut-364
branch_name: fix/aut-364
feature_name: aut-364
created: "2026-12-31"
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-364
tracker_ref: AUT-364
pbi_ref: AUT-364
execution_id: "89589e2a-25d2-413e-b53c-5f64a42aa89e"
agent: argos
runtime_evidence_source: prosthesis_subprocess
formal_evidence_detail: "verify-process-integrity: OK"
git_manager_invoked: true
blocking_findings: []
non_blocking_findings:
  - PBI_FILE_NOT_MATERIALIZED
  - TEKTON_PYTHON_HOST_BYPASS_AND_SUMMARY_LOGS
  - AC6_LIVE_PHASE_REPORT_IN_PROGRESS
  - DOCS_AUDITS_AUT364_PRESENT
git_changes:
  - SddIA/scripts/tools/kalma2-agent-runtime-cursor.py
  - SddIA/scripts/tools/test_kalma2_runtime_aut364.py
  - docs/audits/AUT-364.md
  - docs/fixes/aut-364/
---

# Validación — AUT-364 (Argos)

## Dictamen

**global: APTO** / **verdict: ok** — El wrapper `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py` captura el literal `model` de `system/init` en `parse_cli_structured_stdout` como fallback cuando `result` omite `model`, preservando la precedencia `result.model > system/init.model`, el literal sin normalización y el sello L-SEAL (AUT-346) sin leer `resolved_model` ni modificar `sddia-aduana`, `sddia-io`, `sddia-core` ni `sddia-telemetry-rollup`.

## Aduana Argos — Evidence Bridge y KM

| Check | Estado | Evidencia |
|-------|--------|-----------|
| `TECH_FORMAL_EXECUTE_PROCESS` | APTO | Bloque `Runtime evidence (machine)` más reciente (`source: prosthesis_subprocess`, `formal_execute_process: true`, `formal_evidence_detail: "verify-process-integrity: OK"`). |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | APTO | Bloque `Runtime evidence (machine)` (`git_manager_invoked: true`, `notes: "handoff-git-apto"`) y `git_status` vía MCP `sddia-workspace-server`. |
| `RBAC_AUTHORING_KM_POLICY` | APTO | 0 escrituras bajo `docs/todos/**` según `git_status`. |

## Matriz de Criterios de Aceptación

| AC | Estado | Evidencia auditada |
|----|--------|--------------------|
| AC-1 | APTO | `parse_cli_structured_stdout` (L258–302) captura `system/init.model` y lo propaga a `normalize_provider_usage` → `seal_verified_llm_attrs` (`provider: "cursor"`, `model` literal); cubierto por `test_aut364_init_model_sealed_when_result_lacks_model` y `test_aut364_run_agent_phase_emits_sealed_pair_from_init` (rojo previo en `oracle-red.log`, verde en `oracle-green.log`). |
| AC-2 | APTO | Precedencia `terminal.model` > `init_model` (L297–302) e ignorado de blancos/ausentes verificado en código y vacunas `test_aut364_result_model_wins_over_init`, `test_aut364_blank_init_model_is_ignored`, `test_aut364_no_init_keeps_lseal_without_model`. |
| AC-3 | APTO | L-SEAL intacto: `seal_verified_llm_attrs` (L196–226) y `run_agent_phase` (L2408–2437) sin cambios de contrato; `test_aut364_seal_never_reads_dispatch_model` + variante sin init en `run_agent_phase`; re-verificación independiente por Argos vía MCP `run_check`: `sddia-aduana --lib aut346` (4/4 OK, `aut346_s3_does_not_copy_local_resolved_model` OK) y `execute-process --lib aut346` (4/4 OK). |
| AC-4 | APTO | Regresión Python reportada en `oracle-green.log` (6+10+8+27 = 51 tests OK) y re-verificación independiente por Argos vía MCP `run_check`: `sddia-telemetry-rollup --lib llm_coverage` (4/4 OK, `aut346_mixed_provider_model_buckets` OK) y `verify-compiled-capsules --json` (`success: true`, `binary_count: 43`, `crate_count: 43`, `stale_count: 0`, `missing_count: 0`). |
| AC-5 | APTO | Radio cerrado confirmado por `git_status`: solo `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py`, `SddIA/scripts/tools/test_kalma2_runtime_aut364.py`, `docs/fixes/aut-364/` y `docs/audits/AUT-364.md` (auditoría estándar `llm-interaction-audit`). 0 B en Rust (`sddia-io`, `sddia-core`, `sddia-aduana`, `sddia-telemetry-rollup`, `execute-process`), genoma `SddIA/*` y `docs/todos/`. |
| AC-6 | NO_APLICABLE | Lectura viva de `.SddIA/workspaces/bug-fix/89589e2a-25d2-413e-b53c-5f64a42aa89e/phase_reports.json`: fases `design` y `execution` se iniciaron con el wrapper pre-mutación (`usage` sin `model`) y `verification` está `in_progress`. Al cierre de esta fase CLI o en fases posteriores el wrapper ya mutado sellará `usage.model`. |

## Re-verificación independiente (Argos vía MCP `run_check`)

- `SddIA/target/release/sddia-qa run-cargo-test --json -- -p sddia-aduana --lib aut346` → `exit_code: 0`, 4 passed (`aut346_s1`..`aut346_s4`).
- `SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut346` → `exit_code: 0`, 4 passed (`aut346_s1`..`aut346_s4`).
- `SddIA/target/release/sddia-qa run-cargo-test --json -- -p sddia-telemetry-rollup --lib llm_coverage` → `exit_code: 0`, 4 passed.
- `SddIA/target/release/sddia-qa verify-compiled-capsules --json` → `success: true`, 43/43, `stale_count: 0`, `missing_count: 0`.

## Hallazgos no bloqueantes

- `PBI_FILE_NOT_MATERIALIZED`: el fichero PBI `AUT-364` no existe en el piloto; el alcance quedó anclado en la semilla y `objectives.md`.
- `TEKTON_PYTHON_HOST_BYPASS_AND_SUMMARY_LOGS`: `python3` está denegado en MCP `run_check` (Cerbero), por lo que Tekton ejecutó las pruebas Python en host y volcó un resumen en `oracle-red.log`/`oracle-green.log` en lugar de stdout íntegro; el código del wrapper y de las 6 vacunas fue auditado línea por línea por Argos vía MCP `fs_read`.
- `AC6_LIVE_PHASE_REPORT_IN_PROGRESS`: `phase_reports.json` aún no contiene ninguna fase CLI completada posterior a la mutación del wrapper.
- `DOCS_AUDITS_AUT364_PRESENT`: `docs/audits/AUT-364.md` corresponde al artefacto automático `llm-interaction-audit` de la ejecución.
