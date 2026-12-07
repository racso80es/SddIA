---
feature_name: aut-170-telemetry-session-close-cli
created: "2026-12-07"
process: feature
purpose: Blueprint ejecución AUT-170
phases:
  - id: cli-session-close
    status: done
  - id: rollup-date-read
    status: done
  - id: tests-gates-close
    status: done
status: done
branch_name: feat/aut-170-telemetry-session-close-cli
persist_ref: docs/features/aut-170-telemetry-session-close-cli
tracker_ref: AUT-170
document_id: PBI-CORE-TELEMETRY-SESSION-CLOSE-CLI
effort_est: S
value_class: CAPACIDAD
execution_id: "3bc380f6-314d-4c1a-902e-df67bbcbbc9e"
agent: dedalo
norm_ref: features-documentation-pattern
---

# Plan — AUT-170

```yaml
phases:
  - id: cli_session_close
    name: "Subcomando telemetry-session-close"
    status: done
    intent: "Ventana UTC determinista; emit + route + friction eval; JSON estable."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: rollup_date_read
    name: "telemetry-rollup --date"
    status: done
    intent: "Lectura rollups/<date>.json; XOR con tracker-ref y ventana."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: tests_gates_close
    name: "Vacunas + KA-TOR-01 + cierre"
    status: done
    intent: "run-cargo-test; verify-compiled-capsules; validacion + DCC."
    delegates_to: ["agent:tekton", "agent:argos"]
```

| Tarea | Commit lógico | AC |
|-------|---------------|-----|
| T1 | `telemetry_session_close.rs` + wiring `main.rs` | AC-1, AC-4 |
| T2 | `telemetry_rollup --date` + `path_for_calendar_date` | AC-3 lectura diaria |
| T3 | Tests + sellado testigos + docs | AC-2..4 |