---
feature_name: aut-262-anomalies-store-record-friction
created: "2026-12-16"
process: feature
purpose: Blueprint mecanizable — almacén atómico .SddIA/telemetry/anomalies/ en sddia-telemetry-rollup y primitiva JSON Canal 1 sddia-qa record-friction (AUT-262)
base: main
scope: cumulo.paths.json (paths.telemetryAnomaliesRel) + AnomalyStorePort/FsAnomalyStore en sddia-telemetry-rollup + subcomando record-friction y registro capabilities_manifest en sddia-qa + vacunas TempDir --lib
branch_name: feat/aut-262-anomalies-store-record-friction
persist_ref: docs/features/aut-262-anomalies-store-record-friction
tracker_ref: AUT-262
document_id: AUT-262
depends_on:
  - AUT-261
related:
  - AUT-257
  - AUT-261
execution_id: "4bdfc613-4d72-4edd-9ec3-73b621b823c8"
anchor_sha: "48602be3"
baseline_head: "032d2855"
effort_est: M
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Especificación técnica — aut-262-anomalies-store-record-friction (`AUT-262`)

Laudos bloqueados: `L-PATH`…`L-NON-GOALS` (`clarify.md` / `objectives.md`, veredicto Mayeuta `ok`, refino `94c9130e-c2be-4536-be05-c70087dab5ca`). Esta especificación fija contratos de entrada/salida, arquitectura del almacén atómico, touchpoints verificados sobre `032d2855`, oráculos mecánicos y límites de seguridad; **no** reabre los laudos ni altera el contrato wire de `AUT-261`.

## 0. Inventario de evidencia verificada en `032d2855`

| Recurso / Símbolo | Ubicación verificada | Rol en `AUT-262` |
|---|---|---|
| `paths.telemetryRoot` / `telemetryCardsRel` / `telemetryRollupsRel` / `telemetryClustersRel` | `SddIA/core/cumulo.paths.json` L127–L130 | Añadir `paths.telemetryAnomaliesRel: "anomalies/"` con resolución relativa DA-2. |
| `FrictionCodeDto`, `FrictionSeverity`, `FrictionOrigin`, `AnomalyStatus`, `AnomalyRecord`, `map_friction_code`, `anomaly_fingerprint` | `SddIA/sddia-io/src/execution_telemetry_contracts.rs` L19–L306 | Contrato SSOT de `AUT-261` consumido tal cual (sin reabrir ni mutar campos). |
| `resolve_capsule_json_with`, `read_capsule_json_from_args` | `SddIA/sddia-io/src/lib.rs` L104–L182 | Precedencia `capsule-json-io` v2.0 (`--request-file`, `SDDIA_CAPSULE_REQUEST`, `SDDIA_SKIP_STDIN`, guarda TTY, stdin) reutilizada por `record-friction`. |
| `telemetry_root_from_cumulo` | `SddIA/engine/sddia-telemetry-rollup/src/adapters/ledger_fs.rs` L36–L44 | Resolución dinámica de `paths.telemetryRoot` desde `SddIA/core/cumulo.paths.json`. |
| `MAX_CLUSTER_FILENAME_BYTES` (`128`), `stem_for_dedupe_key`, escritura atómica `.json.tmp -> rename` + `sync_all` | `SddIA/engine/sddia-telemetry-rollup/src/adapters/friction_dedupe_fs.rs` L13, L128–L143, L188–L208 | Patrón canónico de cota de nombre bajo `ecryptfs` (`<= 128` B incluyendo `.json.tmp`) y persistencia atómica. |
| Escritura atómica `.json.tmp -> rename` | `SddIA/engine/execute-process/src/engine/fracture_dedup.rs` L9–L40 | Referencia de patrón atómico sin store histórico. |
| `friction_pareto` (`score = frequency * duration_ms_impacted`) | `SddIA/engine/sddia-telemetry-rollup/src/engine/pareto.rs` L1–L50 | Fórmula canónica de `pareto_score`. |
| DAG de crates | `SddIA/engine/sddia-telemetry-rollup/Cargo.toml`, `SddIA/tools/sddia-qa/Cargo.toml` | `sddia-io -> sddia-telemetry-rollup -> {execute-process, sddia-qa}`; **prohibido** invertir hacia `execute-process` desde `sddia-telemetry-rollup`. |
| Despacho CLI `sddia-qa` | `SddIA/tools/sddia-qa/src/main.rs` (`usage()` L47–L89, `match cmd` L221–L334) y `SddIA/tools/sddia-qa/src/lib.rs` L1–L10 | Añadir `pub mod record_friction` en `lib.rs` y despachar `"record-friction"` en `main.rs`. |
| Manifiesto declarativo de capacidades (`AUT-257`) | `SddIA/tools/sddia-qa/src/capabilities_manifest.rs` (`qa_command_slugs()` L26–L68, `QA_CLI_FLAG_TABLE` L483–L523, test `aut272_cli_flags_parity_with_slugs` L1016–L1060) | Registrar `"record-friction"` con sus flags (`--json`, `--request-file <PATH>`) para mantener paridad 1:1 y descubrimiento inmediato por `F5`. |
| Detector DA-2 en `sddia-qa` | `SddIA/tools/sddia-qa/src/repo_baseline_status.rs` L186 (`pub fn json_has_absolute_host_paths(&str) -> bool`) | Verificación fail-closed de `0` rutas absolutas de host en disco y `stdout`. |
| Veto de backend real en unitarios | `SddIA/tools/sddia-qa/src/gate_eda_unit_no_real_backend.rs` L9–L20 | Prohibición estricta de literales de store real dentro de `#[cfg(test)]`. |

