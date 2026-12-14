---
feature_name: aut-248-daily-rollup-sha256-idempotence
created: "2026-12-14"
process: bug-fix
branch_name: fix/aut-248-daily-rollup-sha256-idempotence
persist_ref: docs/fixes/aut-248-daily-rollup-sha256-idempotence
tracker_ref: AUT-248
execution_id: "f850acce-d858-4094-93cd-f1c70161b2dc"
phases:
  - id: H1
    name: Idempotencia write_session + Deserialize DTOs
    status: done
  - id: H2
    name: Tests aut248 + oráculos fríos
    status: done
  - id: H3
    name: Release selectivo + seal + higiene
    status: done
---

# Plan — AUT-248

Orden: **H1 → H2 → H3**.