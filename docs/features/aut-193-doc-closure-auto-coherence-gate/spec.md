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
---

# Spec — AUT-193

## Touchpoints

| Área | Cambio |
|------|--------|
| `apto_coherence.rs` | `validate_doc_closure_coherence`, checks estructurales YAML dup / fases / literales; APTO incluye structural en `validate_apto_coherence` |
| `phase_capsules.rs` | `capsule_feature_pbi_archive` invoca gate antes de archivado |

## Contratos

- Fricciones: `apto_coherence_yaml_duplicate`, `apto_coherence_open_phases`, `apto_coherence_execution_blocked`
- Sin `System_Fracture_Detected` por rechazo documental