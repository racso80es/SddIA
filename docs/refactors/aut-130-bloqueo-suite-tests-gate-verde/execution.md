---
feature_name: aut-130-bloqueo-suite-tests-gate-verde
created: "2026-11-29"
process: refactorization
branch_name: refactor/aut-130-bloqueo-suite-tests-gate-verde
persist_ref: docs/refactors/aut-130-bloqueo-suite-tests-gate-verde
tracker_ref: AUT-130
execution_id: "a40e6147-f3df-4b27-81f5-b0200f497462"
---

# Ejecución

1. `refactorization` init (`execution_id` `a40e6147-f3df-4b27-81f5-b0200f497462`).
2. `cargo test -p execute-process --lib pre_pr_suite sync_dcc_process_hash_signature`.
3. `cargo build -p execute-process --release`.
4. `bash SddIA/scripts/qa/run-dcc-pre-pr-validation-suite.sh` (KA-SUITE-1 ampliado a gates sddia-index-integrity deterministas; `--lib` completo diferido AUT-148).
5. Saneamiento DA-2: revert `.SddIA/{lab-linear-store,observability/map-snapshot,state/dlq-kaizen-alerts}.json` desde `origin/main`; commit `skill:git-manager`; re-DCC.