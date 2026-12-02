---
feature_name: man-59-capsule-json-io-v2-defaults
process: refactorization
branch: refactor/man-59-capsule-json-io-v2-defaults
tracker_ref: MAN-59
global: APTO
created: 2026-12-01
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
validated_base_sha: 044adae6243723b073907b3b17decddcee0b7abd
validated_head_sha: 946c17dbbea729ad9d0c15870ffe1fa5cfc3eb0a
validated_tree_sha: 94ea72f46f6d0ff299f9e29d22de6311f1794ba7
diff_digest: sha256:9139a3e43cc845c1e9633a89e18c5f18163e37e77783e1bdfd0328c20b7f05c8
---

# Validación — MAN-59

Argos/Tekton: criterios de aceptación MAN-59 materializados en código y tests unitarios de alcance. Branch `refactor/man-59-capsule-json-io-v2-defaults`.