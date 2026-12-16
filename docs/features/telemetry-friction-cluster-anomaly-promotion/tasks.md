---
feature_name: telemetry-friction-cluster-anomaly-promotion
created: "2026-12-16"
process: feature
tracker_ref: AUT-263
execution_id: "1dd4b726-5f03-4b32-a11e-ed5e03a19993"
---

# Tareas de Implementación — AUT-263 (`telemetry-friction-cluster-anomaly-promotion`)

> Mapa 1:1 con las fases `F1..F6` de `plan.md`.

## F1 — Contrato `AnomalyRecord` y `FrictionClusterConfig` configurable
- [x] **T1.1 (`sddia-io`):** Añadir `#[serde(default, skip_serializing_if = "Option::is_none")] pub telegram_notified_at_utc: Option<String>` a `AnomalyRecord` en `SddIA/sddia-io/src/execution_telemetry_contracts.rs`, manteniendo `#[serde(deny_unknown_fields)]` y sin tocar `FrictionCodeEntryDto` ni `PhaseTelemetryDto`. Actualizar test `aut261_anomaly_record_roundtrip_and_fingerprint_ignores_window` y añadir test de retrocompatibilidad sin `telegram_notified_at_utc`.
- [x] **T1.2 (`sddia-telemetry-rollup`):** En `SddIA/engine/sddia-telemetry-rollup/src/types/friction_cluster.rs`, añadir `DEFAULT_FRICTION_CLUSTER_THRESHOLD = 3`, `DEFAULT_FRICTION_CLUSTER_WINDOW_HOURS = 24`, derivar `Serialize`/`Deserialize` con `#[serde(default)]` en `FrictionClusterConfig`, implementar `normalized()` y `from_optional(Option<u64>, Option<u64>)`, y añadir `#[serde(default)] pub duration_ms_impacted: i64` en `FrictionClusterHitDto`. En `SddIA/engine/sddia-telemetry-rollup/src/engine/friction_cluster.rs`, acumular `duration_ms_impacted` en `Acc::push_run` y normalizar `cfg` en `evaluate_and_emit`.

## F2 — Promoción `PendingTriage` y guarda Telegram en `AnomalyStorePort`/`FsAnomalyStore`
- [x] **T2.1 (`sddia-telemetry-rollup`):** En `SddIA/engine/sddia-telemetry-rollup/src/ports/anomaly_store.rs`, definir `PromoteAnomalyInput` y extender `AnomalyStorePort` con `record_pending_triage` y `mark_telegram_notified`; re-exportar `PromoteAnomalyInput` en `SddIA/engine/sddia-telemetry-rollup/src/lib.rs`.
- [x] **T2.2 (`sddia-telemetry-rollup`):** Implementar `record_pending_triage` y `mark_telegram_notified` en `SddIA/engine/sddia-telemetry-rollup/src/adapters/anomaly_fs.rs` con escritura atómica (`write_atomic`), preservación de estados ya triados (`Promoted`/`Linked`/`Dismissed`/`Recovered`), promoción `Observed -> PendingTriage`, validación DA-2 (`0` rutas absolutas de host) y límite `file_name.len() <= 128` B (incl. `.json.tmp`).

## F3 — Convergencia de clústeres y fracturas hacia `pending_triage` sin `create_issue` en Linear
- [x] **T3.1 (`execute-process`):** En `SddIA/engine/execute-process/src/engine/telemetry_reactive.rs`, implementar `resolve_friction_cluster_config(inputs)` (inputs/payload → env `SDDIA_FRICTION_CLUSTER_THRESHOLD`/`SDDIA_FRICTION_CLUSTER_WINDOW_HOURS` → defaults `3`/`24`), conectar `evaluate_telemetry_friction_cluster` con `FsAnomalyStore::from_repo_cumulo(repo)` vía `record_pending_triage`, devolver `promoted_anomalies` con rutas relativas (`record_rel`), y asegurar `0` llamadas a Linear y `0` emisiones de `Kaizen_Alert_Required`. Actualizar `telemetry_fs_lab()` añadiendo el directorio `anomalies`.
- [x] **T3.2 (`execute-process`):** En `SddIA/engine/execute-process/src/engine/materialize_fracture_pbi.rs`, implementar los helpers `pub(crate) fn system_fracture_anomaly_observation` y `pub(crate) fn system_fracture_fingerprint`, y redirigir `run(repo, inputs)` hacia `FsAnomalyStore::record_pending_triage` con `severity: FrictionSeverity::Fracture` y `status: AnomalyStatus::PendingTriage`, eliminando toda llamada automática a `create_issue` / `list_issues` en Linear y devolviendo JSON determinista con `anomaly_path` relativo y `linear_create_issue_called: false`.
- [x] **T3.3 (`execute-process`):** En `SddIA/engine/execute-process/src/engine/materialize_ci_chronic_failure_pbi.rs`, redirigir `run(repo, inputs)` hacia `FsAnomalyStore::record_pending_triage` con `severity: FrictionSeverity::Fracture`, `origin: FrictionOrigin::Gate` y `status: AnomalyStatus::PendingTriage`, eliminando toda llamada automática a `create_issue` / `list_issues` en Linear y devolviendo JSON determinista con `anomaly_path` relativo y `linear_create_issue_called: false`.

