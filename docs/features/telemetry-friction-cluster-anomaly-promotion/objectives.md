---
feature_name: telemetry-friction-cluster-anomaly-promotion
created: "2026-12-16"
process: feature
branch_name: feat/telemetry-friction-cluster-anomaly-promotion
persist_ref: docs/features/telemetry-friction-cluster-anomaly-promotion
execution_id: "1dd4b726-5f03-4b32-a11e-ed5e03a19993"
tracker_ref: AUT-263
item_type: kaizen
project_slug: core
effort_est: M
value_class: BLINDAJE
priority: high
depends_on:
  - AUT-262
---

# Objetivos — telemetry-friction-cluster-anomaly-promotion (AUT-263)

## Misión

Converger la detección de clústeres de fricción (`Kaizen_Friction_Cluster_Detected`) y fracturas sistémicas/CI (`System_Fracture_Detected`, `CI_Chronic_Failure_Detected`) hacia la puerta única `pending_triage` en el almacén `.SddIA/telemetry/anomalies/` (introducido en `AUT-262`), desactivando toda invocación automática ciega a `create_issue` en Linear y blindando la notificación Telegram de `argos` con guarda de idempotencia por `fingerprint`.

## Alcance (manifiesto)

1. **Parámetros configurables de clúster (`FrictionClusterConfig`):** permitir configurar `threshold` y `window_hours` en `SddIA/engine/sddia-telemetry-rollup/src/types/friction_cluster.rs` con fallback seguro a los defaults actuales (`3` y `24`).
2. **Promoción de clústeres de fricción a `pending_triage`:** conectar `evaluate_telemetry_friction_cluster` (`SddIA/engine/execute-process/src/engine/telemetry_reactive.rs`) con `FsAnomalyStore` (`sddia-telemetry-rollup`) para promover todo clúster por encima del umbral a `.SddIA/telemetry/anomalies/` en estado `AnomalyStatus::PendingTriage`, con evidencia Pareto acumulada y `0` llamadas a `create_issue` en Linear.
3. **Convergencia de fracturas a `pending_triage`:** enrutar `System_Fracture_Detected` (`materialize_fracture_pbi.rs`) y `CI_Chronic_Failure_Detected` (`materialize_ci_chronic_failure_pbi.rs`) para registrar/actualizar el `AnomalyRecord` con `severity: FrictionSeverity::Fracture` directamente en `AnomalyStatus::PendingTriage`, reteniendo la creación efectiva de PBI hasta triaje explícito (Ola 1B `PBI-4`) con `0` llamadas automáticas a `create_issue` en Linear.
4. **Idempotencia Telegram por `fingerprint`:** conservar la alerta Telegram de `argos` (`send-telegram-notification` en `SddIA/core/event-domain-subscriptions.json`) para `severity: Fracture`, añadiendo guarda de idempotencia persistida por `fingerprint` en el registro de anomalías para asegurar `<= 1` notificación por `fingerprint` activo.
5. **Alineación documental:** actualizar `SddIA/actions/observe-kaizen-friction-cluster.md` para reflejar el comportamiento real implementado en `telemetry_reactive.rs` y la convergencia a `pending_triage`.
6. **Validación aislada y contratos:** tests unitarios `--lib` aislados (`TempDir` / `telemetry_fs_lab()`), `file_name.len() <= 128` B (`ecryptfs` `143` B), `stdout` 100 % JSON puro (`[CONFIG]` solo en `stderr`), `0` rutas absolutas de host (DA-2) y `KA-TOR-01` en verde (`binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`).

## Criterios de aceptación

- **CA-1 (Configurabilidad `FrictionClusterConfig`):** `threshold` y `window_hours` son configurables (inputs/entorno) con fallback seguro a `3` y `24` ante valores ausentes, inválidos o `0`.
- **CA-2 (Promoción de clústeres a `pending_triage`):** al superar el umbral, `evaluate_telemetry_friction_cluster` promueve la anomalía en `.SddIA/telemetry/anomalies/` a `AnomalyStatus::PendingTriage` con `occurrences`, `duration_ms_impacted`, `pareto_score`, `execution_ids` y `tracker_refs`, realizando `0` llamadas a `create_issue` en Linear y `0` emisiones de `Kaizen_Alert_Required`.
- **CA-3 (Convergencia de fracturas a `pending_triage`):** `System_Fracture_Detected` (`materialize-fracture-pbi`) y `CI_Chronic_Failure_Detected` (`materialize-ci-chronic-failure-pbi`) persisten `AnomalyRecord` con `severity: fracture` y `status: pending_triage` en `.SddIA/telemetry/anomalies/` con `0` llamadas a `create_issue` en Linear (`0` errores `USAGE_LIMIT_EXCEEDED` en DLQ).
- **CA-4 (Guarda Telegram por `fingerprint`):** ráfagas o entregas repetidas de `System_Fracture_Detected` con idéntico `fingerprint` emiten `<= 1` invocación a `send-telegram-notification` gracias al sello `telegram_notified_at_utc` persistido en el `AnomalyRecord`.
- **CA-5 (Alineación `observe-kaizen-friction-cluster.md`):** la acción describe únicamente el comportamiento real verificado en código (atestación en `clusters/`, sin Telegram ni métricas locales paralelas, `0` Linear).
- **CA-6 (Aislamiento, límites y paridad):** `file_name.len() <= 128` B (incl. `.json.tmp`), `0` rutas absolutas de host (DA-2), tests `--lib` sin literales de store en `#[cfg(test)]`, `RUSTFLAGS=-D warnings` limpio y `KA-TOR-01` `41/41` (`stale_count: 0`).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager` en rama `feat/telemetry-friction-cluster-anomaly-promotion`.
- Frontera DTO / Filtro A (Principio IX) y Aislamiento DA-2 / DA-6.
- Dependencia satisfecha en `main @ 2a08ecfc`: `AUT-262` (`FsAnomalyStore` y `AnomalyRecord`).
