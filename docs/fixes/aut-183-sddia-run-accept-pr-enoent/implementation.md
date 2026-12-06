---
feature_name: aut-183-sddia-run-accept-pr-enoent
created: "2026-12-06"
process: bug-fix
phase: execution
branch_name: fix/aut-183-sddia-run-accept-pr-enoent
persist_ref: docs/fixes/aut-183-sddia-run-accept-pr-enoent
document_id: PBI-CORE-SDDIA-RUN-ACCEPT-PR-ENOENT
tracker_ref: AUT-183
execution_id: "1f1aec78-2295-40e3-9ebe-26dd491cb71d"
agent: tekton
---

# Implementation — AUT-183

## Resumen

Restaura el lanzador canónico `./sddia-run.sh` para `--process` con gate stale inactivo: descarta pin foráneo (F-DEP-09), prefiere `release` cuando ambos ELF existen (D2), tipifica errores de `--inputs-file` / `cumulo.paths.json`, y deja vacuna shell T1–T4 bajo `SddIA/scripts/qa/`.

## Cambios por superficie

### H1 — Lanzador canónico (AC-1)

**`sddia-run.sh`:**
- `_sddia_discard_foreign_orchestrator_pin "$REPO_ROOT"` antes de `_sddia_resolve_orchestrator`.
- `cd "$REPO_ROOT"` antes del `exec` (paridad opcional D5).

**`SddIA/scripts/common/sddia_shell_lib.sh` (`_sddia_resolve_orchestrator`):**
- Si ambos `debug`/`release` son ELF nativos y `SDDIA_ALLOW_STALE_RUNTIME` ∉ `{1,true,yes,on}` → **release**.
- Si allow-stale activo → conserva F-DEP-07 (mtime debug si estrictamente mayor).

**No-regresión lab:** quien dependía de debug-más-nuevo vía wrapper sin allow-stale debe exportar `SDDIA_ALLOW_STALE_RUNTIME=1` o pin local **dentro** del repo.

### H2 — Errores con path (diagnóstico)

- `main.rs`: `fs::read_to_string(&path).map_err(|e| format!("--inputs-file {path}: {e}"))`.
- `paths.rs`: lectura `cumulo.paths.json` con `{cfg_path}: {e}`.
- Semántica de éxito/fallo intacta.

### H3 — Vacuna T1–T4 (AC-2)

Nuevo `SddIA/scripts/qa/test-sddia-run-orchestrator-resolve.sh`:

| ID | Caso |
|----|------|
| T1 | Pin foráneo descartado; resolve bajo repo sintético |
| T2 | `SDDIA_ALLOW_STALE_RUNTIME=0` + debug mtime mayor → release |
| T3 | `SDDIA_ALLOW_STALE_RUNTIME=1` + debug mtime mayor → debug |
| T4 | `./sddia-run.sh --process __aut183_probe_missing__ --inputs-file /tmp/…` sin `os error 2` opaco |

**Nota de ejecución:** Cerbero/`run_check` no admite `bash` ni scripts QA como executable; el script queda materializado para host/CI. Ver `execution.md`.

### H4 — Higiene (AC-3)

- Suite `-p execute-process --lib` vía `sddia-qa run-cargo-test` (filtro `paths` 15/15; suite 1077 passed / 1 fail e2e Linear ajeno).
- KA-TOR-01: `success: true`, `binary_count == crate_count == 41`, `stale_count: 0`, `missing_count: 0`.
- DA-2: 0 mutaciones de genoma/`docs/todos/**` en superficies del fix; `gate-allowlist-ratchet --json` → `ok: true`, `violations: []`.

## Paths relativos al piloto (PersistKind::Fix)

- `docs/fixes/aut-183-sddia-run-accept-pr-enoent/implementation.md`
- `docs/fixes/aut-183-sddia-run-accept-pr-enoent/execution.md`
- `sddia-run.sh`
- `SddIA/scripts/common/sddia_shell_lib.sh`
- `SddIA/engine/execute-process/src/main.rs`
- `SddIA/engine/execute-process/src/core/paths.rs`
- `SddIA/scripts/qa/test-sddia-run-orchestrator-resolve.sh`

## Fuera de alcance (sin tocar)

- Genoma / handlers `accept-pr`.
- Alineación obligatoria de `invoke_orchestrator` Rust con D2.
- `docs/todos/` / reescritura íntegra de `_agent_handoff.md`.
