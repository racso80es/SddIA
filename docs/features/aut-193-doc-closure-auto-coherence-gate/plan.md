---
feature_name: aut-193-doc-closure-auto-coherence-gate
created: "2026-12-12"
process: feature
branch_name: feat/aut-193-doc-closure-auto-coherence-gate
persist_ref: docs/features/aut-193-doc-closure-auto-coherence-gate
document_id: PBI-CORE-DOC-CLOSURE-AUTO-COHERENCE-GATE
tracker_ref: AUT-193
execution_id: "783213a2-a7f9-4655-bd84-4e39f04b5e20"
agent: dedalo
phases:
  - id: workspace_init
    status: done
  - id: stabilization
    status: done
  - id: design
    status: done
  - id: execution
    status: done
  - id: verification
    status: done
  - id: doc_closure
    status: done
  - id: delivery_close
    status: done
---

# Plan — AUT-193

| Tarea | Entregable |
|-------|------------|
| T1 | `validate_doc_closure_coherence` + structural collectors |
| T2 | Hook en `capsule_feature_pbi_archive` |
| T3 | Tests `aut193_*` `--lib` + release `execute-process` / `sddia-qa` |