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
created: 2026-12-31
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-364
tracker_ref: AUT-364
pbi_ref: AUT-364
agent: argos
runtime_evidence_source: prosthesis_subprocess
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_digest: 45ccae4830ebac8c9554c7327a7cf5a7
git_manager_invoked: true
blocking_findings: []
non_blocking_findings:
- 'PBI_FILE_NOT_MATERIALIZED: fichero PBI AUT-364 no materializado en piloto; alcance anclado en semilla y objectives.md'
- 'TEKTON_PYTHON_HOST_BYPASS_AND_SUMMARY_LOGS: python3 denegado en MCP run_check (Cerbero); vacunas auditadas línea a línea por Argos'
- 'AC-6: evidencia viva validada sobre EXEC 89589e2a-25d2-413e-b53c-5f64a42aa89e (telemetry-execution, phase_reports.json y telemetry-rollup)'
- 'DOCS_AUDITS_AUT364_PRESENT: docs/audits/AUT-364.md corresponde al artefacto automático llm-interaction-audit'
git_changes:
- SddIA/scripts/tools/kalma2-agent-runtime-cursor.py
- SddIA/scripts/tools/test_kalma2_runtime_aut364.py
- docs/audits/AUT-364.md
- docs/fixes/aut-364/
execution_id: 4cc80df1-7f3f-49a8-ad30-4cb0db11e265
validated_base_sha: aedb73bf487fa5f18b76a3d14218bf8cafe5aec5
validated_head_sha: 14e5f80da202328f7728ed5af8e4faa16a5c2416
validated_tree_sha: 6fc2be9543dbf4e52e78c8115a44b3ba054df2ce
diff_digest: sha256:0af3d568e1705318f171086a078ef7124f29663e908d5772b3a99d24fe2c08e2
---

# Validación — AUT-364 (Argos)

## Dictamen

**global: APTO** / **verdict: ok** — Re-verificación completa sin mutación de producto sobre `fix/aut-364` (`@ c2146947`). El wrapper `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py` captura el literal `model` de `system/init` en `parse_cli_structured_stdout` como fallback cuando `result` omite `model`, preservando la precedencia `result.model > system/init.model`, el literal sin normalizar y el sello L-SEAL (AUT-346) sin tocar crates Rust (`sddia-aduana`, `sddia-io`, `sddia-core`, `sddia-telemetry-rollup`, `execute-process`). La evidencia viva de telemetría de ejecución y rollup confirma que `llm_usage` sella `provider: "cursor"`, `model: "Gemini Neon 300K High"` y puebla `by_provider_model`.

## Aduana Argos — Evidence Bridge y KM

| Check | Estado | Evidencia |
|-------|--------|-----------|
| `TECH_FORMAL_EXECUTE_PROCESS` | APTO | Bloque `Runtime evidence (machine)` en `docs/fixes/aut-364/_agent_handoff.md` (`source: prosthesis_subprocess`, `formal_execute_process: true`, `formal_evidence_detail: "verify-process-integrity: OK"`) y re-ejecución `sddia-qa verify-process-integrity` → `OK`. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | APTO | Bloque `Runtime evidence (machine)` (`git_manager_invoked: true`, `git_evidence_digest: "45ccae4830ebac8c9554c7327a7cf5a7"`) y `git_status` vía MCP `sddia-workspace-server`. |
| `RBAC_AUTHORING_KM_POLICY` | APTO | 0 escrituras bajo `docs/todos/**` según `git_status`. |

## Matriz de Criterios de Aceptación

