---
feature_name: aut-183-sddia-run-accept-pr-enoent
created: "2026-12-06"
process: bug-fix
phase: design
branch_name: fix/aut-183-sddia-run-accept-pr-enoent
persist_ref: docs/fixes/aut-183-sddia-run-accept-pr-enoent
document_id: PBI-CORE-SDDIA-RUN-ACCEPT-PR-ENOENT
tracker_ref: AUT-183
execution_id: "1f1aec78-2295-40e3-9ebe-26dd491cb71d"
phases:
  - id: H1
    name: Discard pin + preferencia release CLI (AC-1)
    status: done
  - id: H2
    name: map_err con path inputs-file (diagnóstico)
    status: done
  - id: H3
    name: Vacuna Rust + shell T1–T4 (AC-2)
    status: done
  - id: H4
    name: Higiene cargo / KA-TOR-01 / DA-2 (AC-3)
    status: done
---

# Plan — AUT-183

Blueprint Tekton. Orden: **H1 → H2 → H3 → H4** (H2 puede solaparse tras H1; H3 valida H1/H2).

## H1 — Lanzador canónico (AC-1)

- En `sddia-run.sh`: llamar `_sddia_discard_foreign_orchestrator_pin "$REPO_ROOT"` antes de `_sddia_resolve_orchestrator`.
- En `sddia_shell_lib.sh`: con gate stale inactivo y ambos ELF nativos presentes → elegir **release**; con allow-stale activo → conservar F-DEP-07 (mtime).
- Opcional: `cd "$REPO_ROOT"` antes del `exec`.
- No tocar genoma `accept-pr`.

## H2 — Errores con path

- `main.rs`: `--inputs-file` → `map_err` con path.
- Opcional: `paths.rs` lectura `cumulo.paths.json` con path en el mensaje.
- Sin cambio de semántica de éxito.

## H3 — Vacunas T1–T4 (AC-2)

- Oráculo **gobiernado Cerbero/MCP** (sin `bash` crudo desde MCP): `sddia-qa run-cargo-test -- -p execute-process --lib sddia_run_wrapper` — módulo `engine/sddia_run_wrapper_tests.rs` (`#[cfg(test)]`) con `std::process::Command::new("bash")` en `tempfile::TempDir` hermético (T1 pin foráneo + `pin_dir` inexistente; T2 release bajo gate stale inactivo; T3 debug bajo `SDDIA_ALLOW_STALE_RUNTIME=1`; T4 `accept-pr` + `{}` en `/tmp` → `INPUT_VALIDATION` / `source_branch`, sin `os error 2`; también invoca `SddIA/scripts/qa/test-sddia-run-orchestrator-resolve.sh`).
- Vacuna shell complementaria: `SddIA/scripts/qa/test-sddia-run-orchestrator-resolve.sh` (host / invocada desde tests Rust).
- Rojo-primero; citar oráculos en `execution.md` / `validacion.md`.

## H4 — Higiene (AC-3)

- `sddia-qa run-cargo-test -- -p execute-process --lib sddia_run_wrapper` y `-- -p execute-process --lib paths` (**0** fallos).
- `cargo test -p execute-process --lib` (módulos tocados + suite razonable donde el peaje lo exija).
- Smoke H3 verde (vía oráculo Rust o script QA).
- KA-TOR-01: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`.
- 0 DA-2 en `origin/main...HEAD`.
- Cierre documental en fases posteriores (`implementation.md`, `execution.md`, `validacion.md`).

## No hacer

- Reescribir handlers `accept-pr`.
- Forzar F-DEP-07 en todos los callers Rust en este ciclo salvo evidencia.
- Escribir `docs/todos/` desde Tekton/Argos.
- Reescribir `_agent_handoff.md` entero.
- Inventar APTO/paridad sin evidencia física.
