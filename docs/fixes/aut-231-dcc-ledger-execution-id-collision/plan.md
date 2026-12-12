---
feature_name: aut-231-dcc-ledger-execution-id-collision
created: "2026-12-12"
process: bug-fix
branch_name: fix/aut-231-dcc-ledger-execution-id-collision
persist_ref: docs/fixes/aut-231-dcc-ledger-execution-id-collision
tracker_ref: AUT-231
execution_id: "27db5be4-30cb-4cc3-be96-0bb50216cc87"
phases:
  - id: H1
    name: DCC execution_id fresco + child_inputs correlation_id (AC-1)
    status: done
  - id: H2
    name: Ledger anti-colisión + tests --lib (AC-2/AC-3)
    status: done
  - id: H3
    name: Rebuild -p execute-process/sddia-qa + seal + KA-TOR-01 (AC-4)
    status: done
---

# Plan — AUT-231

Orden: **H1 → H2 → H3**.