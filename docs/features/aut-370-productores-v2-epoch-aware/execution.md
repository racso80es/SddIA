---
feature_name: aut-370-productores-v2-epoch-aware
process: feature
pbi_ref: AUT-370
updated: "2026-12-31"
execution_id: "6624254c-e539-42f2-82bf-7c50d699ca8c"
phase: Ejecución
agent: tekton
---

# Ejecución — AUT-370 (remediación Ruta 2)

## Alcance

Corrección fail-closed `MixedSchemaVersion`, `done_gate` en archivo PBI v2, `workspace_init` con `fs_root` binding, parser `criteria` y matriz `spec.md §5` en tests.

## Oráculos (rc real, HEAD post-Ruta-2)

| Oráculo | rc | Resultado |
|---------|---:|-----------|
| `aut354_ac3_p7_line_budget` | 0 | APTO |
| `sw-cycle-persist --lib` | 0 | 72 passed |
| `execute-process --test aut370_epoch_producers` | 0 | 16 passed |
| `cargo build -p` release (4 crates) | 0 | OK |
| `cargo build -p` debug (4 crates) | 0 | OK |
| `--seal-capsules` release/debug | 0 | count_ok=4 |
| `verify-contracts-parity` | 0 | 0 findings |
| `verify-compiled-capsules` (KA-TOR-01) | 0 | 43/43 |

## P7

Conteo `walkdir_rs`: **108982** / **109000** (Δ neto en `execute-process/src/` respecto a `0f8f1a26`: **−3** LOC).