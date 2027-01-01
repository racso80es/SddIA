---
feature_name: aut-382
process: bug-fix
phase: execution
agent: tekton
execution_id: "698fbe99-6043-4ead-b7c6-b9c57688bce0"
persist_ref: docs/fixes/aut-382
pbi_ref: AUT-382
branch_name: fix/aut-382-close-objectives-on-validacion-apto
---

# Implementation — AUT-382

## Cambio funcional

DEUDA V2 #3: al materializar `validacion` en expediente V2 con `global=apto`, `sw-cycle-persist` cierra criterios `AC-*` en `objectives.json` vía `close_objectives_criteria_from_validacion` (idempotente; `no_apto` → `Ok(0)` sin mutar).

## Diseño

- **`ops/objectives_close.rs`** (nuevo): helper `close_objectives_criteria_from_validacion` con guard `GlobalVerdictV2::Apto`, matching por check `is_closed()`, `patch_state` sin reescribir narrativa.
- **`ops/mod.rs`**: reexport del helper desde `objectives_close`; retirado de `agent_writers`.
- **`ops/agent_writers.rs`**: tras `write_pair` en rama `validacion` V2, invoca close y propaga `Err`.
- **`ops/epoch_io.rs`**: tras `write_validacion_v2` / `write_pair`, invoca close (PPR / `bug-fix`).
- Tests `aut382_*` en módulo `aut382_tests` de `objectives_close.rs`.

## Superficies tocadas

| Ruta |
|------|
| `SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/objectives_close.rs` |
| `SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/mod.rs` |
| `SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/agent_writers.rs` |
| `SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/epoch_io.rs` |

## Fuera de alcance (cumplido)

Sin cambios en `execute-process` handlers, `sddia-core`, `sddia-io`, `write_pair` genérico, ni cierre manual de este expediente.

