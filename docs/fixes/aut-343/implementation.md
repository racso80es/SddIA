---
feature_name: aut-343
process: bug-fix
tracker_ref: AUT-343
---

# Implementación — AUT-343

- `SddIA/engine/sddia-invoke/src/ports.rs`: `InvokeAduanaPorts` + `write_fractal_event` productivo.
- `main.rs` / `dispatch.rs`: `boot_aduana_ports()` antes del despacho.
- `thermodynamic.rs`: un solo lock en aserción del test.
- `ports.rs` (aduana): `TEST_PORTS` thread-local.

Deps nuevas solo en `sddia-invoke`: `sddia-core`, `sddia-eda-catalog`, `sddia-event-manager-host`.