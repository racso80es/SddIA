---
feature_name: sddia-qa-anomalies-governance
created: "2026-12-16"
purpose: Requisitos reconciliados — gobernanza operador AUT-265
process: feature
branch_name: feat/sddia-qa-anomalies-governance
persist_ref: docs/features/sddia-qa-anomalies-governance
execution_id: "0a3b4599-1d2a-4072-9447-c48c4bd6ab16"
item_ref: "AUT-265"
tracker_ref: "AUT-265"
phase: mayeuta-stabilization
mayeuta_verdict: ok
norm_ref: features-documentation-pattern
agents: mayeuta
type: feature
value_class: CAPACIDAD
effort_est: M
related:
  - AUT-261
  - AUT-262
  - AUT-263
  - AUT-264
legacy_deferred: Ola-1B-PBI-4
---

# Clarificación — sddia-qa-anomalies-governance

Proyección de Tiempo 1 con las cuatro derivas corregidas contra `AUT-265`.

| Ref | Laudo reconciliado |
|---|---|
| L-IDENTITY | Gobernanza operador del almacén de anomalías. `item_ref` y `tracker_ref`: `AUT-265`. `value_class`: `CAPACIDAD`. |
| L-SURFACE | `list-anomalies` y `resolve-anomaly`. Canal 1 JSON. |
| L-LIST | `--state`, `--sort pareto` (score descendente, desempate `fingerprint`), `--fingerprint`, `--json`, `output_schema` autocontenido. |
| L-TRIAGE | `resolve-anomaly --action` ∈ `promote_to_pbi` \| `link_existing_pbi` \| `dismiss`. |
| L-DISMISS | `--reason` obligatorio. Estado `dismissed`. Cero `create_issue`. |
| L-LINK | `--tracker-ref` obligatorio. Estado `linked`. Cero `create_issue`. |
| L-PROMOTE | Barrido `50×20`, guarda `list_truncated`, tope WIP `10`, dedupe por `fingerprint`, `priority` `1..4`, transición `promoted` solo tras `issue_ref`. |
| L-REUSE | `AnomalyStorePort` y `FsAnomalyStore`. Cliente de `linear-tracker-adapter` en `sddia-qa`. |
| L-PRESERVE | Rechazo `ILLEGAL_TRANSITION` en terminales y `recovered`. Sin mutar el registro si el tracker falla. |
| L-ORACLE | `--lib` TempDir + mock. `KA-TOR-01`. |
| L-SCOPE-OUT | Cero cambios en `execute-process`. Cero auto-create EDA. |

Q1 queda cerrado: el ítem es `AUT-265`. Q2 queda cerrado: el alta lleva título y descripción deterministas más `priority` estructurada.
