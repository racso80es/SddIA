---
feature_name: man-59-capsule-json-io-v2-defaults
process: refactorization
branch: refactor/man-59-capsule-json-io-v2-defaults
tracker_ref: MAN-59
global: APTO
created: "2026-12-01"
checks:
  - id: AC-1
    name: K-IO homologación execute-process / sddia-io
    result: APTO
  - id: AC-2
    name: K-DEF defaults deterministas
    result: APTO
  - id: AC-3
    name: K-PAGE list_issues first ≤ 20
    result: APTO
  - id: AC-4
    name: K-SEAL diff acotado
    result: APTO
  - id: AC-5
    name: K-DOC artefactos persist_ref
    result: APTO
  - id: F3_TECH_GATE
    name: verify-compiled-capsules stale_count
    result: APTO
---

# Validación — MAN-59

Argos/Tekton: criterios de aceptación MAN-59 materializados en código y tests unitarios de alcance. Branch `refactor/man-59-capsule-json-io-v2-defaults`.