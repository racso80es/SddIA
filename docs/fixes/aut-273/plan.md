---
feature_name: aut-273
created: "2026-12-16"
process: bug-fix
branch_name: fix/aut-273
persist_ref: docs/fixes/aut-273
tracker_ref: AUT-273
execution_id: "c59ee630-6b4d-4ce9-b143-0aedc7ec7493"
phases:
  - id: H1
    name: API genérica collect_bundle / digest por crate_dir (parity)
    status: done
  - id: H2
    name: check_binary_freshness sin gate LIVE_ORGANS + wiring discover_crates
    status: done
  - id: H3
    name: Test source_newer_than_binary path-dep no-LIVE_ORGANS + oráculos
    status: done
---

# Plan — AUT-273

Orden: **H1 → H2 → H3**.

1. **H1 (parity):** publicar recolector/digest genérico reutilizando `collect_bundle_source_files`; adaptar wrappers de órgano.
2. **H2 (sddia-qa):** eliminar early-return `LIVE_ORGANS` en `check_binary_freshness`; consumir API genérica con la ruta del crate descubierto.
3. **H3 (tests):** fixture TempDir binario fuera de `LIVE_ORGANS` + path dep; assert `source_newer_than_binary`; correr `--lib` del crate tocado.
