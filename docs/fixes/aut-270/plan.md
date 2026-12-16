---
feature_name: aut-270
created: "2026-12-16"
process: bug-fix
branch_name: fix/aut-270
persist_ref: docs/fixes/aut-270
tracker_ref: AUT-270
execution_id: "1495d4cb-c987-4c7a-a3f5-e9f30d6693d7"
phases:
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

# Plan — AUT-270

Orden: H1 → H2 → H3.

- H1: emitir `rollup_path` relativo en los dos composition roots de `sddia-qa`.
- H2: regresión en `--lib` (cero rutas absolutas de host, presupuesto de nombre 128).
- H3: `cargo build --release -p sddia-qa`, `--seal-capsules` de `sddia-qa`, paridad KA-TOR-01.
