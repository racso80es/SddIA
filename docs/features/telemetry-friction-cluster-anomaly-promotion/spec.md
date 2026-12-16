---
feature_name: telemetry-friction-cluster-anomaly-promotion
created: "2026-12-16"
process: feature
base: "main @ 2a08ecfc"
scope: "sddia-io, sddia-telemetry-rollup, execute-process, SddIA/actions/observe-kaizen-friction-cluster.md"
tracker_ref: AUT-263
execution_id: "1dd4b726-5f03-4b32-a11e-ed5e03a19993"
---

# Especificación Técnica — AUT-263 (`telemetry-friction-cluster-anomaly-promotion`)

## 1. Arquitectura y Crates Afectados

### 1.1 Mapa de crates (`-p`)

| Crate (`-p`) | Ruta | Tipo | Motivo del cambio |
| :--- | :--- | :--- | :--- |
| `sddia-io` | `SddIA/sddia-io` | Lib | Añadir campo opcional `telegram_notified_at_utc` en `AnomalyRecord` (retrocompatible) |
| `sddia-telemetry-rollup` | `SddIA/engine/sddia-telemetry-rollup` | Lib | `FrictionClusterConfig` configurable + `duration_ms_impacted` en `FrictionClusterHitDto` + promoción `PendingTriage` y marca Telegram en `AnomalyStorePort`/`FsAnomalyStore` |
| `execute-process` | `SddIA/engine/execute-process` | Bin + Lib | Convergencia de `evaluate_telemetry_friction_cluster`, `materialize_fracture_pbi`, `materialize_ci_chronic_failure_pbi` y guarda Telegram en `route_domain_core.rs` |
| `sddia-qa` | `SddIA/tools/sddia-qa` | Bin | Dependiente directo de `sddia-telemetry-rollup` (recompilación `--release` para paridad KA-TOR-01; si KA-TOR-01 detecta binarios stale por dependencia transitiva de `sddia-io`, recompilar `--workspace --release`) |

> **Nota KA-TOR-01:** `sddia-io` tiene 34 dependientes en el workspace. Tras la compilación selectiva `-p sddia-io -p sddia-telemetry-rollup -p execute-process -p sddia-qa`, Tekton debe validar `verify-compiled-capsules --json`; si algún binario adicional aparece en `stale[]`, recompilar el workspace en `--release` hasta certificar `41/41`, `stale_count: 0`, `missing_count: 0`.

---

## 2. Contrato de Datos (`sddia-io`)

### 2.1 Extensión retrocompatible de `AnomalyRecord`

Fichero: `SddIA/sddia-io/src/execution_telemetry_contracts.rs`

Añadir al final de `AnomalyRecord` (preservando `#[serde(deny_unknown_fields)]`):

```rust
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub telegram_notified_at_utc: Option<String>,
```

- **Invariantes:**
  - `FrictionCodeEntryDto` y `PhaseTelemetryDto` NO se modifican (el ledger histórico permanece intacto).
  - Registros JSON existentes sin `telegram_notified_at_utc` deserializan con `None` y serializan omitiendo la clave cuando es `None`.
  - Si `telegram_notified_at_utc` contiene `Some(ts)`, debe pasar la validación DA-2 (`0` rutas absolutas de host) antes de escribirse a disco en `FsAnomalyStore`.

---

## 3. Configuración y Acumulación de Clúster (`sddia-telemetry-rollup`)

### 3.1 `FrictionClusterConfig` configurable

Fichero: `SddIA/engine/sddia-telemetry-rollup/src/types/friction_cluster.rs`

- Constantes públicas:
  - `pub const DEFAULT_FRICTION_CLUSTER_THRESHOLD: u64 = 3;`
  - `pub const DEFAULT_FRICTION_CLUSTER_WINDOW_HOURS: u64 = 24;`
- Derivar `Serialize, Deserialize` con `#[serde(default)]` sobre `FrictionClusterConfig`:
  - `threshold: u64` (default `3`)
  - `window_hours: u64` (default `24`)
- Métodos puros de normalización y fallback seguro:
  - `pub fn normalized(self) -> Self`: si `threshold == 0` → `3`; si `window_hours == 0` → `24`.
  - `pub fn from_optional(threshold: Option<u64>, window_hours: Option<u64>) -> Self`: aplica `filter(|&v| v > 0)` con fallback a `3` / `24`.
