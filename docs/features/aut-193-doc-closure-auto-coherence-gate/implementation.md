---
feature_name: aut-193-doc-closure-auto-coherence-gate
created: "2026-12-12"
process: feature
branch_name: feat/aut-193-doc-closure-auto-coherence-gate
persist_ref: docs/features/aut-193-doc-closure-auto-coherence-gate
tracker_ref: AUT-193
execution_id: "783213a2-a7f9-4655-bd84-4e39f04b5e20"
agent: tekton
---

# Implementación — AUT-193

- `validate_doc_closure_coherence`: structural fail-closed sin exigir `APTO`; con `APTO` y artefactos forja, delega en `validate_apto_coherence` (incluye structural + C2–C5).
- Duplicados YAML top-level (semántica AUT-184), C3 fases abiertas, literales AUT-166 + `PARCIAL` en cuerpo `execution.md`.
- `capsule_feature_pbi_archive` aborta con `CoherenceFault::to_error_string()` antes de leer `validacion.md`.