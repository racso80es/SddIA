---
feature_name: aut-332
created: "2026-12-22"
process: bug-fix
branch_name: fix/aut-332
persist_ref: docs/fixes/aut-332
tracker_ref: AUT-332
execution_id: "809f4770-cf34-45c5-b624-fb3f226a2ee3"
agent: tekton
phase: Ejecución
---

# Implementation — AUT-332

## Cambios

### D1–D6 — Resolutor `resolve_seal_capsule_inputs`
- Nuevo módulo `SddIA/engine/execute-process/src/engine/cli_inputs.rs`.
- `--inputs-file <ruta>` lee el fichero con `read_to_string`, strip BOM `U+FEFF` y `serde_json::from_str` (mismo algoritmo que `parse_args`).
- `--inputs '<json>'` parsea el token de argv con `serde_json::from_str` (sin strip BOM de argv).
- Fichero ausente, directorio, I/O o JSON inválido/vacío → `Err` fail-closed.
- Flag presente sin token siguiente → `--inputs requiere valor` / `--inputs-file requiere valor`.
- Ambos flags juntos → `Err` mutuo antes de I/O de sellado.
- Sin `--inputs` ni `--inputs-file` → fallback cápsula `read_capsule_json_from_args(args, true)`.

### D7 — Cableado
- `engine/mod.rs` exporta `pub mod cli_inputs`.
- `main.rs` rama `--seal-capsules` llama `cli_inputs::resolve_seal_capsule_inputs(&args)`; `Err` → stderr y `exit 1`; `Ok` → `capsule_seal::run_cli`.
- `parse_args` de `--process`/`--tool`/`--action` conserva precedencia silenciosa de `--inputs-file`.
- `capsule_seal::run_cli` / inventario / `names` intactos.

### D8 — Vacunas `--lib`
- `aut332_seal_inputs_from_inputs_flag`
- `aut332_seal_inputs_from_inputs_file`
- `aut332_seal_inputs_file_missing_fail_closed`
- `aut332_seal_inputs_file_invalid_json_fail_closed`
- `aut332_seal_inputs_file_unreadable_fail_closed`
- `aut332_seal_inputs_both_flags_rejected`
- `aut332_seal_inputs_flag_requires_value`
- `aut332_seal_inputs_file_strips_utf8_bom` (refuerzo D1)

## Touchpoints

| Archivo | Acción |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/cli_inputs.rs` | Nuevo resolutor + vacunas `aut332_` |
| `SddIA/engine/execute-process/src/engine/mod.rs` | `pub mod cli_inputs` |
| `SddIA/engine/execute-process/src/main.rs` | Rama `--seal-capsules` delega en el helper |
| `docs/fixes/aut-332/oracle-red.log` | Ola 0 |
| `docs/fixes/aut-332/implementation.md` | bitácora |
| `docs/fixes/aut-332/execution.md` | oráculos y veredicto |

## Conservado

- `parse_args` y fallback cápsula si no hay `--inputs*`
- `capsule_seal::run_cli` / `run_batch` / `seal_one`
- vacunas `aut186_*`
- cero `docs/todos/`
- otras ramas tempranas (`--publish-ecst`, query EDA) fuera de alcance
