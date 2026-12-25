---
feature_name: aut-343
process: bug-fix
tracker_ref: AUT-343
branch_name: fix/aut-343
persist_ref: docs/fixes/aut-343
---

# Spec — AUT-343

## Problema

`sddia-invoke` despacha sin `install_ports` → `NoopPorts::write_fractal_event` → stderr `[THERMODYNAMIC-TOLL-EMERGENCY]`. Test `emit_initialized_pec_writes_orchestration` auto-deadlock por doble `fractal_events.lock()` y contención global `TEST_PORTS` en paralelo.

## Solución

1. `boot_aduana_ports()` en `sddia-invoke` con `InvokeAduanaPorts` (fractal vía `EventManagerPort`, sin dep de `execute-process`).
2. Una sola guarda en el test; `TEST_PORTS` thread-local en tests.

## AC

| ID | Criterio |
|----|----------|
| AC-1 | Sin stderr THERMODYNAMIC en `--tool` productivo |
| AC-2 | `emit_initialized_pec_writes_orchestration` ok en paralelo sin `--skip` |
| AC-3 | KA-TOR-01 42/42 stale 0 |
| AC-4 | 0 B `sddia-io`; P7 respetado |