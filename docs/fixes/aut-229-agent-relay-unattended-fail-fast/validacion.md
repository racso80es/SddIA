---
global: APTO
verdict: ok
checks:
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC1_RELAY_AGENT_RUNTIME_PATH: APTO
  AC2_FAIL_FAST_WITHOUT_COMMAND: APTO
  AC3_EXECUTE_PROCESS_LIB_TESTS: APTO
  AC4_KA_TOR_01: APTO
branch: fix/aut-229-agent-relay-unattended-fail-fast
branch_name: fix/aut-229-agent-relay-unattended-fail-fast
feature_name: aut-229-agent-relay-unattended-fail-fast
created: 2026-12-13
process: bug-fix
phase: verification
persist_ref: docs/fixes/aut-229-agent-relay-unattended-fail-fast
tracker_ref: AUT-229
document_id: PBI-FIX-RELAY-DIAGNOSTIC-UNATTENDED
execution_id: a9b02752-8ec1-414f-a184-535051e32a73
agent: argos
formal_evidence_detail: verify-process-integrity: OK
git_evidence_source: prosthesis_subprocess
blocking_findings: []
diff_digest: "sha256:28daabd01f80c5ae0ff6066559460bddc454618cff08e241ac807d4a8f548f7f"
validated_tree_sha: "2842fd105492df3ca5f8eddb05c1166bf7e697b5"
validated_head_sha: "2e2ee1919014f01a108aacdc7572600a63fd9b04"
validated_base_sha: "8bcc60935d8baf0134fcb02f100e8e9dc363ca98"
---

# Validación — AUT-229 (Argos)

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **ok** (`APTO`) |
| branch_name | `fix/aut-229-agent-relay-unattended-fail-fast` |
| execution_id | `a9b02752-8ec1-414f-a184-535051e32a73` |

**Síntesis:** `is_configured_for` habilita relevo IDE; `invoke_agent_phase` reporta `handler: agent-runtime`, nota de relevo y `llm_provider` real. `fail_fast` sin comando falla cerrado con `ERR_PROVIDER_UNATTENDED_UNSUPPORTED`.

## checks

| ID | Resultado | Evidencia |
|----|-----------|-----------|
| AC-1 | **APTO** | Resume relay: `handler=agent-runtime`, `llm_provider=antigravity`, nota relevo IDE |
| AC-2 | **APTO** | Test `fail_fast_without_command_fails_closed_not_simulated` |
| AC-3 | **APTO** | `cargo test -p execute-process --lib` — 1219 passed |
| AC-4 | **APTO** | `verify-compiled-capsules --json` — 41/41, `stale_count: 0` |