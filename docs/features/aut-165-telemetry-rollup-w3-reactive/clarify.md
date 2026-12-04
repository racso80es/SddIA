---
feature_name: aut-165-telemetry-rollup-w3-reactive
created: "2026-12-04"
purpose: Estabilización de requisitos — explotación reactiva del rollup ProcessExecutionTelemetry (AUT-165 / Ola 3)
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
refinement_execution_id: "b01cd7e9-ea2c-48c0-85ed-0ec6766a08e6"
phase: mayeuta-stabilization
agents: mayeuta
---

# Clarificación — aut-165-telemetry-rollup-w3-reactive

Semilla `PBI-CORE-TELEMETRY-ROLLUP-W3-REACTIVE` (AUT-165), refinada 2026-12-04. Este artefacto fija laudos de requisitos; no es blueprint de implementación.

## D0 — Problema

Ola 2 (`AUT-164`) entrega el agregador determinista `sddia-telemetry-rollup` y el contrato `KaizenSignalSinkPort` (inyectado, sin emisión en caminos felices). Falta la **capa reactiva dirigida por eventos** (sin cron): consolidar la ficha termodinámica del ítem al fusionarse su PR, materializar el resumen de jornada al cerrar sesión y alertar clústeres de fricción repetidos — sin crear issues en Linear fuera de flujos gobernados (`forge-pbi`). Hoy `PullRequest_Merged` solo suscribe `tracker-stamp`, `iota-immutable-publisher` y `notify-humanized-pr-merged` (sin telemetría); `Session_Closed` y `Kaizen_Friction_Cluster_Detected` **no** existen; `.SddIA/telemetry/` solo contiene `executions/` (faltan `cards/` y `rollups/`).

## D1 — Laudos

| Ref | Pregunta | Laudo |
|-----|----------|-------|
| **L-EVENTS** | ¿Qué eventos de dominio se forjan? | Alta vía `entity-manager` (familia `domain`, UUIDv4 RFC 4122 en `uuid` y en cada `event_id`): (1) `Session_Closed` — payload mínimo `session_id`, `closed_at_utc`, `since_utc`; emisor explícito: acción gobernada invocable por Vértice Biológico, Tormentosa o Kalma2. (2) `Kaizen_Friction_Cluster_Detected` — payload `friction_code`, `occurrences`, `window_hours`, `execution_ids[]`, `tracker_refs[]`, `threshold`. Gates: `gate-entity-no-anemia` → `violation_count: 0`; `audit-eda-coverage --scan` → `orphan_count: 0` (cada evento con ≥1 suscriptor). |
| **L-PR-CARD** | ¿Qué hace el suscriptor de `PullRequest_Merged`? | Nuevo suscriptor de telemetría (higiene de `main`): con `tracker_ref` resoluble invoca rollup `--tracker-ref` vía `sddia-telemetry-rollup` y escribe **solo** `.SddIA/telemetry/cards/<ITEM>.json` (ruta vía `SddIA/core/cumulo.paths.json` / `paths.telemetryRoot`). **Prohibido** escribir `docs/audits/` post-merge desde este suscriptor; la proyección a `docs/audits/<ITEM>.md` —si aplica— ocurre en la rama del PR antes del merge (`delivery-close-cycle` / `llm_interaction_audit.rs`). Prohibido push directo a `main`. Tras el suscriptor, `git status` de `main` queda limpio. |
| **L-SESSION** | ¿Qué hace el suscriptor de `Session_Closed`? | Materializa rollup JSON compacto de la ventana `since_utc..closed_at_utc` en `.SddIA/telemetry/rollups/<YYYY-MM-DD>.json` (fecha = día UTC de `closed_at_utc`). Consumible por Tormentosa (Fin de Jornada) y por Kalma2 vía `kalma2-bridge` (`text/event-stream` / SSE en `SddIA/interfaces/kalma2-bridge/src/main.rs`). Delegación de cálculo en `sddia-telemetry-rollup` (consulta por ventana). |
| **L-CLUSTER** | ¿Cuándo y cómo se dispara la alarma de fricción? | Evaluación **reactiva al ingerir cada** `ProcessExecutionTelemetry` (sin cron / sin timers del sistema) usando el ledger y `KaizenSignalSinkPort` (Ola 2). Disparo cuando el mismo `friction_code` alcanza umbral configurable (default `occurrences >= 3` en ventana deslizante de `24 h`). Deduplicación por clave `(friction_code, ventana)`: exactamente un `Kaizen_Friction_Cluster_Detected` por clúster; una 4.ª ocurrencia en la misma ventana **no** reemite. Estado efímero de dedupe solo bajo `.SddIA/telemetry/`. Despacho vía `SddIA/daemons/event-watcher`. |
| **L-NO-LINEAR** | ¿La alarma crea issues / docs Kaizen? | **No.** `Kaizen_Friction_Cluster_Detected` **no** se suscribe a `materialize-kaizen-alert-doc` (suscriptor legítimo exclusivo de `Kaizen_Alert_Required` en `event-domain-subscriptions.json`). Prohibido llamar a `linear-tracker-adapter` desde esta alarma. Escalada a backlog solo por `forge-pbi` con decisión humana o de Tormentosa. La alarma **no** emite `Kaizen_Alert_Required`. |
| **L-THIN** | ¿Dónde vive la lógica? | Suscriptores finos: delegan agregación en `sddia-telemetry-rollup`. **Prohibida** lógica de agregación nueva en `SddIA/engine/execute-process/src/` (`MAN-30`). Composition root de adaptadores I/O fuera del núcleo del crate. |
| **L-PATHS** | ¿Rutas canónicas? | Todo bajo `paths.telemetryRoot` (`.SddIA/telemetry/` en `cumulo.paths.json`): `cards/<ITEM>.json`, `rollups/<YYYY-MM-DD>.json`, ledger `executions/` (Ola 1). Sin paths hardcodeados fuera de resolución Cúmulo. Claves auxiliares de cards/rollups pueden añadirse a `cumulo.paths.json` si hace falta tipado explícito; default relativo a `telemetryRoot`. |
| **L-LLM** | ¿Cómo se reporta `llm_usage` (Filtro A)? | Ficha y rollup reportan `llm_usage` solo `provider_reported`, con `coverage` explícita; **nunca** estimaciones ni relleno de `unavailable`. Hereda L-LLM de AUT-164. |
| **L-DA5** | ¿Semántica de despacho? | Fire-and-forget (DA-5): sin polling ni esperas en el suscriptor; fallo fail-soft con DLQ estándar del bus. No bloquea el ciclo de negocio ni el merge. |
| **L-SCOPE** | ¿Qué queda fuera? | Rediseñar `materialize-kaizen-alert-doc` / `Kaizen_Alert_Required`; síntesis causal / watermark de `evolution-audit` (`MAN-47`); calibrar automáticamente umbrales de `AUT-158`/`AUT-159` (el rollup informa; no muta configuración). |

