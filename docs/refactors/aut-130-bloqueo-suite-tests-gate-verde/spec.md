---
feature_name: aut-130-bloqueo-suite-tests-gate-verde
created: "2026-11-29"
process: refactorization
branch_name: refactor/aut-130-bloqueo-suite-tests-gate-verde
persist_ref: docs/refactors/aut-130-bloqueo-suite-tests-gate-verde
tracker_ref: AUT-130
---

# Especificación — AUT-130

- Fase `Gate suite pre-PR` tras sello diff, antes de `Publicación remota`.
- Script canónico: `SddIA/scripts/qa/run-dcc-pre-pr-validation-suite.sh`.
- Bloqueo: `friction_id: F-DCC-PR-BEFORE-SUITE-GREEN`, lifecycle `ReviewCiRed` síncrono.
- Lab: `SDDIA_LAB_SKIP_PRE_PR_SUITE_GATE`, `SDDIA_LAB_FORCE_SUITE_RED`.