---
feature_name: aut-208-argos-friction-cluster-payload-fix
created: "2026-12-11"
process: bug-fix
phase: execution
branch_name: fix/aut-208-argos-friction-cluster-payload-fix
persist_ref: docs/fixes/aut-208-argos-friction-cluster-payload-fix
document_id: PBI-CORE-ARGOS-FRICTION-CLUSTER-PAYLOAD-FIX
tracker_ref: AUT-208
execution_id: "a4c12394-8e63-4810-b344-845fe1c7f012"
agent: tekton
verdict: executed
oracle_relay: ok
phases_closed:
  - workspace_init
  - design
  - execution
---

# Execution — AUT-208

## Materializado

| Superficie | Estado |
|------------|--------|
| `telemetry_reactive.rs` | L1–L3: `resolve_cluster_payload` + handler dual + vacunas `aut208_*` (5) |
| `implementation.md` / `execution.md` / `oracle-green.log` | cascada documental |
| `route_domain_core.rs` / `actions.rs` / subscriptions / `telemetry_session_close.rs` | **no mutados** (D1) |
| KA-TOR-01 | `41/41`, `stale_count: 0`, `success: true` tras resello testigos |

## Oráculos

```json
{"argv":["test","-p","execute-process","--lib","aut208"],"exit_code":0,"ok":true}
```

(`sddia-qa run-cargo-test --json -- -p execute-process --lib aut208` — `ok: true`)

## AC

- **AC-1:** T-FLAT-1, T-WRAP-1, T-FAIL-1, T-FAIL-2 en verde.
- **AC-2:** T-E2E-1 (evaluate → despacho plano → observe; snapshot DLQ sin mutación).
- **AC-3:** release `-p execute-process` con `-D warnings`; paridad binaria limpia.

## Veredicto

**executed** — oráculos Cerbero y KA-TOR-01 verificados en runtime IDE (saneamiento post-bloqueo kalma2).