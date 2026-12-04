---
feature_name: aut-165-telemetry-rollup-w3-reactive
created: "2026-12-04"
process: feature
purpose: Blueprint mecanizable — explotación reactiva EDA del rollup ProcessExecutionTelemetry (cards post-merge, rollup de jornada, alarma clúster fricción) sin cron ni Linear fuera de forge-pbi
base: main
scope: Session_Closed + Kaizen_Friction_Cluster_Detected; suscriptores PullRequest_Merged/Session_Closed; evaluador clúster vía KaizenSignalSinkPort; cards/rollups bajo telemetryRoot; gates anemia/EDA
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

# Especificación técnica — aut-165-telemetry-rollup-w3-reactive (`AUT-165`)

Laudos bloqueados: `L-EVENTS`..`L-SCOPE` (`clarify.md`). Esta spec fija nombres, firmas, layouts, buses y oráculos; **no** reabre el laudo.

## 0. Inventario de evidencia (pre-blueprint)

| Hecho | Evidencia |
|-------|-----------|
| Crate Ola 2 + sink reservado | `SddIA/engine/sddia-telemetry-rollup/` — `KaizenSignalSinkPort` / `FakeKaizenSignalSink`; `TelemetryRollupEngine::run` con `RollupQuery::{ByTrackerRef,ByWindow}`; adapters `ledger_fs` / `stdout_json` / `system_clock` |
| CLI rollup | `sddia-qa telemetry-rollup --tracker-ref\|(--since/--until) --json` |
| `paths.telemetryRoot` | `SddIA/core/cumulo.paths.json` `version 1.15.0` → `.SddIA/telemetry/` |
| Ledger hoy | `.SddIA/telemetry/executions/` existe; **sin** `cards/` ni `rollups/` |
| `PullRequest_Merged` sin telemetría | `SddIA/events/domain/pull-request-merged.md`; `event-domain-subscriptions.json` → `tracker-stamp`, `iota-immutable-publisher`, `notify-humanized-pr-merged` |
| `Session_Closed` / `Kaizen_Friction_Cluster_Detected` ausentes | `SddIA/events/domain/` sin esos `.md` |
| `Kaizen_Alert_Required` → único `materialize-kaizen-alert-doc` | `kaizen-alert-required.md` + suscripción dominio |
| Telemetría REF | `event-telemetry-subscriptions.json` → `radamanto-batch`, `telemetry-compliance-audit` (sin evaluador clúster) |
| Audits en ciclo (no post-merge) | `llm_interaction_audit.rs` escribe `docs/audits/<ITEM>.md` durante el ciclo |
| Despacho / SSE | `SddIA/daemons/event-watcher`; `kalma2-bridge` (`text/event-stream`) |
| Alta eventos | `process:event-creator` / `entity-manager` (`entity_class: event`); uuid vía `crypto-broker` |
| Aduanas | `gate-entity-no-anemia`; `audit-eda-coverage --scan` |
| Baseline citado | `origin/main` @ `df9ecdab` (semilla); árbol de trabajo incluye AUT-164 implementado |

## 1. Eventos de dominio (`AC-EVENTS` / `L-EVENTS`)

Alta **exclusiva** vía `entity-manager` → `event-creator` (familia `domain`). UUID v4 RFC 4122 en cabecera `uuid` de la Clase y en cada instancia `event_id` (emisión). **Prohibido** inventar uuid/hash en forja manual; minteo `crypto-broker`.

### 1.1 `Session_Closed`

| Campo Clase | Valor |
|-------------|-------|
| Archivo | `SddIA/events/domain/session-closed.md` |
| `name` | `session-closed` |
| `event_type` | `Session_Closed` |
| `event_family` | `domain` |
| `version` | `1.0.0` |
| `contract` | `events-contract` vigente (p. ej. `v1.1.0` / alinear a repo) |
| `context` | contexto RBAC válido (p. ej. `ecosystem-evolution` o el laudo Cerbero aplicable a cierre de sesión) |
| `capabilities` | incluir `session_closed` |
| `dlt_audit_scope` | `local_only` (default) |

#### Payload ECST

| Rol | Campos |
|-----|--------|
| REQUIRED | `session_id` (string), `closed_at_utc` (ISO8601 UTC), `since_utc` (ISO8601 UTC) |
| OPTIONAL | `emitter_channel` (`vertex`\|`tormentosa`\|`kalma2`), `correlation_id` eco |
| FORBIDDEN | `hash_signature`; paths absolutos; payloads de Linear |

