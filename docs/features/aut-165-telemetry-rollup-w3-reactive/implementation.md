---
feature_name: aut-165-telemetry-rollup-w3-reactive
created: "2026-12-04"
process: feature
purpose: Materialización AUT-165 Ola 3 — genoma EDA + crate + handlers nativos execute-process
branch_name: feat/aut-165-telemetry-rollup-w3-reactive
persist_ref: docs/features/aut-165-telemetry-rollup-w3-reactive
tracker_ref: AUT-165
document_id: PBI-CORE-TELEMETRY-ROLLUP-W3-REACTIVE
execution_id: "a5347a54-d8c7-4ba6-b98a-ec37c0d43e76"
agent: tekton
phase: ejecucion
status: ok
norm_ref: features-documentation-pattern
---

# Implementation — aut-165-telemetry-rollup-w3-reactive (`AUT-165`)

## Resumen

Ola 3 reactiva completada en forja: eventos `Session_Closed` y `Kaizen_Friction_Cluster_Detected`, cinco acciones de telemetría, suscripciones domain/telemetry, extensión `sddia-telemetry-rollup` (clúster + adapters FS) y **wire fino** en `SddIA/engine/execute-process/src/engine/telemetry_reactive.rs` + `actions.rs` (sin agregación de negocio en orquestador).

## Artefactos

| Pieza | Ruta |
|-------|------|
| Handlers nativos | `execute-process/.../telemetry_reactive.rs` |
| Motor clúster | `sddia-telemetry-rollup/.../friction_cluster.rs` |
| Card / rollup / dedupe FS | `adapters/{card_fs,daily_rollup_fs,friction_dedupe_fs}.rs` |
| Eventos dominio | `events/domain/{session-closed,kaizen-friction-cluster-detected}.md` |
| Acciones | `actions/{emit-session-closed-event,materialize-telemetry-*,evaluate-*,observe-*}.md` |
| Suscripciones | `core/event-domain-subscriptions.json`, `event-telemetry-subscriptions.json` |
| Cúmulo | `cumulo.paths.json` 1.16.0 (`telemetry*Rel`) |
| Oráculo verde | `oracle-green.log` |

## Invariantes

- AC-PR-CARD: cards solo bajo `.SddIA/telemetry/cards/`; sin `docs/audits/` post-merge.
- AC-SESSION: rollups diarios deterministas bajo `.SddIA/telemetry/rollups/`.
- AC-NO-LINEAR: clúster sin `linear-tracker-adapter` ni `Kaizen_Alert_Required`.
- MAN-30: agregación en crate; execute-process solo despacho I/O.
- DA-2: entidades vía `entity-manager`; `.SddIA/telemetry/` efímero no versionado.

## Gap residual

- SSE `kalma2-bridge` para disponibilidad de rollup: no cableado (AC exige JSON válido, no fan-out SSE).