- En `FrictionClusterHitDto`:
  - Añadir `#[serde(default)] pub duration_ms_impacted: i64` (retrocompatible con atestaciones ya persistidas en `.SddIA/telemetry/clusters/`).

### 3.2 Acumulación Pareto en `engine/friction_cluster.rs`

Fichero: `SddIA/engine/sddia-telemetry-rollup/src/engine/friction_cluster.rs`

- En `Acc`: añadir campo `duration_ms_impacted: i64` inicializado en `0`.
- En `Acc::push_run(&mut self, r: &ProcessExecutionTelemetryDto)`:
  - `self.duration_ms_impacted = self.duration_ms_impacted.saturating_add(r.duration_ms.max(0));`
- En `evaluate_and_emit`:
  - Normalizar `let cfg = cfg.normalized();` antes de evaluar la ventana y el umbral (evita divisiones/ventanas degeneradas de `0` h o umbral `0`).
  - Poblar `duration_ms_impacted: acc.duration_ms_impacted` en `FrictionClusterHitDto`.

---

## 4. Puerto y Adaptador de Anomalías (`AnomalyStorePort` / `FsAnomalyStore`)

### 4.1 Extensión de `AnomalyStorePort`

Fichero: `SddIA/engine/sddia-telemetry-rollup/src/ports/anomaly_store.rs`

- Nuevo DTO de promoción/registro directo a `PendingTriage`:
  ```rust
  #[derive(Debug, Clone)]
  pub struct PromoteAnomalyInput {
      pub observation: RecordAnomalyObservation,
      pub occurrences: u64,
      pub extra_execution_ids: Vec<String>,
      pub extra_tracker_refs: Vec<String>,
  }
  ```
- Nuevos métodos en `trait AnomalyStorePort`:
  1. `fn record_pending_triage(&self, input: &PromoteAnomalyInput) -> Result<PersistedAnomalyResult, AnomalyStoreError>;`
  2. `fn mark_telegram_notified(&self, fingerprint: &str, notified_at_utc: &str) -> Result<bool, AnomalyStoreError>;`

### 4.2 Semántica en `FsAnomalyStore`

Fichero: `SddIA/engine/sddia-telemetry-rollup/src/adapters/anomaly_fs.rs`

- `build_new` y `accumulate`: inicializan/preservan `telegram_notified_at_utc: None` / `existing.telegram_notified_at_utc`.
- `record_pending_triage(&self, input)`:
  1. Valida `input.observation` con `raw_input_for_fingerprint` + validación DA-2 sobre `extra_execution_ids` y `extra_tracker_refs` (rechaza rutas absolutas antes de tocar disco).
  2. Calcula `fingerprint = anomaly_fingerprint(obs.severity, &raw_input, obs.context.trim())` y `file_name = anomaly_json_filename(&fingerprint)`.
  3. Verifica `file_name.len() <= MAX_ANOMALY_FILENAME_BYTES` (`128`) y `format!("{file_name}.tmp").len() <= 128`.
  4. Si el registro **no existe** (`created = true`):
     - Crea `AnomalyRecord` directamente con `status: AnomalyStatus::PendingTriage`, `occurrences: input.occurrences.max(1)`, `duration_ms_impacted: obs.duration_ms_impacted.max(0)`, `pareto_score = compute_pareto_score(occurrences, duration_ms_impacted)`, `execution_ids` y `tracker_refs` deduplicados en orden estable, `telegram_notified_at_utc: None`.
  5. Si el registro **ya existe** (`created = false`):
     - Acumula `occurrences` (sumando `input.occurrences.max(1)`), `duration_ms_impacted` (`saturating_add`), recalcula `pareto_score`, fusiona `execution_ids` y `tracker_refs` sin duplicados, actualiza `last_seen_at_utc`, preserva `first_seen_at_utc`, `tracker_ref`, `dismiss_reason` y `telegram_notified_at_utc`.
     - Transición de estado: si `existing.status == AnomalyStatus::Observed` → `AnomalyStatus::PendingTriage`; cualquier otro estado (`PendingTriage`, `Promoted`, `Linked`, `Dismissed`, `Recovered`) se preserva intacto.
  6. Verifica `json_body_has_absolute_path(&body)` (DA-2) y escribe vía `write_atomic`.
