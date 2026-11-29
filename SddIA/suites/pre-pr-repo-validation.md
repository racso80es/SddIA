---
uuid: "a8f3c2e1-9b4d-4a7e-8f1c-6d5e4b3a2910"
name: pre-pr-repo-validation
version: "1.0.0"
contract: suites-contract v1.0.0
context:
- quality-assurance
hash_signature: "sha256:c79c2f725c775522320753abc98eeb303da1977ed20465e65e6723496a45fa88"
execution_strategy: run_all
atomic_nodes: []
---

# pre-pr-repo-validation

## Propósito

Descriptor catalogado de la suite local obligatoria en `delivery-close-cycle` (AUT-130). La ejecución material vive en `SddIA/scripts/qa/run-dcc-pre-pr-validation-suite.sh` (KA-SUITE-1).

## Estrategia

Pasos deterministas del job CI `sddia-index-integrity` (verify-tools-index, verify-process-integrity, verify-compiled-capsules, gate-event-manager-port, gate-eda-unit-no-real-backend, gate-env-dotenv-shell-hazard, test-vault-literal-dotenv-load.sh) más `cargo test -p execute-process --lib delivery_close::`. El paso CI «EventManagerPort contract» (cargo test event_manager / redb) y `cargo test --lib` completo de execute-process quedan fuera del gate DCC (supeditados a entorno CI / ítem AUT-148 por tres fallos --lib ajenos a delivery_close::).