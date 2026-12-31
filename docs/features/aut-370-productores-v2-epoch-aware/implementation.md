---
feature_name: aut-370-productores-v2-epoch-aware
process: feature
pbi_ref: AUT-370
updated: "2026-12-31"
---

# Implementation — AUT-370

## cycle_schema (DD-OPTIN)

- `execute-process` lee `inputs.cycle_schema` de forma ad hoc en `workspace_init` (sin mutar `feature.md`).
- Precedencia implementada en `sw_cycle_persist::ops::resolve_genesis_schema_from`: input `v1|v2` → `SDDIA_CYCLE_PERSIST_V2` → default `V1`.

## Barrera P7 (walkdir_rs)

| Fichero | LOC base | LOC post | Δ |
|---------|----------:|---------:|--:|
| `Cargo.toml` | 41 | 41 | 0 |
| `cycle_persist/mod.rs` | 34 | 34 | 0 |
| `workspace_init.rs` | 2727 | 2729 | +2 |
| `ppr_review_verdict.rs` | 235 | 241 | +6 |
| `lifecycle_phase_action.rs` | 829 | 837 | +8 |
| `phase_capsules.rs` | 4227 | 4231 | +4 |
| **Subtotal EP** | **108965** | **108985** | **+20** |

- `aut354_ac3_p7_line_budget`: APTO (`108991` LOC contadas en ámbito, techo `109000`).
- `SddIA/sddia-io/src/imprenta.rs`: `5912` B sin cambios.

## Comandos de verificación (evidencia en `oracle-green.log`)

- `cargo test -p sw-cycle-persist --lib` / `-p execute-process --test aut370_epoch_producers` con `RUSTFLAGS="-Dwarnings"`.
- `sddia-qa verify-contracts-parity --json` → `ok: true`, `0` findings.
- `sddia-qa verify-compiled-capsules --json` → invariante `binary_count == crate_count`, `stale_count: 0`.