---
feature_name: aut-273
created: "2026-12-16"
process: bug-fix
phase: execution
branch_name: fix/aut-273
persist_ref: docs/fixes/aut-273
tracker_ref: AUT-273
execution_id: "c59ee630-6b4d-4ce9-b143-0aedc7ec7493"
agent: tekton
status: done
verdict: forged
---

# Implementation — AUT-273: frescura transitiva fuera de LIVE_ORGANS (KA-TOR-01)

## Resumen

`check_binary_freshness` deja de salir en silencio cuando el binario no está en `LIVE_ORGANS`. El digest y el listado de fuentes salen de un recolector público por directorio de crate, el mismo `collect_bundle_source_files` que ya usaban los órganos.

## Touchpoints

| Fase | Superficie | Cambio |
|------|------------|--------|
| H1 | `SddIA/sddia-runtime-parity/src/lib.rs` | `collect_crate_bundle_source_files` y `compute_crate_source_digest`. Los wrappers de órgano delegan en esa API. |
| H2 | `SddIA/tools/sddia-qa/src/verify_compiled_capsules.rs` | Sin early-return `LIVE_ORGANS`. Crate vía `discover_crates` (fallback `resolve_organ_crate_dir`). Testigo `.sha256` (elf/source) o mtime `source_newer_than_binary`. |
| H3 | Tests parity y `sddia-qa` | Fixture TempDir: `lab-bin-consumer` fuera de `LIVE_ORGANS` con path dep `lab-lib`. Mutar la lib deja el ELF en `lab-bin-consumer:source_newer_than_binary`. |

## Decisiones

- El conjunto `LIVE_ORGANS` no crece.
- El recuento de cápsulas no se hornea: `binary_count` y `crate_count` siguen saliendo de `discover_crates`.
