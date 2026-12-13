---
feature_name: aut-227-friction-code-five-cubets
created: 2026-12-13
process: feature
phase: Verificación
agent: argos
branch: feat/aut-227-friction-code-five-cubets
branch_name: feat/aut-227-friction-code-five-cubets
persist_ref: docs/features/aut-227-friction-code-five-cubets
tracker_provider: linear
tracker_ref: AUT-227
document_id: PBI-CORE-FRICTION-CODE-FIVE-CUBETS
execution_id: b6b0a915-e365-45a7-b408-0f9aefc7285f
global: APTO
verdict: ok
delivery_state: ready-for-dcc
pbi_archived: false
git_manager_invoked: true
phases_closed:
- workspace_init
- stabilization
- design
- execution
- verification
- doc_closure
checks:
  global: APTO
  branch: APTO
  git_changes: APTO
  AC-FRICTION-FIVE: APTO
  AC-SCHEMA: APTO
  AC-TEST: APTO
  KA_TOR_01: APTO
blocking_findings: []
non_blocking_findings: []
validated_base_sha: a90dd5a59036927e02a3fd874aadf9bad81c9ae7
validated_head_sha: 2716e1dabfa9b13addf988400e7e3ed99f557c85
validated_tree_sha: b2c4426eab3fe9941a3e75436b642c078c74ddf4
diff_digest: sha256:e9bda3d186d39a6762555c353583a83ceddd4c68c7f219de60b0968f627deebd
---

# Validación — AUT-227

**Global: APTO**

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-FRICTION-FIVE | APTO | `aut227_five_friction_cubets_and_precedence` (5 cubetas + precedencia) |
| AC-SCHEMA | APTO | `VALIDACION_MD_ABSENT`, `CERBERO_RBAC_DENIED` en schema; `verify-contracts-parity` ok |
| AC-TEST | APTO | `oracle-green.log`: sddia-io 28/0; execute-process 1216/0 |
| KA_TOR_01 | APTO | `verify-compiled-capsules`: 41/41, `stale_count: 0` |