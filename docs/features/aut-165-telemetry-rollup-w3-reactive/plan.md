---
feature_name: aut-165-telemetry-rollup-w3-reactive
created: "2026-12-04"
process: feature
purpose: Blueprint de ejecución Ola 3 — eventos Session_Closed / Kaizen_Friction_Cluster_Detected + suscriptores reactivos cards/rollups/clúster sin cron ni Linear
phases:
  - ola0-red-oracles-and-hermetic-baseline
  - forge-domain-events-and-subscriptions
  - crate-friction-cluster-and-fs-outputs
  - wire-subscribers-emitters-eda
  - integration-gates-close
branch_name: feat/aut-165-telemetry-rollup-w3-reactive
persist_ref: docs/features/aut-165-telemetry-rollup-w3-reactive
tracker_ref: AUT-165
document_id: PBI-CORE-TELEMETRY-ROLLUP-W3-REACTIVE
depends_on:
  - AUT-164
related:
  - MAN-30
  - MAN-47
  - AUT-158
  - AUT-159
execution_id: "a5347a54-d8c7-4ba6-b98a-ec37c0d43e76"
refinement_execution_id: "b01cd7e9-ea2c-48c0-85ed-0ec6766a08e6"
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Plan — aut-165-telemetry-rollup-w3-reactive (`AUT-165`)

