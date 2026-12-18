//! Tipos tipados alineados a `eda.event_manager` **2.1.0** (AUT-219 / MAN-43).

use std::fmt;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::error::EventManagerError;

/// Versión de contrato que implementan los adapters built-in / mock.
pub const CONTRACT_VERSION: &str = "2.1.0";

/// Rango SemVer canónico exigido por el host (`^2.0.0` acepta 2.1.x).
pub const REQUIRED_CONTRACT_RANGE: &str = "^2.0.0";

/// Identificador de contrato Genoma.
pub const CONTRACT_ID: &str = "eda.event_manager";

/// Reloj inyectable del ciclo efímero (L-CLOCK).
pub trait Clock: Send + Sync {
    fn now_unix_s(&self) -> i64;
}

/// Reloj de pared (producción).
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now_unix_s(&self) -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0)
    }
}

/// Reloj determinista para suite/tests (cero `sleep`).
#[derive(Debug)]
pub struct ManualClock {
    now: AtomicI64,
    /// Si se fija, `set`/`advance` espejan el valor (paridad External/FileClock).
    mirror: Mutex<Option<PathBuf>>,
}

impl ManualClock {
    pub fn new(start_unix_s: i64) -> Self {
        Self {
            now: AtomicI64::new(start_unix_s),
            mirror: Mutex::new(None),
        }
    }

    /// Espeja automáticamente cada mutación hacia `path` (FileClock del hijo).
    pub fn mirror_to_file(&self, path: impl Into<PathBuf>) -> std::io::Result<()> {
        let path = path.into();
        self.write_to_file(&path)?;
        *self.mirror.lock().expect("mirror lock") = Some(path);
        Ok(())
    }

    pub fn set(&self, unix_s: i64) {
        self.now.store(unix_s, Ordering::SeqCst);
        self.sync_mirror();
    }

    pub fn advance(&self, by_s: i64) {
        let _ = self.now.fetch_add(by_s, Ordering::SeqCst);
        self.sync_mirror();
    }

    /// Materializa el instante actual en fichero (paridad External/FileClock).
    pub fn write_to_file(&self, path: impl AsRef<Path>) -> std::io::Result<()> {
        std::fs::write(path, self.now_unix_s().to_string())
    }

    fn sync_mirror(&self) {
        if let Ok(g) = self.mirror.lock() {
            if let Some(ref path) = *g {
                let _ = std::fs::write(path, self.now_unix_s().to_string());
            }
        }
    }
}

impl Clock for ManualClock {
    fn now_unix_s(&self) -> i64 {
        self.now.load(Ordering::SeqCst)
    }
}

/// Reloj leído de un fichero en cada consulta (dummy External + ManualClock padre).
#[derive(Debug, Clone)]
pub struct FileClock {
    path: PathBuf,
}

impl FileClock {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }
}

impl Clock for FileClock {
    fn now_unix_s(&self) -> i64 {
        std::fs::read_to_string(&self.path)
            .ok()
            .and_then(|s| s.trim().parse().ok())
            .unwrap_or(0)
    }
}

fn default_telemetry_ttl() -> u64 {
    3600
}
fn default_dlq_ttl() -> u64 {
    1_209_600
}
fn default_unsubscribed_ttl() -> u64 {
    300
}
fn default_dlt_seal_ttl() -> u64 {
    2_592_000
}

/// Política de barrido TTL (op 20 / L-SWEEP).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SweepPolicy {
    /// Obligatorio; sin default de contrato.
    pub processed_grace_ttl_s: u64,
    #[serde(default = "default_telemetry_ttl")]
    pub telemetry_max_ttl_s: u64,
    #[serde(default = "default_dlq_ttl")]
    pub dlq_ttl_s: u64,
    #[serde(default = "default_unsubscribed_ttl")]
    pub unsubscribed_ttl_s: u64,
    #[serde(default = "default_dlt_seal_ttl")]
    pub dlt_seal_ttl_s: u64,
    pub batch_limit: u32,
    pub purge_orphan_deliveries: bool,
}