Regla: `since_utc <= closed_at_utc`. Si se viola → rechazo ECST / DLQ del emisor (no materializar rollup).

#### Emisor autorizado

- Acción nueva **`emit-session-closed-event`** (gobernada; invocable por Vértice Biológico / Tormentosa / Kalma2 vía runtime). Publica `eda://domain/{event_id}` con `EventManagerPort::publish_ecst`.

#### Suscripciones (obligatorio ≥1 — `orphan_count: 0`)

| Suscriptor | Agente | Intent |
|------------|--------|--------|
| `materialize-telemetry-session-rollup` | cumulo (o tekton si el CR del repo sitúa I/O telemetría ahí) | Rollup ventana → `.SddIA/telemetry/rollups/<YYYY-MM-DD>.json` |

SSOT: `SddIA/core/event-domain-subscriptions.json` clave `Session_Closed`.

### 1.2 `Kaizen_Friction_Cluster_Detected`

| Campo Clase | Valor |
|-------------|-------|
| Archivo | `SddIA/events/domain/kaizen-friction-cluster-detected.md` |
| `name` | `kaizen-friction-cluster-detected` |
| `event_type` | `Kaizen_Friction_Cluster_Detected` |
| `event_family` | `domain` |
| `version` | `1.0.0` |
| `capabilities` | incluir `kaizen_friction_cluster_detected` |
| `dlt_audit_scope` | `local_only` |

#### Payload ECST

| Rol | Campos |
|-----|--------|
| REQUIRED | `friction_code` (string; enum FrictionCode SCREAMING o `UNCLASSIFIED`+contexto), `occurrences` (u64), `window_hours` (u64), `execution_ids` (array string), `tracker_refs` (array string; puede vacío), `threshold` (u64) |
| OPTIONAL | `raw_code` (si `UNCLASSIFIED`), `window_started_at_utc`, `window_ended_at_utc`, `dedupe_key` |
| FORBIDDEN | `hash_signature`; campos Linear (`issue_id`, …); `alert_justification` de `Kaizen_Alert_Required` |

#### Emisor autorizado

- Acción/handler **`evaluate-telemetry-friction-cluster`** (composition root del suscriptor telemetry; ver §4). Emite tras evaluación positiva + dedupe.

#### Suscripciones — **prohibido** `materialize-kaizen-alert-doc`

| Suscriptor | Agente | Intent |
|------------|--------|--------|
| `observe-kaizen-friction-cluster` | argos (preferente) o cumulo | Fail-soft: atestación efímera bajo `.SddIA/telemetry/clusters/` y/o poke Telegram; **cero** Linear; **cero** emisión `Kaizen_Alert_Required` |

Escalada a backlog **solo** por `forge-pbi` (humano / Tormentosa) — fuera de este fan-out.

### 1.3 Gates post-alta

| Gate | Expectativa |
|------|-------------|
| `sddia-qa gate-entity-no-anemia --json` | `result.violation_count: 0` (o `ok: true` / exit 0) |
| `sddia-qa audit-eda-coverage --scan --json` (o flag vigente) | `orphan_count: 0` para las dos Clases nuevas |
| Índices | Filas en `SddIA/events/domain/index.md` |

## 2. Paths Cúmulo (`L-PATHS`)

Resolver **solo** vía `paths.telemetryRoot` (`.SddIA/telemetry/`). Layout canónico:

```text
.SddIA/telemetry/
  executions/…                 # Ola 1 (lectura)
  cards/<ITEM>.json            # ficha post-merge (ITEM = tracker_ref normalizado)
  rollups/<YYYY-MM-DD>.json    # jornada (día UTC de closed_at_utc)
  clusters/<dedupe_key>.json   # atestación/dedupe efímera (opcional pero recomendada)
  friction-cluster-state.json  # ledger dedupe opcional consolidado (alternativa a N ficheros)
```

Aditivo opcional en `cumulo.paths.json` `paths` (si se tipa explícito; default = join `telemetryRoot`):

```json
"telemetryCardsRel": "cards/",
"telemetryRollupsRel": "rollups/",
"telemetryClustersRel": "clusters/"
```

Bump documental de `version` del cumulo según política del repo. **Prohibido** hardcodear rutas fuera de resolución Cúmulo.