- `mark_telegram_notified(&self, fingerprint, notified_at_utc)`:
  1. Valida `notified_at_utc` no vacío y libre de rutas absolutas (DA-2).
  2. Carga el `AnomalyRecord` existente para `fingerprint`. Si no existe → `Err(AnomalyStoreError::Validation("anomalía inexistente para sello Telegram"))`.
  3. Si `record.telegram_notified_at_utc.is_some()` → devuelve `Ok(false)` (sin reescritura).
  4. Si es `None` → asigna `Some(notified_at_utc.trim().to_string())`, valida DA-2, persiste con `write_atomic` y devuelve `Ok(true)`.
- Re-exportar `PromoteAnomalyInput` desde `SddIA/engine/sddia-telemetry-rollup/src/lib.rs`.

---

## 5. Convergencia en `execute-process`

### 5.1 Promoción de clústeres de fricción (`telemetry_reactive.rs`)

Fichero: `SddIA/engine/execute-process/src/engine/telemetry_reactive.rs`

1. **Resolución de `FrictionClusterConfig`:**
   - Helper `resolve_friction_cluster_config(inputs: &Value) -> FrictionClusterConfig`:
     - Lee `u64` positivo de `inputs` / `inputs.payload`: `cluster_threshold` (alias `threshold`) y `cluster_window_hours` (alias `window_hours`).
     - Si falta alguno, consulta `std::env::var("SDDIA_FRICTION_CLUSTER_THRESHOLD")` y `std::env::var("SDDIA_FRICTION_CLUSTER_WINDOW_HOURS")` (`parse::<u64>().ok().filter(|&v| v > 0)`).
     - Construye `FrictionClusterConfig::from_optional(threshold, window_hours)` (defaults seguros `3` / `24`).
2. **Promoción a `.SddIA/telemetry/anomalies/` en `evaluate_telemetry_friction_cluster`:**
   - Abre `FsAnomalyStore::from_repo_cumulo(repo)`.
   - Por cada `hit` en `hits`:
     - Mapea `code` y `raw_code`: si `hit.friction_code == "UNCLASSIFIED"`, usa `FrictionCodeDto::Unclassified` con `hit.raw_code`; si es código conocido, deserializa `FrictionCodeDto` (o `map_friction_code(&hit.friction_code)`).
     - Construye `PromoteAnomalyInput` con:
       - `severity: FrictionSeverity::Friction`
       - `origin: FrictionOrigin::Engine`
       - `context`: `format!("friction_cluster:{}", hit.friction_code)` (sin timestamps ni rutas absolutas)
       - `duration_ms_impacted: hit.duration_ms_impacted`
       - `occurrences: hit.occurrences`
       - `execution_id: hit.execution_ids.first().cloned()`, `extra_execution_ids: hit.execution_ids`
       - `tracker_ref: hit.tracker_refs.first().cloned()`, `extra_tracker_refs: hit.tracker_refs`
       - `observed_at_utc: hit.window_ended_at_utc.clone()`
     - Invoca `store.record_pending_triage(&promote_input)` y registra la ruta relativa `store.record_rel(&saved.file_name)` en `promoted_anomalies`.
   - Respuesta JSON limpia en `stdout`:
     ```json
     {
       "success": true,
       "emitted_count": 1,
       "threshold": 3,
       "window_hours": 24,
       "promoted_anomalies": [".SddIA/telemetry/anomalies/<stem>.json"]
     }
     ```
   - **Prohibición estricta:** `0` llamadas a `linear-tracker-adapter` / `create_issue` y `0` emisiones de `Kaizen_Alert_Required`.

### 5.2 Convergencia de `System_Fracture_Detected` (`materialize_fracture_pbi.rs`)

Fichero: `SddIA/engine/execute-process/src/engine/materialize_fracture_pbi.rs`

