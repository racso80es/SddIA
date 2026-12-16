---
feature_name: sddia-qa-anomalies-governance
created: "2026-12-16"
process: feature
purpose: Blueprint reconciliado AUT-265 — list-anomalies y resolve-anomaly en crates hoja
base: main
scope: sddia-qa CLI + motor puro en sddia-telemetry-rollup; 0 mutación de execute-process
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
status: reconciled
norm_ref: features-documentation-pattern
---

# Especificación — sddia-qa-anomalies-governance (AUT-265)

Reconciliación Tiempo 2 frente al SSOT `AUT-265`. El blueprint de Tiempo 1 (`triage-anomaly`, `value_class: BLINDAJE`, sin `item_ref`) queda sustituido por este contrato. No se muta el wire `AnomalyRecord` / `AnomalyStatus`.

## Superficie CLI

| Comando | Contrato |
|---|---|
| `list-anomalies` | `--json` (Canal 1) `[--state observed\|pending_triage\|promoted\|linked\|dismissed\|recovered]` `[--sort pareto]` `[--fingerprint FP]` |
| `resolve-anomaly` | `--json --fingerprint FP --action promote_to_pbi\|link_existing_pbi\|dismiss [--tracker-ref REF] [--reason TEXT] [--priority 1..4]` |

`stdout` es JSON puro. `output_schema` autocontenido (`$id` `sddia.qa.list-anomalies.output/1.0.0` y `sddia.qa.resolve-anomaly.output/1.0.0`). `record_rel` es relativo al Cúmulo. Cero rutas absolutas de host.

`--sort pareto` ordena por `pareto_score` descendente y desempata por `fingerprint` ascendente. `--fingerprint` devuelve el detalle o `NOT_FOUND`.

## Resolución

Estados elegibles: `observed`, `pending_triage`. `promoted`, `linked`, `dismissed` y `recovered` responden `ILLEGAL_TRANSITION` sin escribir.

- `dismiss` exige `--reason` no vacío. No llama al tracker.
- `link_existing_pbi` exige `--tracker-ref`. Sella `linked`. No llama a `create_issue`.
- `promote_to_pbi` barre el tracker con `LIST_PAGE_CAP = 50` y `first = 20`. Si el barrido queda `list_truncated` sin match de `fingerprint`, no crea y no muta. Si los abiertos llegan a `DEFAULT_WIP_LIMIT = 10` sin match, no crea y no muta. Si la descripción ya contiene `fingerprint: <FP>`, sella `promoted` con ese `issue_ref` y no crea. Si crea, envía `priority` entera en `1..4` (default `2`) y solo entonces persiste `Promoted`. Fallo de listado o de `create_issue`, o `issue_ref` vacío, deja el `AnomalyRecord` intacto.

## Aislamiento

La máquina vive en `SddIA/engine/sddia-telemetry-rollup` (`engine/anomaly_governance.rs`) sobre `AnomalyStorePort`. El cliente de `linear-tracker-adapter` vive en `SddIA/tools/sddia-qa` (`linear_anomaly_tracker.rs`). No se modifica `SddIA/engine/execute-process` ni `cumulo.paths.json`.

## Oráculos

Vacunas `--lib` con `TempDir` (`FsAnomalyStore`) y tracker scriptado. Cero literales de store real. `file_name.len() <= 128`. Paridad `qa_commands[].cli_flags`. `KA-TOR-01`: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`.
