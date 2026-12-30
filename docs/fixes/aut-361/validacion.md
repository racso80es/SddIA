---
feature_name: aut-361
created: "2026-12-30"
process: bug-fix
branch: fix/aut-361
persist_ref: docs/fixes/aut-361
tracker_ref: AUT-361
pbi_ref: AUT-361
execution_id: "0602923e-c337-4077-9139-0bbe644cb99f"
global: APTO
delivery_state: ready-for-dcc
checks:
  AC-1: APTO
  AC-2: APTO
  AC-3: APTO
  AC-4: APTO
  AC-5: APTO
oracle_evidence:
  "AC-1": "aut361_run_cli_use_mcp_false_adds_force; -f siempre en cursor-agent"
  "AC-2": "aut361_run_cli_passes_model_flag; --model en argv"
  "AC-3": "resolve_dispatch_model payload primero; sobre data.resolved_model alineado"
  "AC-4": "test_kalma2_runtime_llm_usage D8 + aut361 custom_cli + timeout regresion"
  "AC-5": "45 unittest OK; verify-compiled-capsules 42/42 stale 0; 0 paths Rust/genoma"
non_blocking_findings: []
git_changes:
  - SddIA/scripts/tools/kalma2-agent-runtime-cursor.py
  - SddIA/scripts/tools/test_kalma2_runtime_aut361.py
  - SddIA/scripts/tools/test_kalma2_runtime_llm_usage.py
  - docs/fixes/aut-361/
---

# Validación — AUT-361 (BUG-RT-1)

Veredicto global: **APTO**

| AC | Estado |
|----|--------|
| AC-1 | APTO |
| AC-2 | APTO |
| AC-3 | APTO |
| AC-4 | APTO |
| AC-5 | APTO |

Evidencia en `oracle-green.log`.