## D2 — Criterios observables

| ID | Criterio |
|----|----------|
| AC-EVENTS | `Session_Closed` y `Kaizen_Friction_Cluster_Detected` dados de alta con `uuid` v4; `gate-entity-no-anemia` `violation_count: 0`; `audit-eda-coverage --scan` `orphan_count: 0`. |
| AC-PR-CARD | Test integración: `PullRequest_Merged` con `tracker_ref` resoluble → `.SddIA/telemetry/cards/<ITEM>.json` con rollup del ítem; `git status` de `main` limpio; sin escritura a `docs/audits/` post-merge. |
| AC-SESSION | Test integración: `Session_Closed` → `.SddIA/telemetry/rollups/<fecha>.json` válido y estable (determinista sobre mismo ledger). |
| AC-CLUSTER | Test: 3 ejecuciones con el mismo `friction_code` en 24 h → exactamente un `Kaizen_Friction_Cluster_Detected`; 2 ejecuciones o la 3.ª fuera de ventana → ninguno; 4.ª en la misma ventana no duplica. |
| AC-NO-LINEAR | Test: la alarma no produce llamadas a `linear-tracker-adapter` ni emite `Kaizen_Alert_Required`. |
| AC-THIN | Cero lógica de agregación nueva en `execute-process/src/`; suscriptores delegan en `sddia-telemetry-rollup`. |
| AC-ALIGN | Sin cron; estado efímero solo bajo `.SddIA/telemetry/`; Filtro A / DA-2 / DA-5 / MAN-30. |

## D3 — Fuera de alcance

- Rediseño de `materialize-kaizen-alert-doc` o del contrato/suscripción de `Kaizen_Alert_Required`.
- Síntesis causal, LanceDB y watermark del proceso `evolution-audit` (MAN-47; solo consume rollups de jornada como tendencia).
- Mutar umbrales de silencio / hard cap (AUT-158) o `loop_detected` (AUT-159).
- Lógica de agregación nueva bajo `SddIA/engine/execute-process/src/`.
- Push directo a `main` o escritura post-merge en `docs/audits/`.

## D4 — Dependencias

- **AUT-164** — crate `sddia-telemetry-rollup` + `KaizenSignalSinkPort` / `FakeKaizenSignalSink` (presente bajo `SddIA/engine/sddia-telemetry-rollup/`).
- **AUT-158** / **AUT-159** — fuentes de `PROCESS_FRACTURED_*` que alimentan el clúster de fricciones.
- **MAN-47** — consumidor de rollups de jornada como tendencia.
- **MAN-30** — suscriptores finos; agregación en crate, no en `execute-process`.

## D5 — Evidencia verificada (Estabilización)

| Hecho | Evidencia |
|-------|-----------|
| `PullRequest_Merged` existe; sin suscriptor telemetría | `SddIA/events/domain/pull-request-merged.md`; `event-domain-subscriptions.json` → `tracker-stamp`, `iota-immutable-publisher`, `notify-humanized-pr-merged`. |
| `Session_Closed` / `Kaizen_Friction_Cluster_Detected` ausentes | `SddIA/events/domain/` sin esos `.md`. |
| `Kaizen_Alert_Required` → único `materialize-kaizen-alert-doc` | `SddIA/events/domain/kaizen-alert-required.md`; `event-domain-subscriptions.json`. |
| `telemetryRoot` + ledger | `cumulo.paths.json` `paths.telemetryRoot: ".SddIA/telemetry/"`; `.SddIA/telemetry/executions/` existe; **sin** `cards/` ni `rollups/` aún. |
| Crate Ola 2 + sink | `SddIA/engine/sddia-telemetry-rollup/` exporta `KaizenSignalSinkPort`; comentario «contrato reservado Ola 3». |
| Audits en ciclo (no post-merge) | `SddIA/engine/execute-process/src/engine/llm_interaction_audit.rs` escribe `docs/audits/<ITEM>.md` durante el ciclo. |
| Despacho / SSE | `SddIA/daemons/event-watcher`; `SddIA/interfaces/kalma2-bridge/src/main.rs` (`text/event-stream`). |
| Aduanas | `SddIA/tools/sddia-qa/src/gate_entity_no_anemia.rs`; `audit-eda-coverage --scan` en `sddia-qa/src/main.rs`. |
| Baseline citado | `origin/main` @ `df9ecdab` (semilla refinada). |