impl SweepPolicy {
    pub fn for_suite(processed_grace_ttl_s: u64, batch_limit: u32) -> Self {
        Self {
            processed_grace_ttl_s,
            telemetry_max_ttl_s: default_telemetry_ttl(),
            dlq_ttl_s: default_dlq_ttl(),
            unsubscribed_ttl_s: default_unsubscribed_ttl(),
            dlt_seal_ttl_s: default_dlt_seal_ttl(),
            batch_limit,
            purge_orphan_deliveries: true,
        }
    }
}

/// Contadores exactos del lote `sweep_expired`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct SweepExpiredResult {
    pub processed_purged: u32,
    pub telemetry_purged: u32,
    pub dlq_purged: u32,
    pub unsubscribed_purged: u32,
    pub dlt_seals_purged: u32,
    pub orphan_deliveries_purged: u32,
    pub has_more: bool,
}

/// Resultado de higiene física `maintain` (op 21).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct MaintainResult {
    pub supported: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compacted: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parts_removed: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shrink_to_fit: Option<bool>,
}

/// Helper: ¿la clave de entrega Legacy está asociada a `event_id`?
pub fn legacy_delivery_key_matches(event_id: &str, delivery_key: &str) -> bool {
    if delivery_key == event_id {
        return true;
    }
    delivery_key
        .strip_prefix(event_id)
        .map(|rest| rest.starts_with(':'))
        .unwrap_or(false)
}

/// Familias URI canónicas (L-1). Nunca estados de cola.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum EventFamily {
    Domain,
    Telemetry,
    Orchestration,
}

impl EventFamily {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Domain => "domain",
            Self::Telemetry => "telemetry",
            Self::Orchestration => "orchestration",
        }
    }

    /// Parseo estricto de familia URI (rechaza estados de cola).
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim() {
            "domain" => Ok(Self::Domain),
            "telemetry" => Ok(Self::Telemetry),
            "orchestration" => Ok(Self::Orchestration),
            "pending" | "claimed" | "processed" | "dead_letter" | "dead-letter" | "progress" => {
                Err(format!(
                    "'{raw}' es estado de cola, no familia URI (L-1)"
                ))
            }
            "" => Err("event_family vacío".into()),
            other => Err(format!("event_family inválida: {other}")),
        }
    }

    /// Nivel Filtro C (Canal 2): telemetría = 1, orquestación = 2, dominio = 3.
    pub fn filtro_c_level(self) -> u8 {
        match self {
            Self::Telemetry => 1,
            Self::Orchestration => 2,
            Self::Domain => 3,
        }
    }

    /// Mapea token histórico de publicación FS (`.events/{token}/…`) a familia URI.
    /// `pending`/`claimed`/… → `Domain` (estado queda detrás del puerto).
    pub fn from_publish_token(token: &str) -> Result<Self, String> {
        match token.trim().trim_start_matches("./") {
            "domain" | "pending" | "claimed" | "processed" | "dead_letter" | "dead-letter" => {
                Ok(Self::Domain)
            }
            "telemetry" => Ok(Self::Telemetry),
            "orchestration" | "progress" => Ok(Self::Orchestration),
            "" => Err("publish family token vacío".into()),
            other => Err(format!("publish family token desconocido: {other}")),
        }
    }
}

impl fmt::Display for EventFamily {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for EventFamily {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

/// Estados internos de cola (nunca familias URI).
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum EventQueueState {
    #[default]
    Pending,
    Claimed,
    Processed,
    DeadLetter,
}

impl EventQueueState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Claimed => "claimed",
            Self::Processed => "processed",
            Self::DeadLetter => "dead_letter",
        }
    }
}

/// Identidad canónica `eda://{family}/{event_id}` (L-1 / L-2).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct EventUri {
    pub family: EventFamily,
    pub event_id: String,
}

impl EventUri {
    pub fn new(family: EventFamily, event_id: impl Into<String>) -> Result<Self, String> {
        let event_id = event_id.into();
        let trimmed = event_id.trim();
        if trimmed.is_empty() {
            return Err("event_id vacío".into());
        }
        if trimmed.contains('/') || trimmed.contains('\\') {
            return Err("event_id no puede contener separadores de ruta".into());
        }
        Ok(Self {
            family,
            event_id: trimmed.to_string(),
        })
    }