`<ITEM>`: `tracker_ref` del payload `PullRequest_Merged` sanitizado a nombre de fichero seguro (alfanum + `-`/`_`; rechazar `..` / separadores). Si `tracker_ref` ausente o vacío → **skip** suscriptor (no error duro; DA-5 fail-soft).

## 3. Suscriptor `PullRequest_Merged` — ficha termodinámica (`AC-PR-CARD` / `L-PR-CARD`)

### 3.1 Alta de suscripción

Añadir en `event-domain-subscriptions.json` → `PullRequest_Merged` (sin remover los tres existentes):

```json
{
  "agent": "cumulo",
  "action": "materialize-telemetry-item-card",
  "intent": "AUT-165: rollup --tracker-ref → .SddIA/telemetry/cards/<ITEM>.json; sin docs/audits/ post-merge."
}
```

Actualizar tabla **Suscripciones** en `pull-request-merged.md` (bump patch de Clase si la política lo exige).

### 3.2 Acción `materialize-telemetry-item-card`

| Pieza | Valor |
|-------|-------|
| Doc | `SddIA/actions/materialize-telemetry-item-card.md` |
| Handler | Nativo fino (preferente fuera de `execute-process/src/` agregación; si el CR histórico obliga handler en engine, **solo** wire: parse payload → invocar crate → FS card) |
| Cálculo | `TelemetryRollupEngine::run(RollupQuery::ByTrackerRef { tracker_ref })` |
| Output | Nuevo adapter **`CardFsRollupOutput`** (o `RollupOutputPort` parametrizado) escribe JSON del `ItemRollupReportDto` en `telemetryRoot/cards/<ITEM>.json` (atomic temp+rename) |
| `docs/audits/` | **Prohibido** leer/escribir desde este suscriptor |
| Git / push | **Prohibido** `git add`/`commit`/`push` a `main`; el artefacto es efímero DA-2 bajo `.SddIA/` → `git status` de árbol versionado permanece limpio respecto a cards |

Semántica DA-5: fire-and-forget; fallo → `failed` + DLQ estándar; no bloquea IOTA ni notify.

### 3.3 Oráculo integración

1. Fixture ledger con ejecuciones `tracker_ref` resoluble.
2. Emitir / simular fan-out `PullRequest_Merged` con ese `tracker_ref`.
3. Assert: existe `.SddIA/telemetry/cards/<ITEM>.json` con shape ítem (runs/rework/llm coverage Filtro A).
4. Assert: ningún path bajo `docs/audits/` tocado por el suscriptor.
5. Assert: working tree Git de paths versionados sin cambios atribuibles al suscriptor (`git status` limpio en lo concerniente a audits/código — cards bajo `.SddIA/` no versionadas).

## 4. Suscriptor `Session_Closed` — rollup de jornada (`AC-SESSION` / `L-SESSION`)

### 4.1 Acción `materialize-telemetry-session-rollup`

| Pieza | Valor |
|-------|-------|
| Doc | `SddIA/actions/materialize-telemetry-session-rollup.md` |
| Query | `RollupQuery::ByWindow { since_utc, until_utc: closed_at_utc }` |
| Output | Adapter **`DailyRollupFsOutput`** → `telemetryRoot/rollups/<YYYY-MM-DD>.json` donde fecha = día UTC de `closed_at_utc` |
| Shape | `WindowRollupReportDto` (contrato Ola 2 / MAN-47 bloque D) + eco `session_id` en envelope wrapper opcional |

Wrapper JSON estable recomendado:

```json
{
  "session_id": "…",
  "since_utc": "…",
  "closed_at_utc": "…",
  "report": { /* WindowRollupReportDto */ }
}
```

Claves ordenadas; doble materialización misma ventana+ledger → byte-idéntico (`AC-SESSION` estable).

### 4.2 Consumidores

- Tormentosa (Fin de Jornada): lee el JSON de rollups (fuera de alcance implementar UI).
- Kalma2: `kalma2-bridge` SSE puede proyectar notificación de disponibilidad del fichero (wire mínimo opcional; no rediseñar bridge). Si no hay wire SSE en esta ola, documentar gap residual en `implementation.md` — el AC exige el JSON válido, no el fan-out SSE completo.

### 4.3 Emisor `emit-session-closed-event`

Acción indexada; inputs = payload REQUIRED. Sin cron. Invocable desde canal humano / Tormentosa / Kalma2.

## 5. Alarma reactiva de clúster (`AC-CLUSTER` / `AC-NO-LINEAR` / `L-CLUSTER` / `L-NO-LINEAR`)

