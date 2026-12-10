---
feature_name: aut-214-runtime-profile-precedence
created: "2026-12-10"
process: bug-fix
phase: execution
branch_name: fix/aut-214-runtime-profile-precedence
persist_ref: docs/fixes/aut-214-runtime-profile-precedence
document_id: PBI-CORE-RUNTIME-PROFILE-PRECEDENCE
tracker_ref: AUT-214
related:
  - AUT-188
  - AUT-198
  - AUT-204
execution_id: "6c6e23ce-d211-4f92-b74e-7560242fd942"
agent: tekton
---

# Implementation — AUT-214

## Resumen

Resolución de `execute-process` y `sddia-qa` alineada a `compiled_capsules.profiles` (`release` → `debug`). Extirpada preferencia por `mtime` y el hardcode `debug`→`release`. Helper SSOT `resolve_native_bin_by_profiles` **sin** lab-invert.

## Cambios por superficie

### L1 — `resolve_execute_process_elf` (AC-1)

- Loader mínimo `load_execute_process_profiles` lee `native_root`/`profiles` de cumulo (default `["release","debug"]`).
- Itera profiles; primer ELF existente gana.
- Eliminado `elf_mtime` y rama F-DEP-07 por mtime.
- Vacunas T1a–T1c sustituyen `resolve_execute_process_elf_skips_older_debug`.

### L2 — `qa_bin` + `resolve_sddia_qa_bin` (AC-2)

- Ambos delegan en `capsule_paths::resolve_native_bin_by_profiles`.
- Ausencia: path del perfil primario (`primary_native_bin_path`) — no fantasma `debug`.
- `resolve_capsule_native_legacy` conserva lab-invert; sin lab reusa el helper SSOT.

### L3 — Vacunas (AC-3)

| ID | Test | Expectativa |
|----|------|-------------|
| T1a | `resolve_execute_process_elf_prefers_release_over_newer_debug` | `release/execute-process` |
| T1b | `resolve_execute_process_elf_falls_back_to_debug` | `debug/execute-process` |
| T1c | `resolve_execute_process_elf_release_only_or_none` | release / `None` |
| T2a | `qa_bin_prefers_release_over_newer_debug` | `release/sddia-qa` |
| T2b | `qa_bin_falls_back_to_debug` | `debug/sddia-qa` |
| T3a | `resolve_sddia_qa_bin_prefers_release_over_newer_debug` | `Ok(release/…)` |
| T3b | `resolve_sddia_qa_bin_fallback_debug_or_err` | `Ok(debug)` / `Err` |

Oráculo prescrito:

```text
sddia-qa run-cargo-test -- -p sddia-daemon-runtime --lib resolve_execute_process_elf
sddia-qa run-cargo-test -- -p execute-process --lib qa_bin_
sddia-qa run-cargo-test -- -p execute-process --lib resolve_sddia_qa_bin_
```

## Paths

- `SddIA/sddia-daemon-runtime/src/lib.rs`
- `SddIA/engine/execute-process/src/engine/capsule_paths.rs`
- `SddIA/engine/execute-process/src/engine/handlers/system_vitality.rs`
- `SddIA/engine/execute-process/src/engine/phase_capsules.rs`
- `docs/fixes/aut-214-runtime-profile-precedence/{implementation,execution}.md`

## Fuera de alcance (sin tocar)

- `hook_common.sh` / lab-invert de otras cápsulas
- Witness/parity algorithms / `LIVE_ORGANS`
- Genoma / `docs/todos/`
