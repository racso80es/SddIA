---
feature_name: aut-274
created: "2026-12-16"
process: bug-fix
branch_name: fix/aut-274
persist_ref: docs/fixes/aut-274
tracker_ref: AUT-274
execution_id: "1ebcf3f7-99f8-4cf8-bb70-3cc071e18cf9"
phases:
  - id: L1
    name: Campo non_blocking_findings en ValidacionManifest
    status: done
  - id: L2
    name: Filtro check_open_acs + global APTO
    status: done
  - id: L3
    name: Tests FakeArtifactFs + oráculo --lib
    status: done
---

# Plan — AUT-274

Orden: **L1 → L2 → L3**.

| Fase | Trabajo |
|------|----------|
| L1 | Añadir `non_blocking_findings: Vec<String>` (`serde(default)`) en `ValidacionManifest`; ajustar literales/tests/`reseal_validacion` default |
| L2 | En `check_open_acs`, omitir checks no cerrados cuyo `id` esté en `non_blocking_findings` solo si `global` es `APTO` |
| L3 | Tests: exento no bloquea; no listado sí bloquea; `cargo test -p sw-cycle-persist --lib` |
