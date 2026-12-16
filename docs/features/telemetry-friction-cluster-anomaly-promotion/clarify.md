---
feature_name: telemetry-friction-cluster-anomaly-promotion
created: "2026-12-16"
process: feature
purpose: "Clarificaciones y decisiones de estabilización para AUT-263 (convergencia clústeres/fracturas a pending_triage sin create_issue ciego en Linear)"
tracker_ref: AUT-263
execution_id: "1dd4b726-5f03-4b32-a11e-ed5e03a19993"
refined_exec_id: "ebda5898-8a5e-4727-810f-466e8a637b0e"
---

# Clarificaciones y Decisiones — AUT-263

## 1. Semilla sellada (Mayeuta `refine-item`)

- **Ítem:** `AUT-263` (`item_type: kaizen`, `process: feature`, `project_slug: core`, `effort_est: M`, `value_class: BLINDAJE`, `priority: high`, `depends_on: [AUT-262]`).
- **Veredicto `refine-item`:** `refined`, `open_questions: []`, sellado determinista en `EXEC: ebda5898-8a5e-4727-810f-466e8a637b0e`.
- **Base verificada:** `main @ 2a08ecfc` contiene ya el almacén `FsAnomalyStore`, el contrato `AnomalyRecord`/`AnomalyStatus::PendingTriage`/`anomaly_fingerprint` (`AUT-261`/`AUT-262`) y la clave `paths.telemetryAnomaliesRel` en Cúmulo.

## 2. Decisiones cerradas en estabilización

1. **Cortafuegos total contra `create_issue` automático en Linear:**
   - Tanto `materialize_fracture_pbi::run` (`System_Fracture_Detected`) como `materialize_ci_chronic_failure_pbi::run` (`CI_Chronic_Failure_Detected`) dejan de invocar `create_issue` / `list_issues` de oficio contra `linear-tracker-adapter` (y no materializan PBI automáticos en backlog); toda fractura converge al almacén `.SddIA/telemetry/anomalies/` con `severity: FrictionSeverity::Fracture` y `status: AnomalyStatus::PendingTriage`.
   - La promoción efectiva de una anomalía a PBI/issue queda estrictamente retenida hasta resolución explícita del operador (Ola 1B `PBI-4`).
2. **Alojamiento de la guarda de idempotencia Telegram por `fingerprint`:**
   - Se persiste directamente en el propio `AnomalyRecord` (`.SddIA/telemetry/anomalies/{stem}.json`) mediante el campo opcional `telegram_notified_at_utc: Option<String>` con `#[serde(default, skip_serializing_if = "Option::is_none")]`.
   - Justificación: evita ficheros sidecar en `anomalies/` que contaminarían futuros listados de triaje (`PBI-4`), reutiliza la escritura atómica y el límite `<= 128` B (`MAX_ANOMALY_FILENAME_BYTES`) ya garantizados por `FsAnomalyStore`, y mantiene compatibilidad hacia atrás con registros `AnomalyRecord` previos sin alterar el ledger histórico (`FrictionCodeEntryDto` / `PhaseTelemetryDto`).
3. **Precedencia de configuración de `FrictionClusterConfig`:**
   - Orden determinista con fallback seguro a defaults (`threshold = 3`, `window_hours = 24`):
     1. Parámetros en `inputs` / `inputs.payload` (`cluster_threshold`/`threshold`, `cluster_window_hours`/`window_hours`) si `> 0`.
     2. Variables de entorno `SDDIA_FRICTION_CLUSTER_THRESHOLD` y `SDDIA_FRICTION_CLUSTER_WINDOW_HOURS` si parsean como `u64 > 0`.
     3. Defaults canónicos (`3` y `24`).
4. **Preservación de estados ya triados en re-observación/promoción:**
   - Al promover una anomalía ya existente en `.SddIA/telemetry/anomalies/`, si su estado es `Observed` transiciona a `PendingTriage`. Si ya se encuentra en `PendingTriage`, `Promoted`, `Linked`, `Dismissed` o `Recovered`, se acumulan métricas Pareto (`occurrences`, `duration_ms_impacted`, `execution_ids`, `tracker_refs`, `last_seen_at_utc`) sin degradar ni sobreescribir el estado de triaje ya decidido.
5. **Alcance de `observe-kaizen-friction-cluster.md`:**
   - El handler `observe_kaizen_friction_cluster` conserva su rol acotado de escribir la atestación efímera JSON en `telemetry/clusters/` (aceptando forma plana y envuelta `{payload: {...}}`), eliminando del contrato documental las promesas inexistentes de Telegram y métricas locales.
6. **Nota transitoria de proceso (`v1.10.5` / `AUT-278..280`):**
   - La ejecución inicial de `stabilization` en `EXEC: 1dd4b726-5f03-4b32-a11e-ed5e03a19993` se bloqueó por el defecto de runtime `--root "."` en caché MCP. Se proyectan los artefactos estabilizados directamente en `persist_ref` y se sanea `_agent_handoff.md` conforme al protocolo transitorio `v1.10.5`, preservando `0` mutaciones en `.rs` durante Tiempo 1.

## 3. Preguntas abiertas

- Ninguna (`0` bloqueantes).
