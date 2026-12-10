---
feature_name: aut-218-eda-decouple-late-readers
created: "2026-12-10"
process: refactorization
branch_name: refactor/aut-218-eda-decouple-late-readers
persist_ref: docs/refactors/aut-218-eda-decouple-late-readers
tracker_ref: AUT-218
document_id: PBI-CORE-EDA-DECOUPLE-LATE-READERS
execution_id: "7b27c71f-d807-4bc0-8ff8-dffc0a8215b9"
agent: tekton
phase: ejecucion
status: code-materialized
supersedes:
  - AUT-217
related:
  - AUT-216
norm_ref: features-documentation-pattern
---

# Implementación — AUT-218

Desacople de 6 lectores tardíos `EventManagerPort` (`load_domain_ecsts` / `list_events` histórico / `get_event` como SSOT) hacia proofs, ledgers e índices soberanos.

| Superficie | Cambio |
| --- | --- |
| `pr_cycle_proofs.rs` (nuevo) | Writers/lectores `pr-presented` / `pr-merged` + upsert ledger bridge |
| `fracture_dedup.rs` (nuevo) | Índice FIFO `.SddIA/state/fracture-dedup.json` |
| `actions.rs` | `emit_pr_presented` / `emit_pr_merged` sellan proofs atómicos |
| `tracker_pbi_meta.rs` | L108/L148/L205 → proofs (cero `load_domain_ecsts`) |
| `accept_pr.rs` | `orphan_merge` vía proof ∪ anclas `validacion.md` |
| `eda_bus.rs` | `find_existing_domain_event*` vía coverage/SSOT |
| `route_domain_core.rs` | Dedup fractura → `fracture_dedup` |
| `eda_bus_topology.rs` | `Tracker_Sync_Failed` solo `list_pending`/`list_dlq` |
| `eda_port.rs` | `list_pending_ecsts_live` / `list_dlq_ecsts_live` |
| `kalma2-bridge` | PEC proof-first; telemetría FS; bus solo vivos |
| `github_bridge.rs` | Ledger `pr_lifecycle` ∪ proofs; sin `get_event`/`load_domain_ecsts` productivo |
| `cumulo.paths.json` | `paths.fractureDedup` (v1.17.0) |
| `aut218_no_processed_reads.rs` | Oráculo AC-1/AC-2 `--lib` |

## Notas

- `AUT-216` ya en tip de rama (`c021aa01`); D8 no bloquea T5.
- Shell tool de la sesión Tekton: **Rejected** → AC-3/AC-4 no ejecutados en runtime (ver `execution.md`).
