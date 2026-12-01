---
feature_name: man-57-sddia-contracts-imprenta
created: 2026-12-01
process: feature
branch: feat/man-57-sddia-contracts-imprenta
persist_ref: docs/features/man-57-sddia-contracts-imprenta
tracker_ref: MAN-57
execution_id: bc24ded9-9588-44bc-a57c-d1aa05c62d65
global: APTO
checks:
  AC-1: APTO
  AC-2: APTO
  AC-3: APTO
  AC-4: APTO
  AC-5: APTO
  cargo_test_sddia_io: APTO
  cargo_test_sddia_artifacts: APTO
  verify_contracts_parity: APTO
  gate_evolution: APTO
  verify_tools_index: APTO
  verify_compiled_capsules: APTO
git_changes:
- SddIA/contracts/contracts-contract.md
- SddIA/contracts/sddia.envelope.schema.json
- SddIA/contracts/imprenta.artifact.schema.json
- SddIA/sddia-io/src/lib.rs
- SddIA/tools/sddia-artifacts/src/main.rs
- SddIA/tools/sddia-qa/src/verify_contracts_parity.rs
- SddIA/core/cumulo.paths.json
- SddIA/evolution/ee0912ca-6610-4785-b67d-dfbac3dd47aa.md
- SddIA/evolution/53c7be39-89d5-4c84-9082-c3b4d9e2b1f3.md
validated_base_sha: 585fd3da20ad5f6964b84894f8154fd776f8ba78
validated_head_sha: fdce878eb4208b98369d30a8c27a981b8d839b5e
validated_tree_sha: c0ec02629428ade6e4eeacd4c99130c02fba5c34
diff_digest: sha256:3b663d1f7dee864f16449e7355639db404ec26c3bcbf08da86819f81e19c8eb4
---

# Validacion — man-57-sddia-contracts-imprenta

Veredicto global: **APTO**

## Criterios

| AC | Estado |
|---|---|
| AC-1 | APTO |
| AC-2 | APTO |
| AC-3 | APTO |
| AC-4 | APTO |
| AC-5 | APTO |

## Evidencia

| Comprobacion | Resultado |
|---|---|
| cargo test -p sddia-io | 8 passed |
| cargo test -p sddia-artifacts | 2 passed |
| sddia-qa verify-contracts-parity --json | ok true, checked_schemas 2 |
| sddia-qa gate-evolution --json --range --sync-base | EVOL_OK (ee0912ca y 53c7be39) |
| sddia-qa verify-tools-index | OK |
| sddia-qa verify-compiled-capsules --json | stale_count 0, missing_count 0 |

## Observacion no bloqueante

Los cinco contratos de entidad (process, agents, actions, skills, tools) recibieron punteros input_schema y output_schema por edicion directa tras PROVIDER_TIMEOUT de Tekton, sin pasada de entity-manager. El alcance Ola 0 queda cubierto por los oraculos anteriores. El sellado EDA de esos cinco ficheros queda como friccion documental, no como fallo de los AC K-PATH, K-PARITY, K-REJECT, K-YAML ni K-PTR.