1. **Helper compartido de huella y observación de fractura:**
   - `pub(crate) fn system_fracture_anomaly_observation(inputs: &Value, observed_at_utc: String) -> Result<PromoteAnomalyInput, String>`:
     - Extrae `process_name`, `error_trace`, `attempted_action` (y `friction_id` opcional).
     - Calcula `trace_hash = fracture_trace_hash(&error_trace)` y `fracture_process = slugify_process_name(&process_name)`.
     - Define `raw_code = friction_id` o `format!("SYSTEM_FRACTURE:{fracture_process}")`, `code = map_friction_code(&raw_code).code`.
     - Define `context = format!("system_fracture:{fracture_process}:{trace_hash}")` (100 % libre de rutas absolutas de host y marcas de tiempo → `anomaly_fingerprint` determinista).
     - Configura `severity: FrictionSeverity::Fracture`, `origin: FrictionOrigin::Engine`, `duration_ms_impacted: 0`, `occurrences: 1`.
   - `pub(crate) fn system_fracture_fingerprint(payload: &Value) -> Option<String>`:
     - Calcula exactamente el mismo `anomaly_fingerprint(FrictionSeverity::Fracture, &raw_code, &context)` para que `materialize_fracture_pbi` y `route_domain_core` compartan llave idéntica 1:1.
2. **Cortafuegos en `materialize_fracture_pbi::run(repo, inputs)`:**
   - Valida campos obligatorios (`process_name`, `error_trace`, `agent_emitter`, `attempted_action`).
   - Abre `FsAnomalyStore::from_repo_cumulo(repo)` y ejecuta `store.record_pending_triage(&promote_input)`.
   - **NO invoca** `list_remote_issues`, **NO invoca** `tracker_lifecycle_port::invoke` (`create_issue`), **NO emite** `Fracture_Pbi_Materialized` (ya que no se ha creado ningún PBI en backlog/Linear; el PBI se materializará únicamente en triaje explícito Ola 1B `PBI-4`).
   - Devuelve JSON determinista con rutas relativas:
     ```json
     {
       "success": true,
       "status": "pending_triage",
       "reason": "pending_triage_recorded",
       "anomaly_path": ".SddIA/telemetry/anomalies/<stem>.json",
       "fingerprint": "<fingerprint>",
       "trace_hash": "<trace_hash>",
       "created": true,
       "occurrences": 1,
       "linear_create_issue_called": false
     }
     ```

### 5.3 Convergencia de `CI_Chronic_Failure_Detected` (`materialize_ci_chronic_failure_pbi.rs`)

Fichero: `SddIA/engine/execute-process/src/engine/materialize_ci_chronic_failure_pbi.rs`

1. **Cortafuegos en `materialize_ci_chronic_failure_pbi::run(repo, inputs)`:**
   - Valida campos obligatorios (`job_name`, `workflow_name`, `failure_count`, `quota_limit`, `sample_check_run_id`, `sample_html_url`, `repository`, `head_sha`).
   - Calcula `slug = slugify_job_name(&job_name)` y `document_id = chronic_document_id(&slug)`.
   - Abre `FsAnomalyStore::from_repo_cumulo(repo)` y ejecuta `store.record_pending_triage(...)` con:
     - `code: FrictionCodeDto::Unclassified`
     - `raw_code: Some(format!("CI_CHRONIC_FAILURE:{slug}"))`
     - `severity: FrictionSeverity::Fracture`
     - `origin: FrictionOrigin::Gate`
     - `context: format!("ci_chronic:{}:{}:{}", sanitize_ctx(&repository), sanitize_ctx(&workflow_name), slug)` (sin rutas absolutas ni timestamps)
     - `occurrences: failure_count.parse::<u64>().unwrap_or(1).max(1)`
     - `duration_ms_impacted: 0`
     - `observed_at_utc: Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()`
   - **NO invoca** `invoke_tool_for_process` (`list_issues`/`create_issue` en Linear) ni `tracker_lifecycle_port::invoke` (`create_issue` en `file`).
   - Devuelve JSON determinista con `status: "pending_triage"`, `anomaly_path` relativo, `fingerprint`, `document_id`, `created`, `occurrences`, `linear_create_issue_called: false`.

### 5.4 Guarda de idempotencia Telegram por `fingerprint` (`route_domain_core.rs`)

Fichero: `SddIA/engine/execute-process/src/engine/route_domain_core.rs`

En el bloque `subscriber.get("tool") == Some("send-telegram-notification")` (L2198-L2215):

