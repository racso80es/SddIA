---
feature_name: aut-216-accept-pr-event-json-root-leak
created: "2026-12-10"
process: bug-fix
phase: execution
branch_name: fix/aut-216-accept-pr-event-json-root-leak
persist_ref: docs/fixes/aut-216-accept-pr-event-json-root-leak
document_id: PBI-CORE-ACCEPT-PR-EVENT-JSON-ROOT-LEAK
tracker_ref: AUT-216
related:
  - AUT-204
  - AUT-197
  - AUT-114
execution_id: "6dd076e5-579b-4cda-bc81-4c9a45bc1f42"
agent: tekton
---

# Implementation — AUT-216

## Resumen

Con `bus.pending == ""` (modo `EventManagerPort`), el pre-sellado Merkle IOTA ya no materializa `<repo_root>/<event_uuid>.json`. Gate FS pending + atestación en `.SddIA/proofs/` (`batch_iota_preseal`) + `seal_dlt` fail-soft.

## Cambios por superficie

### L1 — Helpers topología (AC-1 / D1)

- `bus_pending_fs_active(bus)` — pending trim no vacío ∧ `is_filesystem_rel`.
- `resolve_batch_pending_event_path(bus, uuid)` — `Some(pending/{uuid}.json)` solo si FS activo; `None` en modo puerto.

### L2 — `stamp_batch_iota_preseal` dual-mode (AC-1, AC-2)

- FS activo → `write_json_atomic` al pending (con defensa anti-leak raíz).
- Modo puerto → `upsert_batch_iota_preseal_attestation` en `.SddIA/proofs/<uuid>.json` + `persist_external_dlt_seal` si digest válido.
- Merge no destructivo del proof merkle (`batch_iota_preseal` / wrap `merkle_proof` si el proof no es objeto).

### L3 — `merge_batch_preseal_from_pending_file` (AC-1, AC-2)

- FS → lee `{pending}/{uuid}.json` (`delivery_state`).
- Puerto → lee proofs (`batch_iota_preseal` | `delivery_state`); nunca abre raíz.

### L4 — Batch + error (AC-1 / D4)

- `route_domain_batch` inserta path solo si `resolve_batch_pending_event_path` → `Some`.
- `stamp_batch_anchor_error` mismo gate; modo puerto registra `last_batch_anchor_error` en proofs y encola reanchor hacia proofs.

### L5 — Vacunas (AC-3)

| ID | Test | Expectativa |
|----|------|-------------|
| T-ROOT-1 | `aut216_t_root_1_stamp_port_mode_no_repo_root_json` | sin `<uuid>.json` en raíz; proofs + seal |
| T-MERGE-1 | `aut216_t_merge_1_port_mode_merges_from_proofs` | merge desde proofs; `is_valid_iota_anchor` |
| T-FS-1 | `aut216_t_fs_1_legacy_pending_still_writes_under_pending` | escribe bajo pending; sin fuga raíz |
| T-BATCH-1 | `aut216_t_batch_1_resolve_path_none_when_pending_empty` | helper None / Some coherente |

Oráculo esperado:

```text
CARGO_TARGET_DIR=/tmp/aut216-cargo-target cargo test -p execute-process --lib aut216 -- --test-threads=4
```

## Paths

- `SddIA/engine/execute-process/src/engine/route_domain_core.rs`
- `docs/fixes/aut-216-accept-pr-event-json-root-leak/{implementation,execution}.md`

## Fuera de alcance (sin tocar)

- `accept_pr.rs`, `cumulo.paths.json`, `event-domain-subscriptions.json`
- `eda_bus_topology.rs` (predicado local en `route_domain_core`)
- Semillas `docs/todos/`
