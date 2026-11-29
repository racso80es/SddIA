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

`verify-tools-index`, `verify-process-integrity` (sddia-qa) y `cargo test -p execute-process --lib delivery_close::`; paridad declarada con job `sddia-index-integrity` del workflow `sddia-index-qa.yml`.