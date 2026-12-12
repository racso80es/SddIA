---
feature_name: aut-225-friction-prefix-telemetry
created: "2026-12-12"
process: feature
branch_name: feat/aut-225-friction-prefix-telemetry
persist_ref: docs/features/aut-225-friction-prefix-telemetry
document_id: PBI-CORE-FRICTION-PREFIX-TELEMETRY
tracker_ref: AUT-225
execution_id: "083b95e8-e467-4fb3-bb4b-03cadf3121d6"
agent: dedalo
---

# Spec — AUT-225

## Mapeo prefijo → `FrictionCodeDto`

| Prefijo `raw_code` | DTO |
|--------------------|-----|
| `validacion parse:` | `YamlFrontmatterInvalid` |
| `global APTO con fases abiertas:` | `AptoCoherenceOpenPhases` |
| `árbol no cerrado:` | `DirtyWorktreeUnclosed` |
| `review_verdict_contract_invalid` | `ReviewVerdictContractInvalid` |

Schema `sddia.process.execution-telemetry.schema.json`: añadir `DIRTY_WORKTREE_UNCLOSED`, `REVIEW_VERDICT_CONTRACT_INVALID`.

## Oráculos

- `cargo test -p sddia-io aut225`
- `cargo test -p sddia-telemetry-rollup aut225`
- `verify-compiled-capsules` tras rebuild `-p` stale
- AUT-223: `verify-capability-contracts` 18/18 + `all_repo_capability_contracts_carry_valid_identity`