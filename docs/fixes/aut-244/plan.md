---

feature_name: aut-244
created: "2026-12-13"
process: bug-fix
branch_name: fix/aut-244
persist_ref: docs/fixes/aut-244
tracker_ref: AUT-244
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
    status: done
execution_id: "38f9de05-b7f3-400b-a73f-b36a22b1d8f0"
---
# Plan — AUT-244

Orden: relevo → idempotencia → oráculos/KA-TOR → DCC/cierre.