### 5.1 Punto de disparo (sin cron)

Evaluación **al ingerir** cada `ProcessExecutionTelemetry` vía peaje tipado ya materializado en ledger + `Raw_Execution_Finished`:

Añadir suscriptor en `event-telemetry-subscriptions.json` → `Raw_Execution_Finished`:

```json
{
  "agent": "cumulo",
  "action": "evaluate-telemetry-friction-cluster",
  "intent": "AUT-165: ventana deslizante friction_code; emite Kaizen_Friction_Cluster_Detected vía KaizenSignalSinkPort."
}
```

**Prohibido** timers del sistema / cron / sleep-polling. Despacho solo `event-watcher`.

### 5.2 Lógica en crate (MAN-30 / `L-THIN` / `AC-THIN`)

Nueva API en `sddia-telemetry-rollup` (núcleo puro; sin FS/SystemTime):

```rust
pub struct FrictionClusterConfig {
    pub threshold: u64,       // default 3
    pub window_hours: u64,    // default 24
}

pub struct FrictionClusterHitDto {
    pub friction_code: String,
    pub raw_code: Option<String>,
    pub occurrences: u64,
    pub threshold: u64,
    pub window_hours: u64,
    pub execution_ids: Vec<String>,
    pub tracker_refs: Vec<String>,
    pub window_started_at_utc: String,
    pub window_ended_at_utc: String,
    pub dedupe_key: String,
}

pub trait FrictionClusterDedupePort: Send + Sync {
    fn already_emitted(&self, dedupe_key: &str) -> Result<bool, FrictionClusterError>;
    fn mark_emitted(&self, dedupe_key: &str, hit: &FrictionClusterHitDto) -> Result<(), FrictionClusterError>;
}

impl<S, O, C, K> TelemetryRollupEngine<S, O, C, K> /* o struct hermano FrictionClusterEngine */ {
    pub fn evaluate_friction_clusters(
        &self,
        anchor_finished_at_utc: &str,
        cfg: &FrictionClusterConfig,
        dedupe: &dyn FrictionClusterDedupePort,
    ) -> Result<Vec<FrictionClusterHitDto>, RollupError>;
}
```

Algoritmo cerrado:

1. `source.load_executions()`.
2. Ventana deslizante: `finished_at_utc ∈ (anchor - window_hours, anchor]` (ancla = `finished_at_utc` del registro ingerido; parseo RFC3339).
3. Por cada `friction_code.code` (y `raw_code` si `UNCLASSIFIED`): contar apariciones en `friction_codes[]` de corridas en ventana; acumular `execution_ids` / `tracker_refs` únicos (orden: first-seen).
4. Si `occurrences >= threshold`:
   - `dedupe_key = "{friction_code}|{window_started_at_utc}|{window_ended_at_utc}"` (o hash canónico estable de esos campos; documentar en implementation).
   - Si `dedupe.already_emitted` → **no** emitir (cubre 4.ª ocurrencia).
   - Else → construir `FrictionClusterHitDto`; `kaizen.emit_signal(KaizenRollupSignalDto { kind: "Kaizen_Friction_Cluster_Detected", payload: <json hit> })`; `dedupe.mark_emitted`.
5. Tests: 3× mismo código / 24 h → 1 señal; 2× → 0; 3.ª fuera de ventana → 0; 4.ª misma ventana → sigue 1.

Default config: `threshold=3`, `window_hours=24`. Configurable vía fichero bajo `.SddIA/telemetry/friction-cluster-config.json` (opcional) leído **solo** en composition root — no muta umbrales AUT-158/159.

### 5.3 Composition root — sink y dedupe

| Adapter | Rol |
|---------|-----|
| `DomainEventKaizenSignalSink` | Traduce `emit_signal` → `EventManagerPort::publish_ecst` dominio `Kaizen_Friction_Cluster_Detected` (UUIDv4 `event_id`) |
| `FsFrictionClusterDedupe` | Estado bajo `telemetryRoot/clusters/` o `friction-cluster-state.json` |
| `FakeKaizenSignalSink` / `FakeFrictionClusterDedupe` | Tests in-memory |

**Prohibido** en este camino:

- Llamar `linear-tracker-adapter`.
- Emitir o suscribir hacia `Kaizen_Alert_Required` / `materialize-kaizen-alert-doc`.
- Agregar agregación en `SddIA/engine/execute-process/src/` (MAN-30): el peaje **no** calcula clústeres; solo el suscriptor telemetry invoca el crate.

