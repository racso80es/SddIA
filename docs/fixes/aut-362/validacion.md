---
feature_name: aut-362
created: 2026-12-30
process: bug-fix
branch: fix/aut-362
persist_ref: docs/fixes/aut-362
tracker_ref: AUT-362
pbi_ref: AUT-362
execution_id: a4f4394e-138a-4d8a-ab4b-5f5e34f26740
global: APTO
delivery_state: ready-for-dcc
checks:
  AC-1: APTO
  AC-2: APTO
  AC-3: APTO
  AC-4: APTO
  AC-5: APTO
oracle_evidence:
  AC-1: aut362_antigravity sin herencia ENV_CMD; aut362_cursor hereda ENV_CMD
  AC-2: aut362_execute_cli_propagates_resolved_model env SDDIA_AGENT_RUNTIME_MODEL y payload stdin
  AC-3: aut362_llm_provider alinea usage.provider; fallback adaptador sin usage
  AC-4: agent_runtime tests 54+; aut346 4/4; aut354_ac3_p7_line_budget 1/1
  AC-5: cargo test lib 1416+180; seal 42/42 release+debug; verify-compiled-capsules 42/42 stale 0
non_blocking_findings: []
git_changes:
- SddIA/engine/execute-process/src/engine/agent_runtime.rs
- docs/fixes/aut-362/
validated_base_sha: 4947e579d6f3bf691c0023358a601179a9d9bb4c
validated_head_sha: e34d28ad9b4df2d3bd814befc81e3ea28e27569e
validated_tree_sha: 582a50ec0205c7e980482344137d6343d2727efe
diff_digest: sha256:0eaffd231cbdbead98939a3e19e29305b427aab598562973a1d37b8fb7d47f74
---

# Validación — AUT-362 (BUG-RT-2)

Veredicto global: **APTO**

| AC | Estado |
|----|--------|
| AC-1 | APTO |
| AC-2 | APTO |
| AC-3 | APTO |
| AC-4 | APTO |
| AC-5 | APTO |

Evidencia en `oracle-green.log`. Alineación de `.SddIA/llm-runtime.local.json` / wrapper `agy` 1.6.0 queda pendiente fuera del diff del repo (Rama 2 PPR).