Blueprint alineado a `spec.md` y laudos `L-EVENTS`..`L-SCOPE`. Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md`.

## Fases declarativas

```yaml
phases:
  - id: ola0_red_oracles
    name: "Ola 0 — baseline hermético y oráculos en rojo"
    intent: "Registrar baseline limpio y capturar fallo esperado AC-EVENTS..AC-ALIGN en oracle-red.log antes de genoma productivo (eventos/suscriptores/cards/rollups ausentes)."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: forge_events_subs
    name: "Forja Clases dominio + suscripciones + índices"
    intent: "entity-manager/event-creator: Session_Closed y Kaizen_Friction_Cluster_Detected (uuid v4); filas domain/index; claves en event-domain-subscriptions; añadir suscriptor PullRequest_Merged; suscriptor Raw_Execution_Finished en event-telemetry-subscriptions; cumulo paths opcionales cards/rollups/clusters."
    delegates_to: ["agent:tekton", "agent:cumulo"]
  - id: crate_cluster_outputs
    name: "Crate — friction cluster + adapters FS card/rollup/dedupe"
    intent: "evaluate_friction_clusters + FrictionClusterDedupePort; CardFs/DailyRollup adapters; tests 3→1 / 2→0 / fuera ventana / no-dupe 4.ª; Fake sink captura; cero FS en engine/."
    delegates_to: ["agent:tekton"]
  - id: wire_eda_actions
    name: "Acciones + composition root EDA"
    intent: "emit-session-closed-event; materialize-telemetry-item-card; materialize-telemetry-session-rollup; evaluate-telemetry-friction-cluster; observe-kaizen-friction-cluster; DomainEventKaizenSignalSink; wire fail-soft DA-5."
    delegates_to: ["agent:tekton"]
  - id: integration_gates_close
    name: "Integración + gates + cierre documental"
    intent: "AC-PR-CARD/AC-SESSION/AC-NO-LINEAR verdes; gate-entity-no-anemia 0; audit-eda-coverage orphan 0; sin docs/audits post-merge; sin execute-process agregación; implementation/execution/validacion; Git skill:git-manager."
    delegates_to: ["agent:tekton", "agent:argos"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0 (Ola 0)** | Baseline hermético (evidencia `skill:git-manager`); oráculos: ausencia `session-closed.md` / `kaizen-friction-cluster-detected.md`; sin claves suscripción; sin `cards/`/`rollups/`; capturar rojo en `oracle-red.log` **antes** de forja productiva. | AC-EVENTS..AC-ALIGN |
| **T1** | Forjar Clases vía `entity-manager`/`event-creator` (uuid+hash `crypto-broker`); actualizar `events/domain/index.md`; `event-domain-subscriptions.json` (`Session_Closed`, `Kaizen_Friction_Cluster_Detected`, + entrada `PullRequest_Merged`); `event-telemetry-subscriptions.json` (+ `evaluate-telemetry-friction-cluster`); opcional tipado paths en `cumulo.paths.json`; docs Clase `pull-request-merged.md` tabla suscriptores. | AC-EVENTS (parcial) |
| **T2** | `friction_cluster.rs` + config default 3/24h; dedupe port + fakes; adapters `card_fs` / `daily_rollup_fs` / dedupe FS; suite table-driven AC-CLUSTER; sink no invocado en rollup ítem/ventana feliz (regresión AUT-164). | AC-CLUSTER, AC-THIN (crate), parcial SESSION/PR |
| **T3** | Acciones md + handlers composition: emit Session_Closed; materialize card/rollup; evaluate cluster (lee ledger, llama crate, publica dominio vía sink); observe cluster (atestación/Telegram, **sin** Linear); index acciones. | AC-PR-CARD, AC-SESSION, AC-NO-LINEAR (wire) |
| **T4** | Tests integración card/session; spy Linear/`Kaizen_Alert_Required`; `gate-entity-no-anemia --json` → 0 violaciones; `audit-eda-coverage --scan` → `orphan_count: 0`; diff sin agregación nueva en `execute-process/src/`; `implementation.md` / `execution.md`; Argos `validacion.md`; Git `skill:git-manager`; sin semillas `docs/todos/`. | AC-EVENTS, AC-PR-CARD, AC-SESSION, AC-NO-LINEAR, AC-THIN, AC-ALIGN |

## Oráculos por ola

| Momento | Comando / prueba | Expectativa |
|---------|------------------|-----------|
| Ola 0 (rojo) | Ausencia eventos/paths/suscriptores; tests clúster inexistentes | fallo documentado → `oracle-red.log` |
| Post T1 | Presencia `.md` Clases; JSON suscripciones; index | artefactos genómicos presentes |
| Post T2 | `cargo test -p sddia-telemetry-rollup` | verde; AC-CLUSTER table-driven |
| Post T3 | Fan-out simulado / lab EDA local | card + rollup + 1 evento clúster |
| Post T4 | Gates anemia + EDA coverage; spy Linear; diff MAN-30 | `violation_count: 0`; `orphan_count: 0`; sin Linear/Alert_Required; sin agregación en execute-process |
| Cierre | `validacion.md` Argos | ok |

## Orden y dependencias

```text
T0 → T1 → T2 → T3 → T4
```

- `T1` debe existir como Clases+suscripciones antes de cablear handlers (orphan gate).
- `T2` puede avanzar en paralelo tras T0 si los nombres de DTO están fijados en `spec.md`; integrar con T1 antes de T3.
- `T3` depende de engine clúster + Clases publicables.
- `T4` solo tras T3 verde.
- Prerrequisito: **AUT-164** (`sddia-telemetry-rollup` + `KaizenSignalSinkPort`) en el árbol.
- AUT-158/159: fuentes `PROCESS_FRACTURED_*` en ledger — **no** mutar configs.
- MAN-47: consumidor de `rollups/` — no implementar ETL aquí.

## Invariantes de ejecución

- Materialización de artefactos del piloto **solo** vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager` (sin bypass raw destructivo).
- KM / `docs/todos/`: solo `agent:cumulo` o evento `Kaizen_Alert_Required` — **esta** alarma no los genera.
- No reabrir `L-EVENTS`..`L-SCOPE`; Filtro A absoluto.
- Oráculo mecánico en rojo en Ola 0 antes de cambios productivos (`KZ-PRM-01`).
- Cero lógica de agregación nueva en `SddIA/engine/execute-process/src/` (MAN-30).
- `Kaizen_Friction_Cluster_Detected` **no** suscribe `materialize-kaizen-alert-doc`.
- Sin cron / timers; despacho `event-watcher`; DA-5 + DLQ.
- Higiene `main`: cards solo bajo `.SddIA/telemetry/`; sin `docs/audits/` post-merge; sin push directo a `main`.
