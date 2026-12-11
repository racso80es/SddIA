---
feature_name: aut-208-argos-friction-cluster-payload-fix
created: "2026-12-11"
process: bug-fix
phase: execution
branch_name: fix/aut-208-argos-friction-cluster-payload-fix
persist_ref: docs/fixes/aut-208-argos-friction-cluster-payload-fix
document_id: PBI-CORE-ARGOS-FRICTION-CLUSTER-PAYLOAD-FIX
tracker_ref: AUT-208
related:
  - AUT-170
  - AUT-188
execution_id: "a4c12394-8e63-4810-b344-845fe1c7f012"
agent: tekton
---

# Implementation — AUT-208

## Resumen

`observe_kaizen_friction_cluster` acepta el objeto del clúster en forma **plana** (contrato `route_domain_core` L2379–2382) y en forma **envuelta** `{ "payload": {…} }`, con fail-closed sobre no-objeto y `friction_code`. Sin mutar el router genérico ni la suscripción.

## Cambios por superficie

### L1 — `resolve_cluster_payload` (AC-1 / D1–D2)

Helper privado en `telemetry_reactive.rs` (no altera `payload_obj` global):

1. `payload` presente y no-objeto → `Err("payload debe ser objeto")`
2. `payload` objeto → usarlo
3. sin clave `payload` y `inputs` objeto → forma plana router
4. resto → mismo error

### L2 — Handler observe (AC-1 / D3)

`observe_kaizen_friction_cluster` usa `resolve_cluster_payload` + chequeo `friction_code` + `write_cluster_attestation` inalterado (solo `.SddIA/telemetry/clusters/`).

### L3 — Vacunas `aut208_*` (AC-3)

| ID | Test | Expectativa |
|----|------|-------------|
| T-FLAT-1 | `aut208_t_flat_1_observe_accepts_flat_router_inputs` | success + attestation clusters |
| T-WRAP-1 | `aut208_t_wrap_1_observe_accepts_wrapped_payload` | success + attestation |
| T-FAIL-1 | `aut208_t_fail_1_rejects_non_object_payload` | `payload debe ser objeto` |
| T-FAIL-2 | `aut208_t_fail_2_rejects_missing_friction_code` | `friction_code requerido` |
| T-E2E-1 | `aut208_t_e2e_1_evaluate_flat_dispatch_observe_no_dlq` | evaluate + observe plano; DLQ inmutable |

Oráculo esperado:

```text
sddia-qa run-cargo-test -- -p execute-process --lib aut208
```

## Paths

- `SddIA/engine/execute-process/src/engine/telemetry_reactive.rs`
- `docs/fixes/aut-208-argos-friction-cluster-payload-fix/{implementation,execution}.md`

## Fuera de alcance (sin tocar)

- `route_domain_core.rs` productivo, `actions.rs`, subscriptions, `telemetry_session_close.rs`
- Desindexar `dlq-kaizen-alerts.json` (**AUT-188**)
- Semillas `docs/todos/`
