---
feature_name: telemetry-friction-cluster-anomaly-promotion
created: "2026-12-16"
process: feature
tracker_ref: AUT-263
execution_id: "1dd4b726-5f03-4b32-a11e-ed5e03a19993"
phases:
  - id: F1
    name: "Contrato AnomalyRecord y FrictionClusterConfig configurable"
    status: done
    crates:
      - sddia-io
      - sddia-telemetry-rollup
  - id: F2
    name: "Promoción PendingTriage y guarda Telegram en AnomalyStorePort/FsAnomalyStore"
    status: done
    crates:
      - sddia-telemetry-rollup
  - id: F3
    name: "Convergencia de clústeres y fracturas hacia pending_triage sin create_issue en Linear"
    status: done
    crates:
      - execute-process
  - id: F4
    name: "Guarda de idempotencia Telegram por fingerprint en route_domain_core"
    status: done
    crates:
      - execute-process
  - id: F5
    name: "Alineación documental contractual de observe-kaizen-friction-cluster.md"
    status: done
    crates: []
  - id: F6
    name: "Tests unitarios --lib aislados, compilación --release y paridad KA-TOR-01"
    status: done
    crates:
      - sddia-io
      - sddia-telemetry-rollup
      - execute-process
      - sddia-qa
---

# Plan de Implementación — AUT-263 (`telemetry-friction-cluster-anomaly-promotion`)

> **Coherencia 1:1:** cada fase `F1..F6` de este plan corresponde exactamente a las secciones `F1..F6` de `tasks.md`. Un commit lógico por fase/tarea vía `skill:git-manager` en la rama `feat/telemetry-friction-cluster-anomaly-promotion`.

## Fase F1 — Contrato `AnomalyRecord` y `FrictionClusterConfig` configurable
- **Crates:** `sddia-io`, `sddia-telemetry-rollup`.
- **Ficheros:**
  - `SddIA/sddia-io/src/execution_telemetry_contracts.rs`
  - `SddIA/engine/sddia-telemetry-rollup/src/types/friction_cluster.rs`
  - `SddIA/engine/sddia-telemetry-rollup/src/engine/friction_cluster.rs`
- **Objetivo:** añadir `telegram_notified_at_utc: Option<String>` retrocompatible en `AnomalyRecord`; hacer `FrictionClusterConfig` serializable y configurable (`threshold` / `window_hours`, defaults `3` / `24`, normalización ante `0`); acumular `duration_ms_impacted` en `FrictionClusterHitDto`.

## Fase F2 — Promoción `PendingTriage` y guarda Telegram en `AnomalyStorePort`/`FsAnomalyStore`
- **Crates:** `sddia-telemetry-rollup`.
- **Ficheros:**
  - `SddIA/engine/sddia-telemetry-rollup/src/ports/anomaly_store.rs`
  - `SddIA/engine/sddia-telemetry-rollup/src/adapters/anomaly_fs.rs`
  - `SddIA/engine/sddia-telemetry-rollup/src/lib.rs`
- **Objetivo:** introducir `PromoteAnomalyInput`, `record_pending_triage` (creación en `PendingTriage` y promoción `Observed -> PendingTriage` preservando estados ya triados) y `mark_telegram_notified` (sello atómico idempotente por `fingerprint` con `file_name.len() <= 128` B y DA-2).

## Fase F3 — Convergencia de clústeres y fracturas hacia `pending_triage` sin `create_issue` en Linear
- **Crates:** `execute-process`.
- **Ficheros:**
  - `SddIA/engine/execute-process/src/engine/telemetry_reactive.rs`
  - `SddIA/engine/execute-process/src/engine/materialize_fracture_pbi.rs`
  - `SddIA/engine/execute-process/src/engine/materialize_ci_chronic_failure_pbi.rs`
- **Objetivo:**
  - Resolver `FrictionClusterConfig` configurable en `evaluate_telemetry_friction_cluster` y promover hits a `.SddIA/telemetry/anomalies/` en `PendingTriage` con evidencia Pareto.
  - Enrutar `materialize_fracture_pbi::run` (`System_Fracture_Detected`) y `materialize_ci_chronic_failure_pbi::run` (`CI_Chronic_Failure_Detected`) hacia `FsAnomalyStore::record_pending_triage` con `severity: FrictionSeverity::Fracture` y `0` llamadas a `create_issue` en Linear (y exponer el helper compartido `system_fracture_fingerprint` / `system_fracture_anomaly_observation`).

## Fase F4 — Guarda de idempotencia Telegram por `fingerprint` en `route_domain_core`
- **Crates:** `execute-process`.
- **Ficheros:**
  - `SddIA/engine/execute-process/src/engine/route_domain_core.rs`
- **Objetivo:** interceptar el despacho `send-telegram-notification` para `System_Fracture_Detected` mediante `dispatch_fracture_telegram_with_guard`: verificar `telegram_notified_at_utc` por `fingerprint` en `FsAnomalyStore`, asegurar registro `PendingTriage` si no existe, omitir envío si ya notificado (`skipped-telegram-already-notified`) y sellar `mark_telegram_notified` únicamente tras éxito real del envío.

## Fase F5 — Alineación documental contractual de `observe-kaizen-friction-cluster.md`
- **Ficheros:**
  - `SddIA/actions/observe-kaizen-friction-cluster.md`
- **Objetivo:** alinear Propósito, Orquestación y Límites con el comportamiento real implementado (`telemetry_reactive.rs` L298-L340 + promoción `pending_triage` + guarda Telegram en fracturas + `0` Linear), preservando validez de frontmatter/hash.

## Fase F6 — Tests unitarios `--lib` aislados, compilación `--release` y paridad KA-TOR-01
- **Crates:** `sddia-io`, `sddia-telemetry-rollup`, `execute-process`, `sddia-qa` (y `--workspace --release` si KA-TOR-01 reporta stale transitivos por `sddia-io`).
- **Comandos de verificación:**
  1. `cd SddIA && CARGO_TARGET_DIR=$PWD/target RUSTFLAGS="-D warnings" cargo test --lib -p sddia-io -p sddia-telemetry-rollup -p execute-process`
  2. `cd SddIA && CARGO_TARGET_DIR=$PWD/target RUSTFLAGS="-D warnings" cargo build --release -p sddia-io -p sddia-telemetry-rollup -p execute-process -p sddia-qa` (escalar a `--workspace --release` si `verify-compiled-capsules --json` reporta `stale_count > 0`)
  3. `SDDIA_ALLOW_STALE_RUNTIME=0 SddIA/target/release/sddia-qa verify-compiled-capsules --json` (`41/41`, `stale_count: 0`, `missing_count: 0`, `success: true`)
  4. Auditoría DA-2 (`0` rutas absolutas de host) y `stdout` JSON puro.