### 5.4 Observador dominio (`AC-NO-LINEAR`)

`observe-kaizen-friction-cluster`: materializa atestación efímera y/o Telegram fail-soft. Test: spy/mock — **cero** invocaciones `linear-tracker-adapter`; **cero** publicaciones `Kaizen_Alert_Required`.

## 6. Extensiones crate / CLI (`AC-THIN`)

| Cambio | Notas |
|--------|-------|
| `adapters/card_fs.rs`, `adapters/daily_rollup_fs.rs`, `adapters/friction_dedupe_fs.rs`, `adapters/domain_kaizen_sink.rs` (sink puede vivir en action handler si prefiere no acoplar EventManager al crate) | I/O fuera de `engine/` |
| Módulo `engine/friction_cluster.rs` | Lógica pura |
| `testing/fake_friction_dedupe.rs` | |
| CLI opcional | `sddia-qa telemetry-rollup` **sin** obligación de nuevos flags en esta ola; evaluación clúster es EDA-first. Si se añade flag lab `--evaluate-friction-cluster`, documentarlo; no es AC bloqueante |

**Prohibido**: depender de `execute-process` desde el núcleo rollup; fila nueva en `tools/index.md` salvo necesidad real de cápsula (preferir acciones + handlers existentes).

## 7. Filtro A / DA-2 / DA-5 (`AC-ALIGN` / `L-LLM` / `L-DA5`)

| Norma | Aplicación |
|-------|------------|
| Filtro A | Cards y rollups heredan `llm_usage` Ola 2: solo `provider_reported` + `coverage`; nunca estimaciones |
| DA-2 | Estado efímero solo bajo `.SddIA/telemetry/`; no cron |
| DA-5 | Suscriptores fire-and-forget; fail-soft + DLQ; sin polling |
| Higiene `main` | Sin escritura post-merge a `docs/audits/`; sin push directo a `main` |

## 8. Oráculos mecánicos

| ID | Criterio | Oráculo |
|----|----------|---------|
| AC-EVENTS | Clases + uuid v4; anemia 0; EDA orphan 0 | `gate-entity-no-anemia --json`; `audit-eda-coverage --scan`; presencia `.md` + filas index + claves suscripción |
| AC-PR-CARD | Merge + tracker → card; main limpio; sin audits post-merge | Test integración suscriptor + assert FS + assert no touch `docs/audits/` |
| AC-SESSION | Session_Closed → rollup diario estable | Test integración + doble run byte-eq |
| AC-CLUSTER | 3→1; 2/out-window→0; 4.ª no duplica | `cargo test -p sddia-telemetry-rollup` table-driven + fake sink/dedupe |
| AC-NO-LINEAR | Sin Linear ni `Kaizen_Alert_Required` | Test spy adapter + grep suscripciones (clúster ≠ materialize-kaizen-alert-doc) |
| AC-THIN | Cero agregación nueva en `execute-process/src/` | Diff gate MAN-30; lógica en crate |
| AC-ALIGN | Sin cron; Filtro A; DA-5 | Revisión blueprint + tests; ausencia timers |

Captura en rojo previa a materialización productiva: `docs/features/aut-165-telemetry-rollup-w3-reactive/oracle-red.log` (`KZ-PRM-01`) — ausencia de eventos/suscriptores/cards/rollups/evaluación clúster.

## 9. Documentación de fase

Ya materializados: `clarify.md`, `objectives.md`. Esta `spec.md` + `plan.md` completan Diseño de Blueprint. Sin `*.json` paralelos de fase bajo `persist_ref`. **No** reescribir `_agent_handoff.md`.

## 10. Fuera de alcance (reafirmado)

- Rediseñar `materialize-kaizen-alert-doc` / contrato `Kaizen_Alert_Required`.
- Síntesis causal / watermark / LanceDB de `evolution-audit` (MAN-47; solo consume rollups).
- Mutar umbrales AUT-158 / AUT-159.
- Agregación nueva bajo `SddIA/engine/execute-process/src/`.
- Push directo a `main` o proyección post-merge a `docs/audits/`.
- Semillas `docs/todos/` (solo `agent:cumulo` / `Kaizen_Alert_Required` — y esta alarma **no** dispara ese camino).
- Reabrir laudos Mayeuta `L-EVENTS`..`L-SCOPE`.
