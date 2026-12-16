---
feature_name: telemetry-anomaly-recovery-hysteresis
created: "2026-12-16"
updated: "2026-12-16"
process: feature
purpose: Especificación — histéresis determinista de recuperación de anomalías (AUT-264)
branch_name: feat/telemetry-anomaly-recovery-hysteresis
persist_ref: docs/features/telemetry-anomaly-recovery-hysteresis
document_id: AUT-264
tracker_ref: AUT-264
phase: design
status: spec-ready
norm_ref: features-documentation-pattern
agent: dedalo
execution_id: "5749a256-8b49-4ed5-a837-2d8273018721"
anchor_sha: "48602be3"
depends_on_sha: "402827a7"
effort_est: M
---

# Spec — telemetry-anomaly-recovery-hysteresis (`AUT-264`)

## Contrato

`AnomalyRecord` conserva `#[serde(deny_unknown_fields)]` y añade:

| Campo | Tipo | Serde |
|-------|------|-------|
| `recovered_at_utc` | `Option<String>` | `default`, `skip_serializing_if = Option::is_none` |
| `clean_windows_count` | `u64` | `default` |

JSON ya persistido sin esas claves deserializa: `None` y `0`.

## Umbral

`clean_windows_threshold: u64`. Valor `0` se resuelve al default seguro `1`. Cualquier `N >= 1` se usa tal cual. El instante de evaluación (`evaluated_at_utc`) lo inyecta el llamador; el núcleo no lee el reloj.

## Transiciones

Barrido de ausencia (`decide_absence`), solo si el `fingerprint` no está en la ventana actual:

| Estado previo | Efecto |
|---------------|--------|
| `Observed`, `PendingTriage` | `clean_windows_count += 1`. Si `count >= N`, estado `Recovered` y `recovered_at_utc = Some(evaluated_at_utc)` en la misma decisión. |
| `Recovered` | Sin escritura. No se pisa `recovered_at_utc`. |
| `Promoted`, `Linked`, `Dismissed` | Sin escritura y sin cambio de estado. |

Reaparición (`accumulate` → `reobserve(Accumulate)`, `record_pending_triage` → `reobserve(PendingTriage)`):

| Estado previo | Estado resultante | Histéresis |
|---------------|-------------------|------------|
| `Recovered` vía accumulate | `Observed` | contador `0`, `recovered_at_utc = None` |
| `Recovered` vía pending triage | `PendingTriage` | contador `0`, `recovered_at_utc = None` |
| `Observed` / `PendingTriage` | se mantiene el activo que corresponda (`PendingTriage` si la vía es triage; `PendingTriage` no baja a `Observed`) | contador `0`, sello limpio |
| `Promoted`, `Linked`, `Dismissed` | idéntico | campos de histéresis intactos |

## Puerto

`AnomalyStorePort` añade `list_anomalies`, `persist_anomaly_update` y `apply_clean_window`. El adaptador `FsAnomalyStore` lista `*.json`, decide en el núcleo puro y persiste solo si `write == true` mediante `.json.tmp` + `rename`. `file_name.len() <= 128`. Cero rutas absolutas de host. Cero dependencia del fagocito de fracturas ni de su ledger.

## Aceptación

AC-1 retrocompatibilidad serde. AC-2 umbral `N` (la ventana `N-1` sigue activa). AC-3 reset y reactivación. AC-4 terminales inmutables e idempotencia de `Recovered` (0 escrituras). AC-5 listado + persistencia atómica. AC-6 pruebas `--lib` y paridad KA-TOR-01.
