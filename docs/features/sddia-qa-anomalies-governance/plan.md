---
feature_name: sddia-qa-anomalies-governance
created: "2026-12-16"
process: feature
purpose: Plan reconciliado AUT-265 — list-anomalies / resolve-anomaly
phases:
  - id: ola0_red_oracles_governance
    status: done
  - id: cli_list_anomalies_and_manifest
    status: done
  - id: resolve_dismiss_link
    status: done
  - id: promote_to_pbi_leaf_client
    status: done
  - id: lib_vaccines_kator01_doc_close
    status: done
branch_name: feat/sddia-qa-anomalies-governance
persist_ref: docs/features/sddia-qa-anomalies-governance
item_ref: "AUT-265"
tracker_ref: "AUT-265"
related:
  - AUT-261
  - AUT-262
  - AUT-263
  - AUT-264
  - AUT-257
legacy_deferred: Ola-1B-PBI-4
execution_id: "0a3b4599-1d2a-4072-9447-c48c4bd6ab16"
baseline_head: "1351dd0f"
effort_est: M
value_class: CAPACIDAD
agent: tekton
phase: execution
status: executed
norm_ref: features-documentation-pattern
---

# Plan — sddia-qa-anomalies-governance (AUT-265)

## Fases

| id | status | intent |
|---|---|---|
| `ola0_red_oracles_governance` | done | Rama `feat/sddia-qa-anomalies-governance` sobre `1351dd0f`. Diseño proyectado sin rutas de host. |
| `cli_list_anomalies_and_manifest` | done | `list-anomalies` con `--state`, `--sort pareto`, `--fingerprint`, `--json` y `cli_flags`. |
| `resolve_dismiss_link` | done | `dismiss` con `--reason` y `link_existing_pbi` con `--tracker-ref`, sin `create_issue`. |
| `promote_to_pbi_leaf_client` | done | Barrido `50×20`, `list_truncated`, WIP `10`, dedupe por `fingerprint`, `priority` `1..4`, sello `Promoted` solo con `issue_ref`. |
| `lib_vaccines_kator01_doc_close` | done | `--lib`, release `-p`, testigos, `KA-TOR-01`, `oracle-green.log`. |

## Tareas

| Tarea | Alcance | AC |
|---|---|---|
| T0 | Proyección MCP y reconciliación de metadatos `AUT-265` / `CAPACIDAD` | contrato |
| T1 | CLI `list-anomalies` + manifiesto | listado, DA-2, schema |
| T2 | `resolve-anomaly` dismiss y link | sin create |
| T3 | `promote_to_pbi` en crates hoja | paginación, WIP, dedupe, fail-closed |
| T4 | `--lib`, clippy del crate de telemetría, release, sellado | `KA-TOR-01` |

## Invariantes

- Cero `create_issue` fuera de `promote_to_pbi` cuando el barrido no está truncado, el WIP cabe y no hay dedupe.
- Cero mutación del registro si el tracker falla o la transición es ilegal.
- Cero rutas absolutas de host. Basename `<= 128` B.
- Git de entrega vía el proceso `feature`, no push manual.
