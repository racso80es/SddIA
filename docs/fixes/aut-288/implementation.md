---
feature_name: aut-288
created: "2026-12-19"
process: bug-fix
branch_name: fix/aut-288
persist_ref: docs/fixes/aut-288
pbi_ref: AUT-288
tracker_ref: AUT-288
execution_id: "07b64e95-43b2-44d9-ac6b-9c284e5795d2"
---

# Implementación — AUT-288

## L1 — `fm_io_contracts` proyecta `provides[].contract`

- Conserva el escaneo de `io_contracts:` (`- token`).
- Añade modo `provides:`: recoge `contract: <token>` (también `- contract:`).
- Unión con `sort` + `dedup`; filtro `is_relative_token` (DA-2).
- Sin mutar `sddia-io` / `sddia-core`; sin proyectar `requires_capability`.

## L2 — Meta-inputs en `bug-fix.md`

Declarados tras `branch_name`:

| Clave | Summary |
|-------|---------|
| `tracker_ref` | Referencia opaca tracker (Linear/file); opcional |
| `project_slug` | Slug proyecto (Workspace 1×N); opcional |
| `resume` | Reanudar desde registro activo; opcional |

- `version` permanece `1.4.4` (norma local no exige bump menor solo por inputs opcionales).
- `recalc-process-hash-signatures --write --files bug-fix` → `no changes` (hash no invalida por ampliación de inputs opcionales en este proceso).

## L3 — `DEFAULTABLE` companion

En `resolver.rs`: `tracker_ref`, `project_slug`, `resume` → opcionales ante `INPUT_VALIDATION`.

## L4 — Vacunas

| ID | Test | Oráculo |
|----|------|---------|
| O-1 | `aut288_fm_io_contracts_from_provides_only` | solo-provides → `demo.contract` |
| O-2 | `aut288_fm_io_contracts_union_sorted_dedup` | unión sorted/dedup `{a,b}` |
| O-3 | `aut288_fm_io_contracts_empty_without_either` | `[]` |
| O-4 | `aut288_processes_bug_fix_meta_inputs` | inputs manifiesto incluyen las 3 claves |
| O-5 | `aut288_collect_manifest_projects_provides_contract` | proyección + DA-2 + schema 1.0.0 |
| O-7 | `aut288_bug_fix_meta_inputs_are_defaultable` | validate OK sin meta-keys |

## Touchpoints

| Superficie | Cambio |
|------------|--------|
| `SddIA/tools/sddia-qa/src/capabilities_manifest.rs` | L1 + L4 |
| `SddIA/library/codexes/codex-software-engineering/process/bug-fix.md` | L2 |
| `SddIA/engine/execute-process/src/core/resolver.rs` | L3 + O-7 |
| `sddia-io` / `sddia-core` | **No tocados** |
