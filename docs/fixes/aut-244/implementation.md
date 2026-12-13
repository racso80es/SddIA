---
feature_name: aut-244
created: "2026-12-13"
process: bug-fix
branch_name: fix/aut-244
persist_ref: docs/fixes/aut-244
tracker_ref: AUT-244
execution_id: "31276c41-367b-4ada-ae04-bcd1ee378b01"
---

# Implementation — AUT-244

## Cambios

| Área | Detalle |
|------|---------|
| `gate_evolution.rs` | `build_registry_branch_range` (diff tab-separado, rev `HEAD`); `build_registry` `pub(crate)` |
| `evolution_write.rs` | Registry acotado al rango; `material_paths_in_range` + `material_already_covered` (delta); short-circuit `idempotent` |
| `sddia-evolution-register` | `material_fully_registered(..., delta_only)` — solo registros `in_diff` |
| `phase_capsules.rs` | Sin cambio de contrato; test `t_aut244_consecutive_evolution_write_single_commit` |

## AC

- AC-1: segundo `evolution-write`/cápsula → `idempotent: true`, `wrote: false`.
- AC-2: material nuevo sin registro en diff → sigue `alta` + gate fail-closed.
- AC-3: tests `material_fully_registered_*`, `t_aut244_*`, `aut244_second_*`.