| AC | Estado | Evidencia auditada |
|----|--------|--------------------|
| AC-1 | APTO | `parse_cli_structured_stdout` captura `init_model` de registros `type == "system"` / `subtype == "init"` y lo asigna como fallback si `result` carece de `model`, propagándose por `normalize_provider_usage` → `seal_verified_llm_attrs` (`provider: "cursor"`, `model` literal). Cubierto por `test_aut364_init_model_sealed_when_result_lacks_model` y `test_aut364_run_agent_phase_emits_sealed_pair_from_init` (rojo en `oracle-red.log`, verde en `oracle-green.log`). |
| AC-2 | APTO | Precedencia `terminal.model` > `init_model` e ignorado de blancos/ausentes verificados en `kalma2-agent-runtime-cursor.py` y en las vacunas `test_aut364_result_model_wins_over_init`, `test_aut364_blank_init_model_is_ignored` y `test_aut364_no_init_keeps_lseal_without_model`. |
| AC-3 | APTO | L-SEAL intacto: `seal_verified_llm_attrs` y `run_agent_phase` sin lectura de `resolved_model` / `resolve_dispatch_model` / `resolve_phase_model` / `llm_provider` (`test_aut364_seal_never_reads_dispatch_model` + variante sin init). Re-verificación independiente por Argos vía MCP `run_check`: `sddia-aduana --lib aut346` (4/4 OK, `aut346_s3_does_not_copy_local_resolved_model` OK) y `execute-process --lib aut346` (4/4 OK). |
| AC-4 | APTO | Regresión Python documentada en `oracle-green.log` (6+10+8+27 = 51 tests OK, sin rutas absolutas) y re-verificación independiente por Argos vía MCP `run_check`: `sddia-telemetry-rollup --lib llm_coverage` (4/4 OK, `aut346_mixed_provider_model_buckets` OK) y `verify-compiled-capsules --json` (`success: true`, `binary_count: 43`, `crate_count: 43`, `stale_count: 0`, `missing_count: 0`). |
| AC-5 | APTO | Radio cerrado verificado por `git_status` y auditoría de rama `fix/aut-364`: sin mutación de producto en esta re-verificación; solo `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py`, `SddIA/scripts/tools/test_kalma2_runtime_aut364.py`, `docs/fixes/aut-364/` y `docs/audits/AUT-364.md` (artefacto `llm-interaction-audit`). 0 B en crates Rust (`sddia-io`, `sddia-core`, `sddia-aduana`, `sddia-telemetry-rollup`, `execute-process`), genoma `SddIA/*` y `docs/todos/`. |
| AC-6 | APTO | Evidencia viva confirmada de extremo a extremo sobre EXEC `89589e2a-25d2-413e-b53c-5f64a42aa89e`: (1) `.SddIA/workspaces/bug-fix/89589e2a-25d2-413e-b53c-5f64a42aa89e/phase_reports.json` fase `verification` (post-fix CLI) emite `runtime_response.data.usage` con `provider: "cursor"`, `model: "Gemini Neon 300K High"`, `input_tokens: 41002`, `output_tokens: 11912`, `cached_tokens: 630206`; (2) `sddia-qa telemetry-execution --json --execution-id 89589e2a-25d2-413e-b53c-5f64a42aa89e` confirma `llm_usage.source: "provider_reported"`, `provider: "cursor"`, `model: "Gemini Neon 300K High"`, `input_tokens: 125982`, `output_tokens: 47501`, `total_tokens: 173483`, `cached_tokens: 2540481`; (3) `sddia-qa telemetry-rollup --tracker-ref AUT-364 --json` confirma el bucket `llm_usage.by_provider_model` poblado para `cursor` / `Gemini Neon 300K High`. |

## Re-verificación independiente (Argos vía MCP `run_check`)

- `SddIA/target/release/sddia-qa run-cargo-test --json -- -p sddia-aduana --lib aut346` → `exit_code: 0`, 4 passed (`aut346_s1`..`aut346_s4`).
- `SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut346` → `exit_code: 0`, 4 passed (`aut346_s1`..`aut346_s4`).
- `SddIA/target/release/sddia-qa run-cargo-test --json -- -p sddia-telemetry-rollup --lib llm_coverage` → `exit_code: 0`, 4 passed (`aut346_mixed_provider_model_buckets` ok).
- `SddIA/target/release/sddia-qa verify-compiled-capsules --json` → `success: true`, 43/43, `stale_count: 0`, `missing_count: 0`.
- `SddIA/target/release/sddia-qa verify-process-integrity` → `verify-process-integrity: OK`.
- `SddIA/target/release/sddia-qa telemetry-execution --json --execution-id 89589e2a-25d2-413e-b53c-5f64a42aa89e` → `llm_usage.source: "provider_reported"`, `provider: "cursor"`, `model: "Gemini Neon 300K High"`.
- `SddIA/target/release/sddia-qa telemetry-rollup --tracker-ref AUT-364 --json` → `by_provider_model` poblado (`provider: "cursor"`, `model: "Gemini Neon 300K High"`, `provider_reported_count: 1`).

## Auditoría documental bajo `docs/fixes/aut-364/`

- `plan.md`: sin fases abiertas ni bloqueos.
- `execution.md`: `verdict: ok`, libre de `DOC_CLOSURE_LITERALS`.
- `oracle-green.log`: sin rutas absolutas de host.

## Hallazgos no bloqueantes

- `PBI_FILE_NOT_MATERIALIZED`: el fichero PBI `AUT-364` no existe en el piloto; el alcance quedó anclado en la semilla y `objectives.md`.
- `TEKTON_PYTHON_HOST_BYPASS_AND_SUMMARY_LOGS`: `python3` está denegado en MCP `run_check` (Cerbero), por lo que Tekton ejecutó las pruebas Python en host y volcó un resumen en `oracle-red.log`/`oracle-green.log`; el código del wrapper y de las 6 vacunas fue auditado línea por línea por Argos vía MCP `fs_read`.
- `AC-6`: la evidencia viva de sello post-fix se auditó sobre el EXEC `89589e2a-25d2-413e-b53c-5f64a42aa89e` (`phase_reports.json`, `telemetry-execution` y `telemetry-rollup`), donde la fase `verification` se ejecutó ya con el wrapper mutado.
- `DOCS_AUDITS_AUT364_PRESENT`: `docs/audits/AUT-364.md` corresponde al artefacto automático `llm-interaction-audit` de la ejecución.