1. Si `event_type == "System_Fracture_Detected"`:
   - Extraer `payload` y resolver el `fingerprint` vía `super::materialize_fracture_pbi::system_fracture_fingerprint(payload)`.
   - Abrir `FsAnomalyStore::from_repo_cumulo(repo)`:
     - Consultar `store.load_by_fingerprint(&fp)`:
       - Si `Ok(Some(rec))` y `rec.telegram_notified_at_utc.is_some()` → **cortar sin invocar Telegram** devolviendo `(sid, "skipped-telegram-already-notified".into(), None, 0)`.
       - Si `Ok(None)` (p. ej. si el suscriptor Telegram se ejecutó antes que `materialize-fracture-pbi`), asegurar primero el registro en `PendingTriage` mediante `system_fracture_anomaly_observation` + `store.record_pending_triage(...)`.
   - Invocar `invoke_send_telegram_notification(repo, &message)` (o abstracción inyectable en test para verificación determinista sin red).
   - Solo si el envío tiene éxito (`Ok((true, _))`), ejecutar `store.mark_telegram_notified(&fp, &now_utc)` para sellar `telegram_notified_at_utc` de forma atómica.
   - Si el envío falla (`Ok((false, _))` / `Err`), **NO** marcar como notificado (permite reintento limpio en recuperación).
2. Resto de eventos (`PullRequest_Presented`, `Process_Execution_Completed`, `Email_Triaged`, `PullRequest_Merged`): comportamiento sin cambios.
3. Extraer un helper puro/testable `dispatch_fracture_telegram_with_guard<F>(repo, event, send_fn)` para poder verificar en `--lib` sin red ni subproceso externo que:
   - 1.ª fractura → `send_fn` se invoca exactamente `1` vez y sella `telegram_notified_at_utc: Some(...)`.
   - 2.ª..N.ª fractura idéntica (ráfaga o suscriptor duplicado) → `send_fn` se invoca `0` veces adicionales y devuelve `"skipped-telegram-already-notified"`.
   - Fallo de `send_fn` → `telegram_notified_at_utc` sigue `None` y el siguiente intento sí dispara `send_fn`.

---

## 6. Alineación Documental (`SddIA/actions/observe-kaizen-friction-cluster.md`)

Fichero: `SddIA/actions/observe-kaizen-friction-cluster.md`

- Actualizar secciones `1. Propósito`, `2. Orquestación` y `3. Límites`:
  - Declarar explícitamente que `observe-kaizen-friction-cluster` persiste únicamente la atestación efímera JSON en `.SddIA/telemetry/clusters/` (`file_name.len() <= 128` B), sin envío Telegram ni escritura de métricas locales paralelas.
  - Documentar que la promoción a `.SddIA/telemetry/anomalies/` (`status: pending_triage`) la realiza `evaluate_telemetry_friction_cluster` con `FrictionClusterConfig` configurable (`threshold`/`window_hours`, defaults `3`/`24`), y que la notificación Telegram con guarda por `fingerprint` corresponde exclusivamente a `severity: fracture` vía `argos`.
  - Ratificar límites: `0` llamadas a `create_issue` en Linear, `0` invocaciones a `materialize-kaizen-alert-doc`, `0` rutas absolutas de host (DA-2).
- Actualizar `hash_signature` si aplica el contrato de acciones (`actions-contract v1.2.0`) y validar con `sddia-qa`.

---

## 7. Restricciones y Seguridad (DA-2, `ecryptfs`, JSON puro)

- **Límite `ecryptfs`:** todo fichero bajo `.SddIA/telemetry/anomalies/` y `.SddIA/telemetry/clusters/` (incluyendo sufijo `.tmp`) satisface `file_name.len() <= 128` B (ya garantizado por `stem_for_dedupe_key` + chequeo explícito en `FsAnomalyStore`).
- **DA-2 (`0` rutas absolutas de host):** las respuestas JSON de `evaluate_telemetry_friction_cluster`, `materialize_fracture_pbi` y `materialize_ci_chronic_failure_pbi` emiten `anomaly_path` relativo al repositorio (`FsAnomalyStore::record_rel`), y `FsAnomalyStore` rechaza cualquier observación o registro serializado que contenga rutas absolutas.
- **`stdout` 100 % JSON puro:** cero `println!` de diagnóstico en rutas de producción; trazas auxiliares solo por `stderr` si existieran.
- **`#[cfg(test)]` limpio:** cero literales de store productivo en tests; todo test de disco usa `TempDir` o `telemetry_fs_lab()` incluyendo el subdirectorio `anomalies/`.
