---
process: bug-fix
tracker_ref: AUT-367
execution_id: "167054cd-255e-45f7-8616-1685f1b130e3"
branch_name: fix/aut-367
---

# Implementación — AUT-367

## Cambios de producto

1. **`relative_anchor.rs`** (nuevo): `normalize_relative_file_anchor` — fuente única para anclas `docs/` | `SddIA/` | `.SddIA/` (D1/D2); vacunas `aut367_anchor_*`.
2. **`engine/mod.rs`**: `pub mod relative_anchor;`.
3. **`bounded_agent_memory.rs`** (D3/D4): semilla ampliada (`description`, `pbi_body`, compuesta `pbi_ref|tracker_ref` + `feature_name` + `persist_ref`); `resolve_source_uri` inserta `identity` normalizada entre `source_uri` explícito y `store_key`; vacunas `aut367_seed_*`, `aut367_source_uri_*`, E2E AC-6.
4. **`memory_atom_project.rs`** (D5/D6): snapshot y `collect_relative_files_from_value` vía normalizador; `project_passive_coactivation` emite `source_uri` para `kind=file` y salta identities no rescatables; eliminado `path_token_is_relative`; vacunas snapshot/coactivation.

## Invariantes respetados

- Sin cambios en `sddia-telemetry-rollup`, DTOs ni contrato de memoria.
- Sin rewrite de `.SddIA/telemetry/` ni `.SddIA/vector_store/`.

## Pendiente fuera de este diff

- Rebuild `execute-process` / `sddia-qa` release+debug para cerrar `stale_count` en KA-TOR-01.
- Ajuste de presupuesto `aut354_ac3_p7_line_budget` si la política Ola 0 debe absorber el delta de LOC (~+200 líneas netas en execute-process).
