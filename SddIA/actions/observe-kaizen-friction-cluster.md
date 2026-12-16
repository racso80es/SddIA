---
uuid: "9313e6cf-1cbe-423d-9c86-f1b2e0e62589"
name: "observe-kaizen-friction-cluster"
version: "1.0.0"
contract: "actions-contract v1.2.0"
context: "ecosystem-evolution"
capabilities:
  - "observe_kaizen_friction_cluster"
hash_signature: "sha256:f6771c06dc88784ad635596009c0f568a4d3155c3713fe3d6a9f23173f3d38a1"
---

# Acción: observe-kaizen-friction-cluster

## 1. Propósito

Observador de dominio del clúster de fricción. Persiste únicamente la atestación efímera JSON bajo `.SddIA/telemetry/clusters/` (`file_name.len() <= 128` B). No envía Telegram ni escribe métricas locales paralelas.

## 2. Orquestación

1. `observe-kaizen-friction-cluster` escribe la atestación por `dedupe_key` en `telemetry/clusters/`.
2. La promoción a `.SddIA/telemetry/anomalies/` con `status: pending_triage` la realiza `evaluate_telemetry_friction_cluster`, con `FrictionClusterConfig` configurable (`threshold` / `window_hours`, defaults `3` / `24`) y evidencia Pareto (`occurrences`, `duration_ms_impacted`).
3. La alerta Telegram con guarda por `fingerprint` queda reservada a `severity: fracture` vía `argos` (`System_Fracture_Detected`). Un sello `telegram_notified_at_utc` ya presente omite el envío.

## 3. Límites

Cero llamadas a `create_issue` en Linear. Cero invocaciones a `materialize-kaizen-alert-doc`. Cero rutas absolutas de host (DA-2). Cero emisiones de `Kaizen_Alert_Required` desde el clúster de fricción.
