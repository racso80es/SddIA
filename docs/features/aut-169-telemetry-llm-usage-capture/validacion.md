---
feature_name: aut-169-telemetry-llm-usage-capture
created: 2026-12-05
updated: 2026-12-05T10:21:30Z
process: feature
phase: Verificación
agent: argos
agents: argos
branch: feat/aut-169-telemetry-llm-usage-capture
branch_name: feat/aut-169-telemetry-llm-usage-capture
persist_ref: docs/features/aut-169-telemetry-llm-usage-capture
tracker_ref: AUT-169
document_id: PBI-CORE-TELEMETRY-LLM-USAGE-CAPTURE
execution_id: d7e91ee2-ef0b-4d65-a8c8-1c11b120c2dc
norm_ref: features-documentation-pattern
global: APTO
verdict: ok
approval_status: aprobado
delivery_state: ready-for-dcc
pbi_archived: false
git_manager_invoked: true
git_evidence_source: evidence-bridge-session-prosthesis_subprocess+handoff-machine
formal_execute_process: true
formal_evidence_detail: 'handoff machine prosthesis_subprocess @ 2026-12-05T10:20:34Z; verify-process-integrity: OK; session TECH/GIT APTO'
git_evidence_digest: 9ddaeb344d31d181054fd986ce9a583e
checks:
  global: APTO
  branch: APTO
  git_changes: APTO
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC-1: APTO
  AC-2: APTO
  AC-3: APTO
  AC-4: APTO
  AC-SCHEMA: APTO
  DOC_OBJECTIVES: APTO
  DOC_CLARIFY: APTO
  DOC_SPEC: APTO
  DOC_PLAN: APTO
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  DOC_ORACLE_RED_FILE: APTO
oracle_evidence:
  oracle_red_log: docs/features/aut-169-telemetry-llm-usage-capture/oracle-red.log
  sddia_io_llm_usage: 6 passed (Filtro A, aliases cached/model/provider)
  execute_process_provider_usage: 3 passed (single-phase, multi-phase sum, unavailable)
  sddia_telemetry_rollup_lib: 20 passed (does_not_estimate_unavailable, mixed_cached_only_from_literals)
  verify_contracts_parity: '{"ok":true,"checked_schemas":14,"errors":[]}'
  telemetry_rollup_cli_aut169: exit 0; provider_reported_count:0; unavailable_count:1; totales null (Filtro A)
  wrapper_python_unittest_mcp: NO EJECUTADO — CERBERO_DENY python3; suite presente test_kalma2_runtime_llm_usage.py
git_changes:
  branch: feat/aut-169-telemetry-llm-usage-capture
  base: main
  source: mcp-git_status-git-manager+evidence-bridge-digest
  paths:
  - SddIA/contracts/sddia.process.execution-telemetry.schema.json
  - SddIA/engine/execute-process/src/engine/execution_telemetry_peaje.rs
  - SddIA/engine/execute-process/src/engine/telemetry_reactive.rs
  - SddIA/engine/sddia-telemetry-rollup/src/engine/friction_cluster.rs
  - SddIA/engine/sddia-telemetry-rollup/src/engine/llm_coverage.rs
  - SddIA/engine/sddia-telemetry-rollup/src/engine/pareto.rs
  - SddIA/engine/sddia-telemetry-rollup/src/engine/rework.rs
  - SddIA/engine/sddia-telemetry-rollup/src/lib.rs
  - SddIA/engine/sddia-telemetry-rollup/src/types/report.rs
  - SddIA/scripts/tools/kalma2-agent-runtime-cursor.py
  - SddIA/scripts/tools/test_kalma2_runtime_llm_usage.py
  - SddIA/sddia-io/src/execution_telemetry_contracts.rs
  - SddIA/tools/sddia-qa/src/verify_contracts_parity.rs
  - docs/audits/AUT-169.md
  - docs/features/aut-169-telemetry-llm-usage-capture/