    pub fn parse(raw: &str) -> Result<Self, String> {
        let raw = raw.trim();
        let rest = raw
            .strip_prefix("eda://")
            .ok_or_else(|| format!("EventUri debe empezar por eda:// (got '{raw}')"))?;
        let (fam, id) = rest
            .split_once('/')
            .ok_or_else(|| format!("EventUri sin event_id: '{raw}'"))?;
        let family = EventFamily::parse(fam)?;
        Self::new(family, id)
    }

    pub fn validate(&self) -> Result<(), String> {
        Self::new(self.family, self.event_id.as_str()).map(|_| ())
    }

    pub fn as_canonical(&self) -> String {
        format!("eda://{}/{}", self.family.as_str(), self.event_id)
    }
}

impl fmt::Display for EventUri {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.as_canonical())
    }
}

impl FromStr for EventUri {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PublishEcstRequest {
    pub event_uri: EventUri,
    pub event_id: String,
    pub ecst: Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trace_id: Option<String>,
}

impl PublishEcstRequest {
    pub fn new(event_uri: EventUri, ecst: Value, trace_id: Option<String>) -> Self {
        let event_id = event_uri.event_id.clone();
        Self {
            event_uri,
            event_id,
            ecst,
            trace_id,
        }
    }

    pub fn validate(&self) -> Result<(), EventManagerError> {
        if self.event_id != self.event_uri.event_id {
            return Err(EventManagerError::InvalidRequest(
                "event_id must match event_uri.event_id".into(),
            ));
        }
        Ok(())
    }
}

/// Publicación de dominio para tests y call sites sin token de familia explícito.
pub fn publish_request_domain(
    event_id: impl Into<String>,
    ecst: Value,
    trace_id: Option<String>,
) -> PublishEcstRequest {
    let event_id = event_id.into();
    PublishEcstRequest::new(
        EventUri::new(EventFamily::Domain, event_id).expect("event_id"),
        ecst,
        trace_id,
    )
}

pub fn publish_request_family(
    family: EventFamily,
    event_id: impl Into<String>,
    ecst: Value,
    trace_id: Option<String>,
) -> PublishEcstRequest {
    let event_id = event_id.into();
    PublishEcstRequest::new(EventUri::new(family, event_id).expect("event_id"), ecst, trace_id)
}

/// Fila consultable para listados (familia/estado/cursor).
#[derive(Debug, Clone)]
pub struct IndexedEvent {
    pub event_uri: Option<EventUri>,
    pub event_id: String,
    pub ecst: Value,
    pub trace_id: Option<String>,
    pub state: EventQueueState,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PublishEcstResult {
    pub event_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ClaimPendingRequest {
    pub lease_owner: String,
    pub limit: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lease_ttl_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ClaimedEvent {
    pub event_id: String,
    pub ecst: Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trace_id: Option<String>,
    pub lease_owner: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ClaimPendingResult {
    pub events: Vec<ClaimedEvent>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DeliveryStatus {
    Ack,
    Nack,
    Processing,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RecordDeliveryRequest {
    pub event_id: String,
    pub delivery_id: String,
    pub status: DeliveryStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subscriber_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attempt: Option<u32>,
}

/// Registro durable de entrega (MAN-43 O0): FKs explícitas; no inferir desde la clave.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DeliveryRecord {
    pub event_id: String,
    pub delivery_id: String,
    pub status: DeliveryStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subscriber_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attempt: Option<u32>,
}

impl DeliveryRecord {
    pub fn from_request(req: &RecordDeliveryRequest) -> Self {
        Self {
            event_id: req.event_id.clone(),
            delivery_id: req.delivery_id.clone(),
            status: req.status,
            subscriber_id: req.subscriber_id.clone(),
            attempt: req.attempt,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MoveToDlqRequest {
    pub event_id: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ReplayDlqRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub all: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AppendTraceRequest {
    pub trace_id: String,
    pub frame: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HandshakeVersionRequest {
    pub requested_range: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HandshakeVersionResult {
    pub contract: String,
    pub contract_version: String,
    pub compatible: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GetEventRequest {
    pub event_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GetEventResult {
    pub event_id: String,
    pub ecst: Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trace_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ListPendingRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ListedPendingEvent {
    pub event_id: String,
    pub ecst: Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trace_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ListPendingResult {
    pub events: Vec<ListedPendingEvent>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ListDlqRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ListedDlqEvent {
    pub event_id: String,
    pub reason: String,
    pub ecst: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ListDlqResult {
    pub events: Vec<ListedDlqEvent>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ListTracesRequest {
    pub trace_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ListTracesResult {
    pub frames: Vec<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PurgeEventRequest {
    pub event_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ListEventsRequest {
    /// Familia URI como string (`domain`|`telemetry`|`orchestration`) o vacío.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub family: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<EventQueueState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ListedEvent {
    pub event_id: String,
    pub ecst: Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trace_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ListEventsResult {
    pub events: Vec<ListedEvent>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
}

/// Defecto contractual Filtro C (excluye telemetría HF).
pub fn default_filtro_c_levels() -> Vec<u8> {
    vec![2, 3]
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SubscribeEventsRequest {
    pub cursor: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub levels: Option<Vec<u8>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub family: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SubscribedEvent {
    pub seq: u64,
    pub event_id: String,
    pub level: u8,
    pub ecst: Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trace_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event_uri: Option<EventUri>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SubscribeEventsResult {
    pub events: Vec<SubscribedEvent>,
    pub next_cursor: u64,
    pub has_more: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct ListDeliveriesRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subscriber_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<DeliveryStatus>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ListedDelivery {
    pub delivery_id: String,
    pub event_id: String,
    pub status: DeliveryStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subscriber_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ListDeliveriesResult {
    pub deliveries: Vec<ListedDelivery>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
}

/// Barrido de terminales (sustituye sweeper FS — L-6).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct ListTerminalEventsRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub family: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

pub type ListTerminalEventsResult = ListEventsResult;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SealDltRequest {
    pub event_id: String,
    pub tx_hash: String,
    pub digest: String,
    pub scope: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GetDltSealRequest {
    pub event_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GetDltSealResult {
    pub event_id: String,
    pub tx_hash: String,
    pub digest: String,
    pub scope: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ListProgressRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trace_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub correlation_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ListProgressResult {
    pub frames: Vec<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct VerifyInlineEcstRequest {
    pub event_id: String,
    pub ecst: Value,
}

/// Manifiesto dual-version de un implementador.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DualVersionManifest {
    pub capsule_version: String,
    pub implements_contract: ImplementsContract,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ImplementsContract {
    pub contract: String,
    pub contract_version: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schema_uri: Option<String>,
}

impl DualVersionManifest {
    pub fn builtin_v2(capsule_version: &str) -> Self {
        Self {
            capsule_version: capsule_version.to_string(),
            implements_contract: ImplementsContract {
                contract: CONTRACT_ID.to_string(),
                contract_version: CONTRACT_VERSION.to_string(),
                schema_uri: Some(
                    "https://sddia.local/capability-contracts/eda.event_manager.v1.schema.json"
                        .to_string(),
                ),
            },
        }
    }

    /// Alias histórico; apunta al manifiesto v2 (sin dualidad productiva).
    pub fn builtin_v1(capsule_version: &str) -> Self {
        Self::builtin_v2(capsule_version)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_uri_roundtrip() {
        let uri = EventUri::new(EventFamily::Domain, "abc-1").unwrap();
        assert_eq!(uri.as_canonical(), "eda://domain/abc-1");
        assert_eq!(EventUri::parse("eda://domain/abc-1").unwrap(), uri);
    }

    #[test]
    fn rejects_queue_state_as_family() {
        assert!(EventFamily::parse("pending").is_err());
        assert!(EventUri::parse("eda://pending/x").is_err());
    }

    #[test]
    fn publish_token_maps_pending_to_domain() {
        assert_eq!(
            EventFamily::from_publish_token("pending").unwrap(),
            EventFamily::Domain
        );
    }

    #[test]
    fn builtin_v2_schema_uri_resolves_to_catalog_schema() {
        let m = DualVersionManifest::builtin_v2("0.1.0-lab");
        let uri = m
            .implements_contract
            .schema_uri
            .as_deref()
            .expect("schema_uri");
        assert!(uri.ends_with("eda.event_manager.v1.schema.json"));
        assert_eq!(
            m.implements_contract.contract_version,
            CONTRACT_VERSION
        );
    }
}
