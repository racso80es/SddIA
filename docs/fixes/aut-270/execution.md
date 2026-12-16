---
feature_name: aut-270
created: "2026-12-16"
process: bug-fix
phase: execution
branch_name: fix/aut-270
persist_ref: docs/fixes/aut-270
tracker_ref: AUT-270
agent: tekton
verdict: ok
status: forge-complete
execution_id: "1495d4cb-c987-4c7a-a3f5-e9f30d6693d7"
phases_closed:
  - id: H1
    name: Relativizar rollup_path
    status: done
  - id: H2
    name: Tests DA-2
    status: done
  - id: H3
    name: Release selectivo y sellado
    status: done
---

# Execution — AUT-270

## H1 done

`rollup_path` del modo diario y de session-close sale de `rollup_path_for_json` (`path_for_json`). La lectura del fichero diario sigue usando el `PathBuf` interno. Antes de stdout, `relativize_rollup_path_fields` reescribe claves homónimas anidadas.

## H2 done

Tests `aut270_host_absolute_forms_rejected`, `aut270_absolute_under_repo_is_relative_and_filename_within_budget`, `aut270_outside_repo_and_windows_drive_are_dropped`, `aut270_nested_rollup_path_under_repo_is_rewritten`.

## H3 done

## Oráculos

| Oráculo | Resultado |
|---------|-----------|
| `RUSTFLAGS=-D warnings CARGO_TARGET_DIR=SddIA/target cargo build --manifest-path SddIA/Cargo.toml --release -p sddia-qa` | ok (segunda pasada tras limpiar literales de host en tests, 12.82s) |
| `execute-process --seal-capsules` names `sddia-qa` write_genome false write_witness true | ok — count_ok 1, count_err 0, source_sha256 `sha256:f679d8d3d2d43878c60f68d846ca002e33b38c0cbd63a9f1be8160540047e339` |
| `cargo test --manifest-path SddIA/Cargo.toml -p sddia-qa --lib` | ok — 45 passed, 0 failed, 0 ignored |
| `cargo test --manifest-path SddIA/Cargo.toml -p execute-process --lib` | ok — 1256 passed, 0 failed, 1 ignored (33.78s; fuente de execute-process sin cambios posteriores) |
| `sddia-qa verify-compiled-capsules --json` | ok — binary_count 41, crate_count 41, stale_count 0, missing_count 0, success true |