## F4 — Guarda de idempotencia Telegram por `fingerprint` en `route_domain_core`
- [x] **T4.1 (`execute-process`):** En `SddIA/engine/execute-process/src/engine/route_domain_core.rs`, implementar `dispatch_fracture_telegram_with_guard` y cablearlo en el despacho `send-telegram-notification` para `System_Fracture_Detected`: comprobar `telegram_notified_at_utc` por `fingerprint` en `FsAnomalyStore`, crear registro `PendingTriage` si no existe aún, omitir envío si ya notificado (`skipped-telegram-already-notified`) y sellar `mark_telegram_notified` únicamente tras `Ok((true, _))`.

## F5 — Alineación documental contractual de `observe-kaizen-friction-cluster.md`
- [x] **T5.1 (Documentación Core):** Actualizar `SddIA/actions/observe-kaizen-friction-cluster.md` (Propósito, Orquestación y Límites) para reflejar con exactitud el comportamiento de `telemetry_reactive.rs` (atestación efímera bajo `telemetry/clusters/`, sin Telegram ni métricas locales paralelas; promoción a `.SddIA/telemetry/anomalies/` en `pending_triage` desde `evaluate_telemetry_friction_cluster` con `FrictionClusterConfig` configurable; alerta Telegram reservada a `severity: fracture` con guarda por `fingerprint`; `0` issues Linear) y mantener integridad de frontmatter/`hash_signature`.

## F6 — Tests unitarios `--lib` aislados, compilación `--release` y paridad KA-TOR-01
- [x] **T6.1 (Matriz de tests `--lib` aislados):** Añadir/actualizar tests unitarios `--lib` en `TempDir` / `telemetry_fs_lab()` (sin literales de store en `#[cfg(test)]`):
  - `sddia-io`: retrocompatibilidad JSON de `AnomalyRecord` con y sin `telegram_notified_at_utc`.
  - `sddia-telemetry-rollup`: `FrictionClusterConfig` configurable (`threshold`/`window_hours`) + fallback `0 -> 3/24`; `duration_ms_impacted` en `FrictionClusterHitDto`; `record_pending_triage` (nuevo + promoción `Observed -> PendingTriage` + preservación de `Promoted`/`Dismissed`); `mark_telegram_notified` idempotente (`true` 1.ª vez, `false` 2.ª vez); `file_name.len() <= 128` B y rechazo DA-2.
  - `execute-process`:
    - `telemetry_reactive.rs`: umbral/ventana configurables + promoción de clúster a `.SddIA/telemetry/anomalies/` en `PendingTriage` con evidencia Pareto + `0` Linear + `0` `Kaizen_Alert_Required`.
    - `materialize_fracture_pbi.rs`: `System_Fracture_Detected` converge a `.SddIA/telemetry/anomalies/` (`severity: fracture`, `status: pending_triage`), acumulación idempotente por `fingerprint`, `0` llamadas a `create_issue` incluso con `provider: linear`, `file_name.len() <= 128` B y DA-2.
    - `materialize_ci_chronic_failure_pbi.rs`: `CI_Chronic_Failure_Detected` converge a `.SddIA/telemetry/anomalies/` (`severity: fracture`, `origin: gate`, `status: pending_triage`), `0` llamadas a `create_issue` incluso con `provider: linear`, `file_name.len() <= 128` B y DA-2.
    - `route_domain_core.rs`: `dispatch_fracture_telegram_with_guard` envía `1` vez en ráfaga de fracturas idénticas (`skipped-telegram-already-notified` en repeticiones), no sella si falla el envío y permite reintento posterior.
- [x] **T6.2 (Compilación `--release` y KA-TOR-01):** Ejecutar `cargo test --lib -p sddia-io -p sddia-telemetry-rollup -p execute-process` y `cargo build --release` con `RUSTFLAGS="-D warnings"` (`-p sddia-io -p sddia-telemetry-rollup -p execute-process -p sddia-qa`, escalando a `--workspace --release` si `verify-compiled-capsules --json` reporta `stale_count > 0`), certificando `verify-compiled-capsules --json` `41/41` (`stale_count: 0`, `missing_count: 0`, `success: true`) y `0` rutas absolutas de host.
