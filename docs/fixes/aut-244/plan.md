---
feature_name: aut-244
created: "2026-12-13"
process: bug-fix
branch_name: fix/aut-244
persist_ref: docs/fixes/aut-244
tracker_ref: AUT-244
execution_id: "31276c41-367b-4ada-ae04-bcd1ee378b01"
phases:
  - id: relevo-entorno-y-diagnostico
    name: Relevo worktree y arranque bug-fix
    status: done
  - id: idempotencia-auto-sellado-evolution
    name: Registry en rango + cobertura delta + cápsula
    status: done
  - id: oraculos-tests-y-sellado-ka-tor-01
    name: Tests Rust y sellado cápsulas SSOT
    status: done
  - id: cierre-dcc-y-validacion-en-frio
    name: delivery-close-cycle y validación
    status: open
---

# Plan — AUT-244

Orden: relevo → idempotencia → oráculos/KA-TOR → DCC/cierre.