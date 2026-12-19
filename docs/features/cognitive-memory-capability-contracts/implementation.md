---
feature_name: cognitive-memory-capability-contracts
created: "2026-12-19"
updated: "2026-12-19"
process: feature
purpose: Registro de forja — schemas memory.* + fail-closed verify + F5 io_contracts (AUT-299)
branch_name: feat/cognitive-memory-capability-contracts
persist_ref: docs/features/cognitive-memory-capability-contracts
pbi_ref: AUT-299
document_id: PBI-MEM-03
tracker_ref: AUT-299
execution_id: "a7f8c42d-5123-4718-b16a-998aab470279"
phase: Ejecución
agents: tekton
status: implemented
norm_ref: features-documentation-pattern
---

# Implementación — cognitive-memory-capability-contracts (`AUT-299`)

## Alcance materializado

| Artefacto | Acción |
|-----------|--------|
| `SddIA/library/norms/capability-contracts/memory.evolution_store.schema.json` | **Nuevo** — envelope + `namespace`/`trust_tier` MEM-01; `x-sddia` 1.0.0 |
| `…/memory.pref_vector.schema.json` | **Nuevo** — idem |
| `…/memory.thought_graph.schema.json` | **Nuevo** — idem |
| `…/index.md` | Sync 3 filas 1:1 (uuid/version/hash = `x-sddia`) |
| `SddIA/tools/sddia-qa/src/verify_capability_contracts.rs` | Fail-closed: `None => errors.push(… ausente en disco e índice …)` + test tempdir |
| `SddIA/tools/sddia-qa/src/lib.rs` | `pub mod verify_capability_contracts` (vacuna `--lib`) |
| `SddIA/tools/sddia-qa/src/main.rs` | Consume módulo vía `sddia_qa::` |

### Identidad schemas (paridad forja)

| Stem | uuid | hash_signature |
|------|------|----------------|
| `memory.evolution_store` | `63471885-edbf-46f1-bd4a-8383a0e36a0b` | `sha256:e7b4eb77744bb7af43524f908ae6f6ffd3362acb578aaf252dadb1d30192e671` |
| `memory.pref_vector` | `59d98a76-dccc-4bb2-9424-f908ac3e39db` | `sha256:4ed78e0fd87491ca4d20612077699e4c1455b4a7ace26edbae6c31fb44d17b12` |
| `memory.thought_graph` | `f2c8ea75-0c9d-4168-912e-63c4f9c2e6b4` | `sha256:1751289b5fd7d4e726fff0a48529ca5cbc4d78790c0248ed47574c06ac968f54` |

**Nota L-FORGE:** Schemas materializados con hash canónico `contract_hash` validado por `verify-capability-contracts` y paridad `index.md` ↔ `x-sddia`.

## F5

Sin mutar genoma: `provides[].contract` de `lancedb-memory-adapter.md` ya proyecta los tres stems en `io_contracts` (oráculo F5 verde).

## Sin tocar

`capability-taxonomy.md`, `memory.pref_write` / `memory.pref_query`, `ports/cognitive_memory/**`, `docs/todos/`, selector MEM-02, poda MEM-04, subcomando MEM-05.

## Laudos respetados

L-STEMS, L-XSDDIA, L-SEMVER, L-ATOM, L-FAILCLOSED, L-F5, L-LEGACY, L-PORT, L-TAX, L-SCOPE, L-TRACKER, L-NOCMD, L-CAPSULE.

## Evidencia oráculo

`oracle-green.log`, `run-dcc-pre-pr-validation-suite.sh` exit 0; KA-TOR-01 `41/41`.
