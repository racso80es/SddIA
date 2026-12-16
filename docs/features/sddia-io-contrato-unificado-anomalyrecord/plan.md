---
feature_name: sddia-io-contrato-unificado-anomalyrecord
created: "2026-12-16"
updated: "2026-12-16"
process: feature
purpose: Blueprint de ejecución — AnomalyRecord y huella sin ventana (AUT-261)
phases:
  - id: contract_anomaly_record
    status: done
  - id: fingerprint_no_window
    status: done
  - id: friction_boundary_variants
    status: done
  - id: ledger_retrocompat_tests
    status: done
  - id: release_seal_witness
    status: done
branch_name: feat/sddia-io-contrato-unificado-anomalyrecord
persist_ref: docs/features/sddia-io-contrato-unificado-anomalyrecord
tracker_ref: AUT-261
document_id: AUT-261
execution_id: "ef16ca51-a2c0-4a3e-9bef-3bc79d097b1f"
base_branch: main
anchor_sha: "a9f9e7d2"
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Plan — sddia-io-contrato-unificado-anomalyrecord (`AUT-261`)

## Fases declarativas

```yaml
phases:
  - id: contract_anomaly_record
    name: "DTO AnomalyRecord independiente"
    status: done
    intent: "Enums y struct sin extender FrictionCodeEntryDto ni PhaseTelemetryDto."
    delegates_to: ["agent:tekton"]
  - id: fingerprint_no_window
    name: "Huella determinista sin ventana"
    status: done
    intent: "anomaly_fingerprint tras map_friction_code; sin tiempo ni ruta absoluta."
    delegates_to: ["agent:tekton"]
  - id: friction_boundary_variants
    name: "Tres variantes aditivas de frontera"
    status: done
    intent: "Literales exactos CONTRABANDO_SUSTRATO, ESPERA_SINCRONA_O_SONDEO, PEGAMENTO_COGNITIVO."
    delegates_to: ["agent:tekton"]
  - id: ledger_retrocompat_tests
    name: "Vacunas --lib del ledger y del registro"
    status: done
    intent: "Roundtrip, retrocompat deny_unknown_fields, huella estable. En memoria."
    delegates_to: ["agent:tekton"]
  - id: release_seal_witness
    name: "Release selectivo, sello y paridad"
    status: done
    intent: "cargo build --release -p de sddia-io y dependientes stale; seal write_witness; KA-TOR-01."
    delegates_to: ["agent:tekton"]
```

## Tareas

| Tarea | Alcance | ACs |
| --- | --- | --- |
| T1 | `AnomalyRecord` + enums | AC-1 |
| T2 | `anomaly_fingerprint` | AC-2, AC-5 |
| T3 | Variantes y `map_friction_code` | AC-3 |
| T4 | Tests `--lib` `aut261_*` y suite `sddia-io` | AC-4 |
| T5 | Release `-p`, sello, `oracle-green.log` | AC-1…AC-5 |
