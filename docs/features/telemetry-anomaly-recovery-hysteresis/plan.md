---
feature_name: telemetry-anomaly-recovery-hysteresis
created: "2026-12-16"
updated: "2026-12-16"
process: feature
purpose: Blueprint — histéresis de recuperación de anomalías (AUT-264)
phases:
  - id: contract_hysteresis_fields
    status: done
  - id: pure_sweep_engine
    status: done
  - id: store_list_atomic
    status: done
  - id: lib_tests_release_seal
    status: done
branch_name: feat/telemetry-anomaly-recovery-hysteresis
persist_ref: docs/features/telemetry-anomaly-recovery-hysteresis
tracker_ref: AUT-264
document_id: AUT-264
execution_id: "5749a256-8b49-4ed5-a837-2d8273018721"
anchor_sha: "48602be3"
depends_on_sha: "402827a7"
effort_est: M
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Plan — telemetry-anomaly-recovery-hysteresis (`AUT-264`)

## Fases declarativas

```yaml
phases:
  - id: contract_hysteresis_fields
    name: "Contrato AnomalyRecord retrocompatible"
    status: done
    intent: "Añadir recovered_at_utc y clean_windows_count con serde default bajo deny_unknown_fields."
    delegates_to: ["agent:tekton"]
  - id: pure_sweep_engine
    name: "Núcleo puro de histéresis"
    status: done
    intent: "decide_absence y reobserve deterministas; umbral 0 resuelve a 1; sin fs ni reloj."
    delegates_to: ["agent:tekton"]
  - id: store_list_atomic
    name: "Puerto list + persistencia atómica"
    status: done
    intent: "list_anomalies, persist_anomaly_update y apply_clean_window; rename atómico; tope 128 B; DA-2."
    delegates_to: ["agent:tekton"]
  - id: lib_tests_release_seal
    name: "Pruebas --lib, release selectivo y sellado"
    status: done
    intent: "Tests de umbral, reset, idempotencia y terminales. cargo -p release de cápsulas stale. KA-TOR-01."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
```

## Tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| T1 | Campos serde en `AnomalyRecord` | AC-1 |
| T2 | Motor `engine/hysteresis.rs` | AC-2, AC-3, AC-4 |
| T3 | Puerto y `FsAnomalyStore` | AC-5 |
| T4 | `--lib`, release `-p`, sellado, documentos de forja | AC-6 |