Evidencia locked preservada (SHA `48602be3`, `AUT-257`, `AUT-261`, `L9`, `L13`, `L40`, `L43`, `L81`, `L127`, `L128`, `L130`, `L143`, `L213`, `L322`, `Agent`, `AnomalyRecord`, `BoundaryBackend`, `DOMAIN_BLIND`, `FrictionCodeDto`, `KA-TOR-01`, `MAX_CLUSTER_FILENAME_BYTES`, `TempDir`, `anomaly_fingerprint`, `clusters/`, `duration_ms_impacted`, `ecryptfs`, `execute-process`, `execution_ids`, `fingerprint`, `last_seen_at_utc`, `occurrences`, `output_schema`, `pareto_score`, `paths`, `raw_code`, `record-friction`, `rework_ratio`, `sddia-qa`, `sddia-telemetry-rollup`, `status`, `stderr`, `stdout`, `telemetryAnomaliesRel`, `telemetryCardsRel`, `telemetryClustersRel`, `telemetryRollupsRel`, `telemetryRoot`, `tracker_refs`).

---

## 1. Configuración Cúmulo (`AC-1` / `L-PATH`)

### 1.1 Cambio en `SddIA/core/cumulo.paths.json` (L127–L131)

Añadir la clave `"telemetryAnomaliesRel": "anomalies/"` dentro de `paths`, inmediatamente junto a `telemetryClustersRel`:

- `paths.telemetryRoot`: `".SddIA/telemetry/"` (sin cambios)
- `paths.telemetryCardsRel`: `"cards/"` (sin cambios)
- `paths.telemetryRollupsRel`: `"rollups/"` (sin cambios)
- `paths.telemetryClustersRel`: `"clusters/"` (sin cambios)
- `paths.telemetryAnomaliesRel`: `"anomalies/"` (**nuevo**)

### 1.2 Resolución dinámica DA-2 en `sddia-telemetry-rollup`

Implementar en `SddIA/engine/sddia-telemetry-rollup/src/adapters/anomaly_fs.rs`:

- `pub fn anomalies_rel_from_cumulo(repo: &Path) -> Option<String>`: lee `SddIA/core/cumulo.paths.json` -> `paths.telemetryAnomaliesRel`; valida que no sea vacío, no comience por `/` ni `~/` ni drive Windows (`C:\` / `C:/`), y no contenga `..`.
- `pub fn anomalies_rel_path_from_cumulo(repo: &Path) -> Result<String, AnomalyStoreError>`: combina `paths.telemetryRoot` y `paths.telemetryAnomaliesRel` en una ruta relativa normalizada (`".SddIA/telemetry/anomalies"`) sin prefijo `./` ni barra final, validando higiene DA-2 (falla fail-closed si alguna clave contiene ruta absoluta de host o traversal `..`).
- `FsAnomalyStore::from_repo_cumulo(repo: &Path) -> Result<Self, AnomalyStoreError>`: exige `paths.telemetryRoot` y `paths.telemetryAnomaliesRel` válidos; construye `dir = repo.join(&rel_path)` y conserva `rel_dir = rel_path` para devolver rutas exclusivamente relativas (`record_rel`) hacia capas superiores sin exponer nunca el prefijo del host.

---

## 2. Almacén Atómico de Anomalías en `sddia-telemetry-rollup` (`AC-1`, `AC-3`, `AC-4` / `L-STORE`, `L-NAME`, `L-ACCUM`, `L-NOBF`)

### 2.1 Puerto (`SddIA/engine/sddia-telemetry-rollup/src/ports/anomaly_store.rs`)

Definir un puerto puro (sin `std::fs` ni reloj OS) exportado desde `ports/mod.rs` y re-exportado en `lib.rs`:

- `AnomalyStoreError` (`thiserror::Error`):
  - `Config(String)` — `cumulo.paths.json` ausente/inválido o ruta absoluta rechazada (DA-2).
  - `Validation(String)` — violación de invariantes de entrada, origen inválido, fuga DA-2 o nombre de fichero `> 128` B.
  - `Io(String)` — error de lectura/escritura/renombrado atómico en FS.
  - `CorruptRecord(String)` — fichero JSON existente en `anomalies/` ilegible o incompatible con `AnomalyRecord` (fail-closed, nunca sobrescribe silenciosamente).
- `RecordAnomalyObservation`:
  - `code: FrictionCodeDto`
  - `raw_code: Option<String>`
  - `severity: FrictionSeverity`
  - `origin: FrictionOrigin`
  - `context: String`
  - `duration_ms_impacted: i64`
  - `execution_id: Option<String>`
  - `tracker_ref: Option<String>`
  - `observed_at_utc: String`
- `PersistedAnomalyResult`:
  - `record: AnomalyRecord`
  - `file_name: String` (basename `<stem>.json`, garantizado `<= 128` B incluso con `.tmp`)
  - `created: bool` (`true` en 1.ª inserción, `false` en acumulación)
- `pub trait AnomalyStorePort`:
  - `fn record_observation(&self, obs: &RecordAnomalyObservation) -> Result<PersistedAnomalyResult, AnomalyStoreError>;`
  - `fn load_by_fingerprint(&self, fingerprint: &str) -> Result<Option<AnomalyRecord>, AnomalyStoreError>;`

### 2.2 Reglas deterministas de huella, acumulación y Pareto (`L-ACCUM`)

1. **Cálculo de `code` y `fingerprint` (consumiendo `AUT-261` sin alterarlo):**
   - Determinar `raw_for_fp`: si `obs.code == FrictionCodeDto::Unclassified`, se exige `obs.raw_code` no vacío y se pasa a `anomaly_fingerprint(obs.severity, raw, &obs.context)`. Si `obs.code != FrictionCodeDto::Unclassified`, se serializa el token `SCREAMING_SNAKE_CASE` de `obs.code` o se valida que `map_friction_code(raw).code == obs.code`; pasando el token canónico (o `raw_code` validado) a `sddia_io::anomaly_fingerprint(obs.severity, raw_input, &obs.context)` para que `fingerprint` siga estrictamente el formato `"{severity}|{identity}|{stable_context}"` de `AUT-261`.
   - Validar que `obs.context.trim()` no sea vacío tras estabilizar (rechazar fail-closed si queda vacío o si `raw_code`/`context`/`execution_id`/`tracker_ref` introducen rutas absolutas de host DA-2).
2. **Nombre de fichero acotado bajo `ecryptfs` (`L-NAME`):**
   - `pub const MAX_ANOMALY_FILENAME_BYTES: usize = MAX_CLUSTER_FILENAME_BYTES;` (`128`).
   - `pub fn anomaly_json_filename(fingerprint: &str) -> String`: delega en `stem_for_dedupe_key(fingerprint)` (`format!("{stem}.json")`).
   - El fichero temporal es `{stem}.json.tmp`. Se aserta en tiempo de ejecución `tmp_name.len() <= MAX_ANOMALY_FILENAME_BYTES` (`128` B, dejando `15` B de holgura respecto a `f_namemax = 143` B de `ecryptfs`). Si excediera, retorna `Err(AnomalyStoreError::Validation(...))` antes de tocar disco.
3. **Escritura atómica (`.json.tmp -> rename`):**
   - Crear `anomalies_dir` con `fs::create_dir_all(&self.anomalies_dir)`.
   - Serializar `AnomalyRecord` con `serde_json::to_string_pretty(&record)` + `"\n"`.
   - Antes de escribir, ejecutar verificación DA-2 sobre el JSON serializado (cero tokens de ruta absoluta `/...`, `~/...`, `X:\...`). Si falla, retornar `Err(AnomalyStoreError::Validation("DA-2: ruta absoluta detectada en AnomalyRecord"))` sin crear ningún fichero.
   - Escribir en `tmp_path` (`File::create` -> `write_all` -> `sync_all`), cerrar descriptor y ejecutar `fs::rename(&tmp_path, &final_path)`.
4. **Acumulación idempotente por `fingerprint`:**
   - **Caso nuevo (`!final_path.is_file()`):**
     - `status`: `AnomalyStatus::Observed`
     - `occurrences`: `1`
     - `duration_ms_impacted`: `obs.duration_ms_impacted.max(0)`
     - `pareto_score`: `compute_pareto_score(1, duration_ms_impacted)`
     - `execution_ids`: `[exec_id]` si presente y no vacío; si no `[]`
     - `tracker_refs`: `[tracker_ref]` si presente y no vacío; si no `[]`
     - `first_seen_at_utc`: `obs.observed_at_utc.clone()`
     - `last_seen_at_utc`: `obs.observed_at_utc.clone()`
     - `tracker_ref`: `None` (reservado a promoción/enlace posterior)
     - `dismiss_reason`: `None`
   - **Caso existente (`final_path.is_file()`):**
     - Leer y deserializar `AnomalyRecord` existente (fail-closed con `CorruptRecord` si el JSON está corrupto).
     - Verificar que `existing.fingerprint == fingerprint`; si hubiera colisión inesperada, fallar fail-closed (`CorruptRecord`).
     - `occurrences = existing.occurrences.saturating_add(1)`
     - `duration_ms_impacted = existing.duration_ms_impacted.saturating_add(obs.duration_ms_impacted.max(0))`
     - `pareto_score = compute_pareto_score(occurrences, duration_ms_impacted)`
     - `last_seen_at_utc = obs.observed_at_utc.clone()` (conservando `first_seen_at_utc` y `existing.status`, `existing.tracker_ref`, `existing.dismiss_reason`).
     - `execution_ids`: unión deduplicada preservando orden (añade `obs.execution_id` solo si no existe ya en `existing.execution_ids`).
     - `tracker_refs`: unión deduplicada preservando orden (añade `obs.tracker_ref` solo si no existe ya en `existing.tracker_refs`).
     - Si `existing.raw_code.is_none()` y `obs.raw_code.is_some()`, conservar `obs.raw_code` (sanitizado DA-2).
5. **Fórmula `compute_pareto_score(occurrences: u64, duration_ms_impacted: i64) -> f64`:**
   - Alineada 1:1 con `SddIA/engine/sddia-telemetry-rollup/src/engine/pareto.rs` (`L-PARETO`: `frequency * duration_ms_impacted`):
   - `let score = (occurrences as f64) * (duration_ms_impacted.max(0) as f64);`
   - Garantizada finita (`if score.is_finite() { score } else { f64::MAX }`).
6. **Cero backfill automático (`L-NOBF`):**
   - `FsAnomalyStore` opera exclusivamente sobre `anomalies_dir`. Nunca lee, escanea ni importa ficheros de `.SddIA/telemetry/executions/` ni `.SddIA/telemetry/clusters/`.

---

## 3. Subcomando Canal 1 `sddia-qa record-friction` (`AC-2`, `AC-3`, `AC-4` / `L-CMD`, `L-JSON`, `L-DISC`, `L-BLIND`, `L-ORIGIN`)

### 3.1 Superficie CLI y registro

- **Invocación canónica:**
  `SDDIA_ALLOW_STALE_RUNTIME=0 <sddia_qa_release> record-friction [--request-file <path>] --json`
- **Lectura de entrada JSON:** exclusivamente vía `sddia_io::read_capsule_json_from_args(rest, false)` (precedencia: `--request-file <path>` -> `SDDIA_CAPSULE_REQUEST` -> `SDDIA_SKIP_STDIN` -> guarda fail-fast TTY -> `stdin` no-TTY). Sin inferencia de prosa libre.
- **Módulo librería:** `SddIA/tools/sddia-qa/src/record_friction.rs`, declarado `pub mod record_friction;` en `SddIA/tools/sddia-qa/src/lib.rs`.
- **Despacho en `SddIA/tools/sddia-qa/src/main.rs`:**
  - Añadir línea en `usage()`:
    `  record-friction [--request-file <path>] --json (registra fricción Canal 1 en .SddIA/telemetry/anomalies/)\n\`
  - Añadir brazo en `match cmd`:
    `"record-friction" => sddia_qa::record_friction::run(&repo, rest),`
- **Registro en Manifiesto Declarativo de Capacidades (`SddIA/tools/sddia-qa/src/capabilities_manifest.rs`):**
  - Añadir `"record-friction"` en orden alfabético en `qa_command_slugs()` (entre `"recalc-process-hash-signatures"` y `"repo-baseline-status"`).
  - Definir `const F_RECORD_FRICTION: &[CliFlag]` con `--json` (`required: false`, `takes_value: false`) y `--request-file` (`required: false`, `takes_value: true`, `value_hint: Some("PATH")`), y registrar `("record-friction", F_RECORD_FRICTION)` en `QA_CLI_FLAG_TABLE`.
  - Esto garantiza que `capabilities-manifest --json` (`AUT-257`) descubre `record-friction` de forma nativa y el test existente `aut272_cli_flags_parity_with_slugs` permanece en verde.

### 3.2 Contrato JSON de entrada (`RecordFrictionRequestDto`)

Struct tipada en `record_friction.rs` con `#[derive(Debug, Clone, Serialize, Deserialize)]` y `#[serde(deny_unknown_fields)]`:

| Campo | Tipo | Obligatorio | Validación fail-closed |
|---|---|---|---|
| `code` | `FrictionCodeDto` (`SCREAMING_SNAKE_CASE`) | Sí | Variante válida del enum de `AUT-261` (ej. `CONTRABANDO_SUSTRATO`, `ESPERA_SINCRONA_O_SONDEO`, `PEGAMENTO_COGNITIVO`, `UNCLASSIFIED`, etc.). |
| `raw_code` | `Option<String>` | Condicional | Obligatorio no vacío si `code == Unclassified`. Rechaza rutas absolutas de host (DA-2). |
| `severity` | `FrictionSeverity` (`"friction"` \| `"fracture"`) | Sí | Enum exacto `AUT-261`. |
| `origin` | `FrictionOrigin` (`"boundary_backend"` \| `"agent"`) | Sí | Canal 1 admite estrictamente `BoundaryBackend` o `Agent` (`L-ORIGIN`). Rechaza `Engine` y `Gate` con `exitCode: 1`. |
| `context` | `String` | Sí | No vacío tras `trim()`; rechaza rutas absolutas de host (DA-2); acotado a `<= 512` bytes. |
| `duration_ms_impacted` | `i64` (default `0`) | No | Debe ser `>= 0`. |
| `execution_id` | `Option<String>` | No | Si presente, no vacío y libre de rutas absolutas DA-2. |
| `tracker_ref` | `Option<String>` | No | Si presente, no vacío y libre de rutas absolutas DA-2. |
| `observed_at_utc` | `Option<String>` | No | Si se omite, usa `chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true)`. Si presente, debe ser fecha/hora ISO-8601 UTC no vacía. |

### 3.3 Contrato JSON de salida (`stdout` 100 % JSON puro, `[CONFIG]` solo en `stderr`)

- **Éxito (`exitCode: 0`):** objeto JSON en `stdout` con los campos canónicos exigidos en `AC-2` y `L-JSON`:
  - `schema_version`: `"1.0.0"`
  - `success`: `true`
  - `fingerprint`: `<String>`
  - `code`: `<FrictionCodeDto>`
  - `severity`: `<FrictionSeverity>`
  - `origin`: `<FrictionOrigin>`
  - `status`: `<AnomalyStatus>` (ej. `"observed"`)
  - `occurrences`: `<u64>`
  - `duration_ms_impacted`: `<i64>`
  - `pareto_score`: `<f64>`
  - `created`: `<bool>`
  - `record_rel`: `".SddIA/telemetry/anomalies/<stem>.json"` (siempre relativa, `0` rutas absolutas de host)
  - `output_schema`: objeto JSON Schema Draft 2020-12 autocontenido (`$id: "sddia.qa.record-friction.output/1.0.0"`, `type: "object"`, `required: ["schema_version", "success", "fingerprint", "status", "occurrences", "output_schema"]`, `properties` completos) descubrible por `AUT-257` y estrictamente `DOMAIN_BLIND`.
- **Error fail-closed (`exitCode: 1`):** objeto JSON válido en `stdout` con:
  - `schema_version`: `"1.0.0"`
  - `success`: `false`
  - `error_code`: `"INVALID_INPUT" | "ORIGIN_NOT_ALLOWED" | "DA2_HOST_PATH_VIOLATION" | "STORE_ERROR" | "TTY_STDIN_REJECTED"`
  - `message`: `<String>` (sanitizado contra rutas absolutas DA-2)
  - `output_schema`: mismo objeto de esquema autocontenido.
- **Guardia DA-2 pre-emisión:** antes de imprimir a `stdout`, verificar `!crate::repo_baseline_status::json_has_absolute_host_paths(&serialized)`. Si fallara, abortar la emisión y emitir error `DA2_HOST_PATH_VIOLATION` con `exitCode: 1`.
- **Requisito `DOMAIN_BLIND` (`L-BLIND`):** cero referencias a nombres de clientes, editores o IDEs concretos en código, mensajes de error, esquemas o tests.

---

## 4. Touch List y Fronteras de Crates

| Fichero | Operación | Responsabilidad |
|---|---|---|
| `SddIA/core/cumulo.paths.json` | Modificar | Declarar `paths.telemetryAnomaliesRel: "anomalies/"` (L127–L131). |
| `SddIA/engine/sddia-telemetry-rollup/src/ports/anomaly_store.rs` | Crear | Puerto `AnomalyStorePort`, `AnomalyStoreError`, `RecordAnomalyObservation`, `PersistedAnomalyResult`. |
| `SddIA/engine/sddia-telemetry-rollup/src/ports/mod.rs` | Modificar | Exportar `pub mod anomaly_store;`. |
| `SddIA/engine/sddia-telemetry-rollup/src/adapters/anomaly_fs.rs` | Crear | `FsAnomalyStore`, `anomaly_json_filename`, `MAX_ANOMALY_FILENAME_BYTES`, `anomalies_rel_path_from_cumulo`, acumulación idempotente, escritura atómica `.json.tmp -> rename` + `sync_all`, guardia DA-2 y suite `#[cfg(test)]` bajo `TempDir`. |
| `SddIA/engine/sddia-telemetry-rollup/src/adapters/mod.rs` | Modificar | Exportar `pub mod anomaly_fs;`. |
| `SddIA/engine/sddia-telemetry-rollup/src/lib.rs` | Modificar | Re-exportar `FsAnomalyStore`, `anomaly_json_filename`, `MAX_ANOMALY_FILENAME_BYTES`, `AnomalyStorePort`, `AnomalyStoreError`, `RecordAnomalyObservation`, `PersistedAnomalyResult`. |
| `SddIA/tools/sddia-qa/src/record_friction.rs` | Crear | DTO `RecordFrictionRequestDto`, función pura/testable `execute_with_json(...)`, entrypoint CLI `run(&Path, &[String])`, `output_schema()`, guardia DA-2 y suite `#[cfg(test)]` bajo `TempDir`. |
| `SddIA/tools/sddia-qa/src/lib.rs` | Modificar | Exportar `pub mod record_friction;`. |
| `SddIA/tools/sddia-qa/src/main.rs` | Modificar | Añadir `record-friction` a `usage()` y `match cmd`. |
| `SddIA/tools/sddia-qa/src/capabilities_manifest.rs` | Modificar | Registrar `"record-friction"` en `qa_command_slugs()` y `QA_CLI_FLAG_TABLE` (`F_RECORD_FRICTION`). |

---

## 5. Oráculos Mecánicos y Guardrails (`AC-1`…`AC-5`)

### 5.1 Guardrail `gate-eda-unit-no-real-backend`

En **ningún** bloque `#[cfg(test)]` de `anomaly_fs.rs` ni `record_friction.rs` podrá aparecer ninguno de los literales prohibidos por `SddIA/tools/sddia-qa/src/gate_eda_unit_no_real_backend.rs` (L9–L20): `EventStore::open`, `sddia_event_store::`, `use sddia_event_store`, `StoreMode`, `override_store_mode`, `events.redb`, `.events/`, `.events\`, `concat!('.', "events`, `concat!(".events`. Todos los tests unitarios crearán un repositorio sintético en `tempfile::TempDir` con su propio `SddIA/core/cumulo.paths.json` aislado (cero mutaciones en `.SddIA/` real).

### 5.2 Vacunas unitarias obligatorias (`--lib`)

1. **`sddia-telemetry-rollup --lib` (`aut262_*`):**
   - `aut262_cumulo_resolves_telemetry_anomalies_rel_without_host_paths`
   - `aut262_atomic_write_creates_single_file_without_tmp_leftover`
   - `aut262_idempotent_accumulation_increments_occurrences_duration_pareto_and_dedups_refs`
   - `aut262_zero_backfill_from_seeded_executions_and_clusters`
   - `aut262_long_fingerprint_and_raw_code_respect_128_byte_ecryptfs_limit` (aserción explícita `file_name.len() <= 128` y `(file_name + ".tmp").len() <= 128` ante `raw_code`/`context` de 350+ chars)
   - `aut262_rejects_absolute_host_paths_da2_before_disk_write`
2. **`sddia-qa --lib` (`aut262_*` + regresión `aut272_*`):**
   - `aut262_record_friction_request_file_persists_and_accumulates_to_occurrences_2`
   - `aut262_record_friction_non_tty_stdin_and_fail_closed_on_tty_or_malformed_json`
   - `aut262_record_friction_rejects_engine_and_gate_origins_fail_closed`
   - `aut262_record_friction_stdout_pure_json_with_output_schema_and_zero_da2_leaks`
   - `capabilities_manifest::tests::aut272_cli_flags_parity_with_slugs` (paridad 1:1 con `"record-friction"` registrado)

### 5.3 Compilación y puertas de cierre

- Recompilación release de cápsulas afectadas (`sddia-qa` y workspace si aplica) -> `KA-TOR-01` (`sddia-qa verify-compiled-capsules --json`): `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`.
- `sddia-qa gate-eda-unit-no-real-backend --json` -> `ok: true`, `violation_count: 0`.
- `sddia-qa capabilities-manifest --json` -> `record-friction` presente en `qa_commands[]` con `cli_flags` (`--json`, `--request-file`).
- Smoke CLI aislado sobre un `TempDir` o sin dejar residuos en worktree versionado (`porcelain_count` limpio al cierre, `0` mutaciones en `.SddIA/telemetry/anomalies/` de instancia no limpiadas).
- `0` regresiones respecto a la línea base PD (`77` `[BYPASS_PROVISIONAL_IDE]`, `15.0`/PBI en `2026-12-G`; `rework_ratio` de tarjetas `0.000`, `0.698` diario `2026-12-15`).

---

## 6. Fuera de alcance (reafirmado)

- Backfill o migración histórica desde `.SddIA/telemetry/executions/` o `.SddIA/telemetry/clusters/`.
- Inferencia de fricciones desde prosa libre o NLP.
- Mutación del contrato `AnomalyRecord` / `anomaly_fingerprint` de `AUT-261`.
- Dependencia inversa `sddia-telemetry-rollup -> execute-process`.
- Edición de código `.rs`, compilación o ejecución de tests durante Tiempo 1 (`stop_after: ["design"]`).
