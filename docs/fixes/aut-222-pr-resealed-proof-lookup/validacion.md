---
global: APTO
verdict: ok
checks:
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC1_EMIT_RESEALED_TEST: APTO
  AC2_AUT218_TRACKER_REF: APTO
  AC3_KA_TOR_01: APTO
branch: fix/aut-222-pr-resealed-proof-lookup
branch_name: fix/aut-222-pr-resealed-proof-lookup
feature_name: aut-222-pr-resealed-proof-lookup
created: 2026-12-12
process: bug-fix
phase: verification
persist_ref: docs/fixes/aut-222-pr-resealed-proof-lookup
tracker_ref: AUT-222
document_id: PBI-FIX-PR-RESEALED-PROOF-LOOKUP
execution_id: "8423ed3f-3a34-46a5-9e66-4893162fbfcf"
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_source: prosthesis_subprocess
blocking_findings: []
validated_base_sha: 2fcfd2ffc9d17125098ada9751fdbcfb1a70bb16
validated_head_sha: 4ea5aac1b7961058ce2e0fafa6e2088d79e4075a
validated_tree_sha: 2bfe2545ea674b73c32361dc0a693551fac1f5dd
diff_digest: sha256:03311cb40f1689664f6472ae950a04a881ad084597ce0737c8fd388026bd2c99
---

# Validación — AUT-222 (Argos / Verificación)

## global

**APTO** (`ok`) — Proof `pr-presented` por rama sin `tracker_ref`; test `emit_resealed_links_presented_event_id` verde; KA-TOR-01 `41/41`, `stale_count: 0`.

## checks

| ID | Resultado | Evidencia |
|----|-----------|-----------|
| AC-1 | **APTO** | `cargo test -p execute-process --lib emit_resealed_links_presented_event_id` |
| AC-2 | **APTO** | `emit_pr_presented` con `tracker_ref` explícito sin cambio de semántica AUT-218 |
| AC-3 | **APTO** | `verify-compiled-capsules --json` — `success: true`, `41/41` |