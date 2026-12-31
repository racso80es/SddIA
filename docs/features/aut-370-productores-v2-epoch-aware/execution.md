---
feature_name: aut-370-productores-v2-epoch-aware
process: feature
pbi_ref: AUT-370
updated: "2026-12-31"
execution_id: "6624254c-e539-42f2-82bf-7c50d699ca8c"
phase: Verificación
agent: tekton
---

# Ejecución — AUT-370 (remediación Ruta 3)

## Alcance

Cierre quirúrgico de 4 `blocking_findings` + 2 ajustes menores en `epoch_io.rs`, matriz `spec.md §5`, sellado dual y commit limpio previo a nueva ejecución `feature` (`forge-reentry-skip`).

## Oráculos (rc real, HEAD pre-nueva-ejecución)

| Oráculo | rc | Resultado |
|---------|---:|-----------|
| `aut354_ac3_p7_line_budget` | 0 | 108967 ≤ 109000 |
| `sw-cycle-persist --lib` | 0 | 73 passed |
| `sddia-qa --lib` | 0 | 187 passed |
| `execute-process --test aut370_epoch_producers` | 0 | 22 passed |
| `execute-process --lib` | 0 | 1433 passed |
| `cargo build -p` release/debug (4 crates) | 0 | OK |
| `--seal-capsules` release/debug | 0 | 4 slugs |
| `verify-contracts-parity` | 0 | 0 findings |
| `verify-compiled-capsules` (KA-TOR-01) | 0 | 43/43 |

## P7

Conteo `walkdir_rs`: **108967** / **109000** (Δ **−15** vs `9e5de4b1`).

## Higiene pre-commit

- Eliminados `validacion.md` y `_agent_handoff.md` (Argos regenera validación).
- Conservado y commiteado `docs/audits/AUT-370.md`.