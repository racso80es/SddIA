---
feature_name: sddia-qa-anomalies-governance
created: "2026-12-16"
updated: "2026-12-16"
process: feature
purpose: Objetivos reconciliados — gobernanza operador AUT-265
branch_name: feat/sddia-qa-anomalies-governance
persist_ref: docs/features/sddia-qa-anomalies-governance
execution_id: "0a3b4599-1d2a-4072-9447-c48c4bd6ab16"
item_ref: "AUT-265"
tracker_ref: "AUT-265"
status: requisitos-estabilizados
mayeuta_verdict: ok
phase: mayeuta-stabilization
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

# Objetivos — sddia-qa-anomalies-governance

Exponer en `sddia-qa` el listado y la resolución operador del almacén de anomalías, con promoción a tracker aislada en crates hoja.

## Alcance

1. `list-anomalies --json` con `--state`, `--sort pareto` y `--fingerprint`.
2. `resolve-anomaly` con `dismiss`, `link_existing_pbi` y `promote_to_pbi`.
3. Promoción fail-closed: paginación `50×20`, `list_truncated`, WIP `10`, dedupe por `fingerprint`, `priority` `1..4`, sello `Promoted` solo con `issue_ref`.
4. Oráculos `--lib` y `KA-TOR-01`.

## Criterios

| ID | Criterio |
|---|---|
| AC-1 | Listado filtrado, orden Pareto determinista, detalle por fingerprint, JSON sin rutas de host. |
| AC-2 | `dismiss` persiste `dismissed` solo con `--reason`. |
| AC-3 | `link_existing_pbi` sella `tracker_ref` sin `create_issue`. |
| AC-4 | `promote_to_pbi` crea como máximo un ítem y solo muta tras `issue_ref`. |
| AC-5 | Reuso de `AnomalyStorePort`. Basename `<= 128` B. |
| AC-6 | Transiciones terminales y `recovered` rechazadas. Fallo de tracker sin mutación. |
| AC-7 | `--lib` verde y `KA-TOR-01` en paridad. |
