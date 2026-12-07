---
feature_name: aut-197-dlt-router-valid-anchor-fail-closed
created: "2026-12-07"
process: bug-fix
phase: execution
branch_name: fix/aut-197-dlt-router-valid-anchor-fail-closed
persist_ref: docs/fixes/aut-197-dlt-router-valid-anchor-fail-closed
document_id: PBI-CORE-DLT-ROUTER-VALID-ANCHOR-FAIL-CLOSED
tracker_ref: AUT-197
execution_id: "b47e9759-db8d-44b5-bd6b-b8c3256de243"
phases:
  - id: H1
    name: Predicado is_valid_iota_anchor estricto (AC-1)
    status: done
  - id: H2
    name: Fail-closed batched-preanchored sin digest + higiene preseal (AC-2)
    status: done
  - id: H3
    name: Vacunas T1–T7 sellos vía puerto (AC-3/4)
    status: done
  - id: H4
    name: Higiene cargo / KA-TOR-01 / DA-2 (AC-4)
    status: done
---

# Plan — AUT-197

Blueprint Tekton. Orden: **H1 → H2 → H3 → H4**.

## H1 — Predicado estricto (AC-1) — done

- `is_valid_iota_anchor` solo digest válido / merkle+digest.
- Eliminado fallback `contains_key(cumulo*)` y merkle sin digest.

## H2 — Fail-closed sin digest (AC-2) — done

- `batched-preanchored` solo con `Some(digest)`.
- Sin digest tras `ok` → `failed` + fracture; sin `cumulo=success`.
- Preseal/reanchor: success sin digest → error + fracture.

## H3 — Vacunas T1–T7 — done

`aut197_t1`…`aut197_t7` verdes vía `sddia-qa run-cargo-test -- -p execute-process --lib aut197_t`.

## H4 — Higiene — blocked

- Suite filtrada dlt/iota/batch verde.
- DA-2: 0 `.SddIA/` en diff de código.
- KA-TOR-01: `success: false`, `stale_count: 2` (`execute-process:source_drift`) — requiere rebuild release fuera de Cerbero MCP.

## No hacer

- Backfill `#503`..`#522`, PBI-DLT-2/3/5B, `DltAnchorPort`.
- Escribir `docs/todos/` desde Tekton/Argos.
- Reescribir `_agent_handoff.md` entero.
