---
feature_name: aut-249-daily-rollup-value-idempotence
created: "2026-12-14"
process: bug-fix
branch_name: fix/aut-249-daily-rollup-value-idempotence
persist_ref: docs/fixes/aut-249-daily-rollup-value-idempotence
tracker_ref: AUT-249
execution_id: "d5198c82-17ae-4a63-9c23-a6fae15c76e3"
phases:
  - id: H1
    name: Comparación Value + normalización en write_session
    status: done
  - id: H2
    name: Tests aut249 + oráculos
    status: done
  - id: H3
    name: Release selectivo + seal + prueba en vivo
    status: done
---

# Plan — AUT-249

Orden: **H1 → H2 → H3**.