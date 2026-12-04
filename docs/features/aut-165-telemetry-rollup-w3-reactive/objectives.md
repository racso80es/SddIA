---
feature_name: aut-165-telemetry-rollup-w3-reactive
created: "2026-12-04"
process: feature
branch_name: feat/aut-165-telemetry-rollup-w3-reactive
persist_ref: docs/features/aut-165-telemetry-rollup-w3-reactive
document_id: PBI-CORE-TELEMETRY-ROLLUP-W3-REACTIVE
tracker_ref: AUT-165
depends_on:
  - AUT-164
related:
  - MAN-30
  - MAN-47
  - AUT-158
  - AUT-159
execution_id: "a5347a54-d8c7-4ba6-b98a-ec37c0d43e76"
refinement: refined
refinement_execution_id: "b01cd7e9-ea2c-48c0-85ed-0ec6766a08e6"
project_slug: core
wave: ola-3
---

# Objetivos — aut-165-telemetry-rollup-w3-reactive

## Objetivo

Explotar el rollup determinista de la Ola 2 (`sddia-telemetry-rollup` / `KaizenSignalSinkPort`, `AUT-164`) de forma **reactiva y dirigida por eventos, sin cron**: consolidar la ficha termodinámica del ítem al fusionarse su PR, materializar el resumen de jornada al cerrar sesión (`Session_Closed`) y alertar clústeres de fricción repetidos (`Kaizen_Friction_Cluster_Detected`) sin crear issues en Linear fuera de flujos gobernados (`forge-pbi`).

## Alcance

1. **Eventos nuevos** (UUIDv4 RFC 4122; alta vía `entity-manager`; `gate-entity-no-anemia` `violation_count: 0`; `audit-eda-coverage --scan` `orphan_count: 0`):
   - `Session_Closed` (familia `domain`) — emisor: acción gobernada (Vértice Biológico / Tormentosa / Kalma2). Payload: `session_id`, `closed_at_utc`, `since_utc`.
   - `Kaizen_Friction_Cluster_Detected` (familia `domain`) — payload: `friction_code`, `occurrences`, `window_hours`, `execution_ids[]`, `tracker_refs[]`, `threshold`.
2. **Suscriptor `PullRequest_Merged`** (higiene de `main`) — rollup `--tracker-ref` → solo `.SddIA/telemetry/cards/<ITEM>.json` vía `cumulo.paths.json`. Sin escritura post-merge a `docs/audits/`; sin push directo a `main`; `git status` limpio tras el suscriptor.
3. **Suscriptor `Session_Closed`** — rollup compacto `since_utc..closed_at_utc` → `.SddIA/telemetry/rollups/<YYYY-MM-DD>.json`; consumo Tormentosa / Kalma2 (`kalma2-bridge` SSE).
4. **Alarma reactiva** — al ingerir cada `ProcessExecutionTelemetry`, vía `KaizenSignalSinkPort`: umbral default `>= 3` ocurrencias del mismo `friction_code` en `24 h` deslizantes; dedupe `(friction_code, ventana)`.
5. **Restricciones** — no Linear / no `materialize-kaizen-alert-doc` / no `Kaizen_Alert_Required` desde la alarma; agregación solo en `sddia-telemetry-rollup` (MAN-30); estado efímero bajo `.SddIA/telemetry/`; despacho `event-watcher`; Filtro A (`provider_reported` + coverage); DA-5 fire-and-forget + DLQ.

## Fuera de alcance

- Rediseñar `materialize-kaizen-alert-doc` / `Kaizen_Alert_Required`.
- Síntesis causal / watermark `evolution-audit` (MAN-47).
- Calibrar automáticamente umbrales AUT-158 / AUT-159.
- Agregación nueva en `SddIA/engine/execute-process/src/`.

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| AC-EVENTS | Eventos dados de alta con uuid v4; anemia `0`; EDA orphan `0`. |
| AC-PR-CARD | `PullRequest_Merged` + `tracker_ref` → card JSON; `main` limpio; sin `docs/audits/` post-merge. |
| AC-SESSION | `Session_Closed` → rollup diario JSON válido y estable. |
| AC-CLUSTER | 3× mismo `friction_code` / 24 h → 1 alarma; 2× o fuera de ventana → 0; 4.ª no duplica. |
| AC-NO-LINEAR | Alarma sin `linear-tracker-adapter` ni `Kaizen_Alert_Required`. |
| AC-THIN | Agregación en crate; cero lógica nueva en `execute-process/src/`. |
| AC-ALIGN | Sin cron; Filtro A / DA-2 / DA-5 / MAN-30. |

## Ley aplicada

- `features-documentation-pattern` — un `.md` por fase con frontmatter YAML mínimo.
- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
- Filtro A / DA-2 / DA-5: cero valores inventados; estado efímero bajo `.SddIA/telemetry/`; fire-and-forget + DLQ.
- MAN-30: suscriptores finos; agregación en `sddia-telemetry-rollup`.

## Dependencias

- [AUT-164](https://linear.app/oscar-perez/issue/AUT-164) — `sddia-telemetry-rollup` + `KaizenSignalSinkPort`.
- [AUT-158](https://linear.app/oscar-perez/issue/AUT-158) / [AUT-159](https://linear.app/oscar-perez/issue/AUT-159) — `PROCESS_FRACTURED_*`.
- [MAN-47](https://linear.app/oscar-perez/issue/MAN-47) — consumidor rollups de jornada.
- [MAN-30](https://linear.app/oscar-perez/issue/MAN-30) — crate fuera de `execute-process`.
- Rutas: `SddIA/core/cumulo.paths.json`, `SddIA/core/event-domain-subscriptions.json`, `SddIA/core/event-telemetry-subscriptions.json`, `SddIA/daemons/event-watcher`, `SddIA/events/domain/pull-request-merged.md`, `SddIA/events/domain/kaizen-alert-required.md`, `SddIA/engine/sddia-telemetry-rollup/`, `SddIA/engine/execute-process/src/engine/llm_interaction_audit.rs`, `SddIA/interfaces/kalma2-bridge/src/main.rs`, `.SddIA/telemetry/{cards,rollups}`.