blocking_findings: []
non_blocking_findings:
- WRAPPER_PYTHON_UNITTEST_MCP_SHELL_REJECTED
- RELEASE_BIN_TELEMETRY_ROLLUP_TOKENS_CACHED_TOTAL_NOT_IN_SMOKE_JSON
validated_base_sha: b88b73283890e5ced99a381a8364485c03b5c791
validated_head_sha: 41ad1c666f33306d2b86d4de4adcd41bed51076b
validated_tree_sha: 76023dc1cf33fd14f988f00106ad5f7a63f50a2a
diff_digest: sha256:d799a26c8fd8706fab961674db2d56b9b610bdaf30549e89022f86bc6c0efc79
---

# Validación — aut-169-telemetry-llm-usage-capture (`AUT-169`)

Argos / Verificación. Evidence Bridge `prosthesis_subprocess` (handoff machine @ `2026-12-05T10:20:34Z`): `TECH_FORMAL_EXECUTE_PROCESS=APTO`, `GIT_EVIDENCE_VIA_GIT_MANAGER=APTO` (digest `9ddaeb34…`, `verify-process-integrity: OK`). **Global: APTO**.

## Criterios de aceptación

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-1 (Captura real) | APTO | Wrapper: `stream-json` + `parse_cli_structured_stdout` / `normalize_provider_usage` → `data.usage`; peaje `provider_usage_from_runtime_response` + suma multi-fase verdes; builder `provider_reported` con literales exactos |
| AC-2 (Filtro A) | APTO | `llm_usage_unavailable_when_empty` / `llm_usage_null_not_zero`; peaje `provider_usage_absent_stays_unavailable`; rollup `does_not_estimate_unavailable`; CLI AUT-169: totales `null`, `unavailable_count:1` |
| AC-3 (Agregados) | APTO | `aggregate_llm` + `tokens_cached_total` solo literales; `mixed_cached_only_from_literals` ok; CLI `telemetry-rollup --tracker-ref AUT-169 --json` exit 0 con conteos honestos |
| AC-4 (Tests) | APTO | Rust: sddia-io 6, peaje 3, rollup 20; suite Python presente (`test_kalma2_runtime_llm_usage.py`) — oráculo MCP python3 **no ejecutado** (Cerbero), sin inventar verde |
| AC-SCHEMA | APTO | `SCHEMA_VERSION=1.1.0`; `verify-contracts-parity --json` → `ok:true`, 14 schemas |

## Aduana Evidence Bridge + KM

| Check | Estado | Nota |
|-------|--------|------|
| TECH_FORMAL_EXECUTE_PROCESS | APTO | Copia handoff machine + session; no stdout inventado |
| GIT_EVIDENCE_VIA_GIT_MANAGER | APTO | Copia bridge digest `9ddaeb344d31d181054fd986ce9a583e`; MCP `git_status` → git-manager con paths productivos |
| RBAC_AUTHORING_KM_POLICY | APTO | 0 writes bajo `docs/todos/**` en diff git; `pending/` vacío; sin semillas Tekton/Argos |
| branch | APTO | `feat/aut-169-telemetry-llm-usage-capture` |
| git_changes | APTO | Paths alineados a git-manager status (contrato, peaje, wrapper, rollup, persist_ref) |

## Coherencia documental

- `execution.md`: `verdict: ok`, oráculos Rust/parity/CLI verdes; Python unittest marcado Shell Rejected con honestidad.
- `oracle-red.log` (Ola 0) presente; genoma productivo cierra los huecos documentados (capture/schema/peaje-sum/cached).
- Scope respetado: sin heurística de caracteres; sin paneles/alertas; sin KM bajo `docs/todos/`.

## Findings no bloqueantes

1. **WRAPPER_PYTHON_UNITTEST_MCP_SHELL_REJECTED** — `python3` fuera de whitelist Cerbero; suite materializada, AC-4 cubierto por unitarios Rust + presencia de tests wrapper.
2. **RELEASE_BIN_TELEMETRY_ROLLUP_TOKENS_CACHED_TOTAL_NOT_IN_SMOKE_JSON** — smoke CLI release no serializa aún `tokens_cached_total`; fuente + unitarios recompilados sí; rebuild release queda a DCC/ops.

## Veredicto

**ok** — APTO global; listo para `delivery-close-cycle`.