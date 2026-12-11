//! FsEventAdapter — EventManagerPort sobre árbol de ficheros (`eda.event_manager` **2.1.0**).

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sddia_core::ports::event_manager::{
    filter_and_page_events, filter_terminal_events, indexed_from_parts, legacy_delivery_key_matches,
    page_deliveries, AppendTraceRequest, ClaimPendingRequest, ClaimPendingResult, ClaimedEvent,
    Clock, DeliveryRecord, DeliveryStatus, DualVersionManifest, EventFamily, EventManagerError,
    EventManagerPort, EventQueueState, EventUri, GetDltSealRequest, GetDltSealResult,
    GetEventRequest, GetEventResult, HandshakeVersionRequest, HandshakeVersionResult,
    IndexedEvent, ListDeliveriesRequest, ListDeliveriesResult, ListDlqRequest, ListDlqResult,
    ListEventsRequest, ListEventsResult, ListPendingRequest, ListPendingResult, ListedDelivery,
    ListedDlqEvent, ListedPendingEvent, ListTerminalEventsRequest, ListTracesRequest,
    ListTracesResult, MaintainResult, MoveToDlqRequest, PublishEcstRequest, PublishEcstResult,
    PurgeEventRequest, RecordDeliveryRequest, ReplayDlqRequest, SealDltRequest, SweepExpiredResult,
    SweepPolicy, SystemClock, CONTRACT_ID, CONTRACT_VERSION,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredEvent {
    event_id: String,
    ecst: Value,
    trace_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    event_uri: Option<EventUri>,
    #[serde(default)]
    ingested_at_unix_s: i64,
    #[serde(default)]
    state_changed_at_unix_s: i64,
}

impl StoredEvent {
    fn touch(&mut self, now: i64) {
        self.state_changed_at_unix_s = now;
    }

    fn is_telemetry(&self) -> bool {
        self.event_uri
            .as_ref()
            .map(|u| matches!(u.family, EventFamily::Telemetry))
            .unwrap_or(false)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct LeaseRec {
    event_id: String,
    owner: String,
    until_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct DlqRec {
    event: StoredEvent,
    reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredSeal {
    event_id: String,
    tx_hash: String,
    digest: String,
    scope: String,
    #[serde(default)]
    sealed_at_unix_s: i64,
}

impl StoredSeal {
    fn to_result(&self) -> GetDltSealResult {
        GetDltSealResult {
            event_id: self.event_id.clone(),
            tx_hash: self.tx_hash.clone(),
            digest: self.digest.clone(),
            scope: self.scope.clone(),
        }
    }
}

#[derive(Debug, Clone)]
enum ParsedDelivery {
    Record(DeliveryRecord),
    Legacy(DeliveryStatus),
}

fn parse_delivery_path(path: &Path) -> Result<ParsedDelivery, EventManagerError> {
    let raw = fs::read(path).map_err(storage)?;
    parse_delivery_bytes(&raw)
}

fn parse_delivery_bytes(bytes: &[u8]) -> Result<ParsedDelivery, EventManagerError> {
    if let Ok(rec) = serde_json::from_slice::<DeliveryRecord>(bytes) {
        if !rec.event_id.is_empty() && !rec.delivery_id.is_empty() {
            return Ok(ParsedDelivery::Record(rec));
        }
    }
    if let Ok(status) = serde_json::from_slice::<DeliveryStatus>(bytes) {
        return Ok(ParsedDelivery::Legacy(status));
    }
    Err(json_err("unrecognized delivery payload"))
}

pub struct FsEventAdapter {
    root: PathBuf,
    clock: Arc<dyn Clock>,
}

impl FsEventAdapter {
    pub fn open(root: impl AsRef<Path>) -> Result<Self, EventManagerError> {
        Self::open_with_clock(root, Arc::new(SystemClock))
    }

    pub fn open_with_clock(
        root: impl AsRef<Path>,
        clock: Arc<dyn Clock>,
    ) -> Result<Self, EventManagerError> {
        let root = root.as_ref().to_path_buf();
        fs::create_dir_all(&root).map_err(storage)?;
        for d in [
            "events",
            "leases",
            "deliveries",
            "dlq",
            "processed",
            "traces",
            "meta",
            "meta/dlt_seals",
        ] {
            fs::create_dir_all(root.join(d)).map_err(storage)?;
        }
        let a = Self { root, clock };
        a.seal_manifest()?;
        Ok(a)
    }

    pub fn seed_legacy_delivery(
        &self,
        event_id: &str,
        delivery_id: &str,
        status: DeliveryStatus,
    ) -> Result<(), EventManagerError> {
        let _ = event_id;
        let path = self.dir("deliveries").join(format!("{delivery_id}.json"));
        Self::write_atomic_json(&path, &status)
    }

    pub fn count_legacy_for_event(&self, event_id: &str) -> Result<usize, EventManagerError> {
        let mut n = 0usize;
        for ent in fs::read_dir(self.dir("deliveries")).map_err(storage)?.flatten() {
            let path = ent.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let stem = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("");
            if !legacy_delivery_key_matches(event_id, stem) {
                continue;
            }
            if matches!(parse_delivery_path(&path)?, ParsedDelivery::Legacy(_)) {
                n += 1;
            }
        }
        Ok(n)
    }

    fn dir(&self, name: &str) -> PathBuf {
        self.root.join(name)
    }

    fn event_path(&self, id: &str) -> PathBuf {
        self.dir("events").join(format!("{id}.json"))
    }

    fn lease_path(&self, id: &str) -> PathBuf {
        self.dir("leases").join(format!("{id}.json"))
    }

    fn dlq_path(&self, id: &str) -> PathBuf {
        self.dir("dlq").join(format!("{id}.json"))
    }

    fn processed_path(&self, id: &str) -> PathBuf {
        self.dir("processed").join(format!("{id}.json"))
    }

    fn collect_indexed(&self) -> Result<Vec<IndexedEvent>, EventManagerError> {
        self.expire_leases()?;
        let mut rows = Vec::new();
        for ent in fs::read_dir(self.dir("events")).map_err(storage)?.flatten() {
            let path = ent.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let id = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string();
            let stored: StoredEvent = FsEventAdapter::read_json(&path)?;
            let state = if self.lease_path(&id).is_file() {
                EventQueueState::Claimed
            } else {
                EventQueueState::Pending
            };
            rows.push(indexed_from_parts(
                stored.event_uri.clone(),
                stored.event_id,
                stored.ecst,
                stored.trace_id,
                state,
            ));
        }
        for ent in fs::read_dir(self.dir("processed")).map_err(storage)?.flatten() {
            let path = ent.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let stored: StoredEvent = FsEventAdapter::read_json(&path)?;
            rows.push(indexed_from_parts(
                stored.event_uri.clone(),
                stored.event_id,
                stored.ecst,
                stored.trace_id,
                EventQueueState::Processed,
            ));
        }
        for ent in fs::read_dir(self.dir("dlq")).map_err(storage)?.flatten() {
            let path = ent.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let rec: DlqRec = FsEventAdapter::read_json(&path)?;
            rows.push(indexed_from_parts(
                rec.event.event_uri.clone(),
                rec.event.event_id,
                rec.event.ecst,
                rec.event.trace_id,
                EventQueueState::DeadLetter,
            ));
        }
        Ok(rows)
    }

    fn dlt_seal_path(&self, id: &str) -> PathBuf {
        self.dir("meta").join("dlt_seals").join(format!("{id}.json"))
    }

    fn manifest(&self) -> DualVersionManifest {
        DualVersionManifest::builtin_v2("1.0.0")
    }

    fn write_atomic_json(path: &Path, val: &impl Serialize) -> Result<(), EventManagerError> {
        let _parent = path.parent().ok_or_else(|| EventManagerError::Storage("no parent".into()))?;
        let tmp = path.with_extension("json.part");
        let bytes = serde_json::to_vec_pretty(val).map_err(json_err)?;
        fs::write(&tmp, bytes).map_err(storage)?;
        fs::rename(&tmp, path).map_err(storage)?;
        Ok(())
    }

    fn read_json<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T, EventManagerError> {
        let raw = fs::read_to_string(path).map_err(storage)?;
        serde_json::from_str(&raw).map_err(json_err)
    }

    fn seal_manifest(&self) -> Result<(), EventManagerError> {
        let p = self.dir("meta").join("manifest.json");
        Self::write_atomic_json(&p, &self.manifest())
    }

    fn now_unix_s(&self) -> i64 {
        self.clock.now_unix_s()
    }

    fn now_ms(&self) -> u64 {
        (self.now_unix_s().max(0) as u64).saturating_mul(1000)
    }

    fn expire_leases(&self) -> Result<(), EventManagerError> {
        let now = self.now_ms();
        let leases_dir = self.dir("leases");
        for ent in fs::read_dir(&leases_dir).map_err(storage)? {
            let ent = ent.map_err(storage)?;
            let path = ent.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let rec: LeaseRec = match Self::read_json(&path) {
                Ok(r) => r,
                Err(_) => continue,
            };
            if rec.until_ms <= now {
                let _ = fs::remove_file(&path);
            }
        }
        Ok(())
    }

    pub fn load_traces(&self, trace_id: &str) -> Result<Vec<Value>, EventManagerError> {
        let p = self.dir("traces").join(format!("{trace_id}.json"));
        if !p.is_file() {
            return Ok(Vec::new());
        }
        Self::read_json(&p)
    }

    fn live_event_ids(&self) -> Result<BTreeSet<String>, EventManagerError> {
        let mut ids = BTreeSet::new();
        for dir in ["events", "processed", "dlq"] {
            for ent in fs::read_dir(self.dir(dir)).map_err(storage)?.flatten() {
                let path = ent.path();
                if path.extension().and_then(|e| e.to_str()) != Some("json") {
                    continue;
                }
                if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                    ids.insert(stem.to_string());
                }
            }
        }
        Ok(ids)
    }

    fn purge_event_inner(&self, event_id: &str) -> Result<(), EventManagerError> {
        let trace_id = match self.get_event(GetEventRequest {
            event_id: event_id.to_string(),
        }) {
            Ok(ev) => ev.trace_id,
            Err(EventManagerError::NotFound(_)) => None,
            Err(e) => return Err(e),
        };

        let ep = self.event_path(event_id);
        let dp = self.dlq_path(event_id);
        let pp = self.processed_path(event_id);
        let removed = ep.is_file() || dp.is_file() || pp.is_file();
        if ep.is_file() {
            fs::remove_file(&ep).map_err(storage)?;
        }
        if dp.is_file() {
            fs::remove_file(&dp).map_err(storage)?;
        }
        if pp.is_file() {
            fs::remove_file(&pp).map_err(storage)?;
        }
        let _ = fs::remove_file(self.lease_path(event_id));
        if !removed {
            return Err(EventManagerError::NotFound(event_id.to_string()));
        }

        let deliveries_dir = self.dir("deliveries");
        for ent in fs::read_dir(&deliveries_dir).map_err(storage)?.flatten() {
            let path = ent.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let stem = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string();
            let raw = fs::read(&path).map_err(storage)?;
            let should_remove = match parse_delivery_bytes(&raw) {
                Ok(ParsedDelivery::Record(record)) => record.event_id == event_id,
                Ok(ParsedDelivery::Legacy(_)) => legacy_delivery_key_matches(event_id, &stem),
                Err(_) => false,
            };
            if should_remove {
                let _ = fs::remove_file(&path);
            }
        }

        let _ = fs::remove_file(self.dlt_seal_path(event_id));

        if let Some(tid) = trace_id.filter(|t| !t.trim().is_empty()) {
            let tp = self.dir("traces").join(format!("{tid}.json"));
            let _ = fs::remove_file(tp);
        }
        Ok(())
    }
}

fn storage<E: std::fmt::Display>(e: E) -> EventManagerError {
    EventManagerError::Storage(e.to_string())
}

fn json_err<E: std::fmt::Display>(e: E) -> EventManagerError {
    EventManagerError::Storage(format!("json: {e}"))
}

impl EventManagerPort for FsEventAdapter {
    fn publish_ecst(
        &self,
        req: PublishEcstRequest,
    ) -> Result<PublishEcstResult, EventManagerError> {
        req.validate()?;
        let now = self.now_unix_s();
        let stored = StoredEvent {
            event_id: req.event_id.clone(),
            ecst: req.ecst,
            trace_id: req.trace_id,
            event_uri: Some(req.event_uri.clone()),
            ingested_at_unix_s: now,
            state_changed_at_unix_s: now,
        };
        let ep = self.event_path(&req.event_id);
        if ep.is_file() {
            return Err(EventManagerError::already_exists("event", req.event_id.clone()));
        }
        let dp = self.dlq_path(&req.event_id);
        if dp.is_file() {
            return Err(EventManagerError::already_exists("event", req.event_id.clone()));
        }
        let pp = self.processed_path(&req.event_id);
        if pp.is_file() {
            return Err(EventManagerError::already_exists("event", req.event_id.clone()));
        }
        FsEventAdapter::write_atomic_json(&ep, &stored)?;
        Ok(PublishEcstResult {
            event_id: req.event_id,
        })
    }

    fn claim_pending(
        &self,
        req: ClaimPendingRequest,
    ) -> Result<ClaimPendingResult, EventManagerError> {
        self.expire_leases()?;
        let now_ms = self.now_ms();
        let now_s = self.now_unix_s();
        let ttl = req.lease_ttl_ms.unwrap_or(30_000);
        let mut taken = Vec::new();
        let mut ids: Vec<String> = fs::read_dir(self.dir("events"))
            .map_err(storage)?
            .filter_map(|e| e.ok())
            .filter_map(|e| {
                e.path()
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .map(|s| s.to_string())
            })
            .collect();
        ids.sort();
        for id in ids {
            if taken.len() as u32 >= req.limit {
                break;
            }
            let lp = self.lease_path(&id);
            if lp.is_file() {
                continue;
            }
            let ep = self.event_path(&id);
            let mut stored: StoredEvent = FsEventAdapter::read_json(&ep)?;
            stored.touch(now_s);
            FsEventAdapter::write_atomic_json(&ep, &stored)?;
            let lease = LeaseRec {
                event_id: id.clone(),
                owner: req.lease_owner.clone(),
                until_ms: now_ms.saturating_add(ttl),
            };
            FsEventAdapter::write_atomic_json(&lp, &lease)?;
            taken.push(ClaimedEvent {
                event_id: stored.event_id,
                ecst: stored.ecst,
                trace_id: stored.trace_id,
                lease_owner: req.lease_owner.clone(),
            });
        }
        Ok(ClaimPendingResult { events: taken })
    }

    fn record_delivery(&self, req: RecordDeliveryRequest) -> Result<(), EventManagerError> {
        let now = self.now_unix_s();
        let del = self.dir("deliveries").join(format!("{}.json", req.delivery_id));
        if del.is_file() {
            let ack_dup = match parse_delivery_path(&del)? {
                ParsedDelivery::Record(r) => {
                    r.status == DeliveryStatus::Ack && req.status == DeliveryStatus::Ack
                }
                ParsedDelivery::Legacy(s) => {
                    s == DeliveryStatus::Ack && req.status == DeliveryStatus::Ack
                }
            };
            if ack_dup {
                return Ok(());
            }
        }
        let record = DeliveryRecord::from_request(&req);
        FsEventAdapter::write_atomic_json(&del, &record)?;

        match req.status {
            DeliveryStatus::Processing => {}
            DeliveryStatus::Ack => {
                let _ = fs::remove_file(self.lease_path(&req.event_id));
                let ep = self.event_path(&req.event_id);
                let mut stored: StoredEvent = FsEventAdapter::read_json(&ep)
                    .map_err(|_| EventManagerError::NotFound(req.event_id.clone()))?;
                stored.touch(now);
                fs::remove_file(&ep).map_err(storage)?;
                FsEventAdapter::write_atomic_json(&self.processed_path(&req.event_id), &stored)?;
            }
            DeliveryStatus::Nack => {
                let _ = fs::remove_file(self.lease_path(&req.event_id));
                let ep = self.event_path(&req.event_id);
                if ep.is_file() {
                    let mut stored: StoredEvent = FsEventAdapter::read_json(&ep)?;
                    stored.touch(now);
                    FsEventAdapter::write_atomic_json(&ep, &stored)?;
                }
            }
        }
        Ok(())
    }

    fn move_to_dlq(&self, req: MoveToDlqRequest) -> Result<(), EventManagerError> {
        let now = self.now_unix_s();
        let ep = self.event_path(&req.event_id);
        let mut stored: StoredEvent = FsEventAdapter::read_json(&ep)
            .map_err(|_| EventManagerError::NotFound(req.event_id.clone()))?;
        stored.touch(now);
        let _ = fs::remove_file(self.lease_path(&req.event_id));
        fs::remove_file(&ep).map_err(storage)?;
        let rec = DlqRec {
            event: stored,
            reason: req.reason,
        };
        FsEventAdapter::write_atomic_json(&self.dlq_path(&req.event_id), &rec)?;
        Ok(())
    }

    fn replay_dlq(&self, req: ReplayDlqRequest) -> Result<(), EventManagerError> {
        let now = self.now_unix_s();
        let ids: Vec<String> = if req.all.unwrap_or(false) {
            fs::read_dir(self.dir("dlq"))
                .map_err(storage)?
                .filter_map(|e| e.ok())
                .filter_map(|e| {
                    e.path()
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .map(|s| s.to_string())
                })
                .collect()
        } else if let Some(id) = req.event_id.clone() {
            vec![id]
        } else {
            return Err(EventManagerError::InvalidRequest(
                "replay_dlq requires event_id or all=true".into(),
            ));
        };

        for id in ids {
            let dp = self.dlq_path(&id);
            let mut rec: DlqRec = FsEventAdapter::read_json(&dp)
                .map_err(|_| EventManagerError::NotFound(id.clone()))?;
            rec.event.touch(now);
            fs::remove_file(&dp).map_err(storage)?;
            FsEventAdapter::write_atomic_json(&self.event_path(&id), &rec.event)?;
        }
        Ok(())
    }

    fn append_trace(&self, req: AppendTraceRequest) -> Result<(), EventManagerError> {
        let p = self.dir("traces").join(format!("{}.json", req.trace_id));
        let mut frames: Vec<Value> = if p.is_file() {
            FsEventAdapter::read_json(&p)?
        } else {
            Vec::new()
        };
        frames.push(req.frame);
        FsEventAdapter::write_atomic_json(&p, &frames)?;
        Ok(())
    }

    fn get_event(&self, req: GetEventRequest) -> Result<GetEventResult, EventManagerError> {
        let ep = self.event_path(&req.event_id);
        if ep.is_file() {
            let stored: StoredEvent = FsEventAdapter::read_json(&ep)?;
            return Ok(GetEventResult {
                event_id: stored.event_id,
                ecst: stored.ecst,
                trace_id: stored.trace_id,
            });
        }
        let pp = self.processed_path(&req.event_id);
        if pp.is_file() {
            let stored: StoredEvent = FsEventAdapter::read_json(&pp)?;
            return Ok(GetEventResult {
                event_id: stored.event_id,
                ecst: stored.ecst,
                trace_id: stored.trace_id,
            });
        }
        let dp = self.dlq_path(&req.event_id);
        if dp.is_file() {
            let rec: DlqRec = FsEventAdapter::read_json(&dp)?;
            return Ok(GetEventResult {
                event_id: rec.event.event_id,
                ecst: rec.event.ecst,
                trace_id: rec.event.trace_id,
            });
        }
        Err(EventManagerError::NotFound(req.event_id))
    }

    fn list_pending(
        &self,
        req: ListPendingRequest,
    ) -> Result<ListPendingResult, EventManagerError> {
        self.expire_leases()?;
        let limit = req.limit.unwrap_or(u32::MAX) as usize;
        let mut events = Vec::new();
        let mut ids: Vec<String> = fs::read_dir(self.dir("events"))
            .map_err(storage)?
            .filter_map(|e| e.ok())
            .filter_map(|e| {
                e.path()
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .map(str::to_string)
            })
            .collect();
        ids.sort();
        for id in ids {
            if events.len() >= limit {
                break;
            }
            if self.lease_path(&id).is_file() {
                continue;
            }
            let stored: StoredEvent = FsEventAdapter::read_json(&self.event_path(&id))?;
            events.push(ListedPendingEvent {
                event_id: stored.event_id,
                ecst: stored.ecst,
                trace_id: stored.trace_id,
            });
        }
        Ok(ListPendingResult { events })
    }

    fn list_dlq(&self, req: ListDlqRequest) -> Result<ListDlqResult, EventManagerError> {
        let limit = req.limit.unwrap_or(u32::MAX) as usize;
        let mut events = Vec::new();
        for ent in fs::read_dir(self.dir("dlq")).map_err(storage)?.flatten() {
            if events.len() >= limit {
                break;
            }
            let id = ent
                .path()
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string();
            let rec: DlqRec = FsEventAdapter::read_json(&ent.path())?;
            events.push(ListedDlqEvent {
                event_id: id,
                reason: rec.reason,
                ecst: rec.event.ecst,
            });
        }
        Ok(ListDlqResult { events })
    }

    fn list_traces(&self, req: ListTracesRequest) -> Result<ListTracesResult, EventManagerError> {
        let p = self.dir("traces").join(format!("{}.json", req.trace_id));
        let frames: Vec<Value> = if p.is_file() {
            FsEventAdapter::read_json(&p)?
        } else {
            Vec::new()
        };
        Ok(ListTracesResult { frames })
    }

    fn purge_event(&self, req: PurgeEventRequest) -> Result<(), EventManagerError> {
        self.purge_event_inner(&req.event_id)
    }

    fn list_deliveries(
        &self,
        req: ListDeliveriesRequest,
    ) -> Result<ListDeliveriesResult, EventManagerError> {
        let mut deliveries = Vec::new();
        for ent in fs::read_dir(self.dir("deliveries")).map_err(storage)?.flatten() {
            let path = ent.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let delivery_id = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string();
            let raw = fs::read(&path).map_err(storage)?;
            let ParsedDelivery::Record(record) = parse_delivery_bytes(&raw)? else {
                continue;
            };
            if let Some(ref eid) = req.event_id {
                if record.event_id != *eid {
                    continue;
                }
            }
            if let Some(ref sub) = req.subscriber_id {
                if record.subscriber_id.as_deref() != Some(sub.as_str()) {
                    continue;
                }
            }
            if let Some(expected) = req.status {
                if record.status != expected {
                    continue;
                }
            }
            deliveries.push(ListedDelivery {
                delivery_id,
                event_id: record.event_id,
                status: record.status,
                subscriber_id: record.subscriber_id.clone(),
            });
        }
        page_deliveries(deliveries, &req)
    }

    fn list_events(
        &self,
        req: ListEventsRequest,
    ) -> Result<ListEventsResult, EventManagerError> {
        filter_and_page_events(self.collect_indexed()?, &req)
    }

    fn list_terminal_events(
        &self,
        req: ListTerminalEventsRequest,
    ) -> Result<ListEventsResult, EventManagerError> {
        filter_terminal_events(self.collect_indexed()?, &req)
    }

    fn handshake_version(
        &self,
        req: HandshakeVersionRequest,
    ) -> Result<HandshakeVersionResult, EventManagerError> {
        sddia_core::ports::event_manager::version_gate(&req.requested_range, CONTRACT_VERSION)?;
        Ok(HandshakeVersionResult {
            contract: CONTRACT_ID.to_string(),
            contract_version: CONTRACT_VERSION.to_string(),
            compatible: true,
        })
    }

    fn seal_dlt(&self, req: SealDltRequest) -> Result<(), EventManagerError> {
        let record = StoredSeal {
            event_id: req.event_id.clone(),
            tx_hash: req.tx_hash,
            digest: req.digest,
            scope: req.scope,
            sealed_at_unix_s: self.now_unix_s(),
        };
        FsEventAdapter::write_atomic_json(&self.dlt_seal_path(&req.event_id), &record)
    }

    fn get_dlt_seal(
        &self,
        req: GetDltSealRequest,
    ) -> Result<GetDltSealResult, EventManagerError> {
        let p = self.dlt_seal_path(&req.event_id);
        if !p.is_file() {
            return Err(EventManagerError::NotFound(req.event_id));
        }
        if let Ok(s) = FsEventAdapter::read_json::<StoredSeal>(&p) {
            return Ok(s.to_result());
        }
        FsEventAdapter::read_json(&p)
    }

    fn sweep_expired(
        &self,
        policy: SweepPolicy,
    ) -> Result<SweepExpiredResult, EventManagerError> {
        let now = self.now_unix_s();
        let mut result = SweepExpiredResult::default();
        let mut budget = policy.batch_limit;
        let mut take = || -> bool {
            if budget == 0 {
                return false;
            }
            budget -= 1;
            true
        };

        let mut processed = Vec::new();
        let mut telemetry = Vec::new();
        let mut dlq_ids = Vec::new();
        let mut seal_ids = Vec::new();

        for ent in fs::read_dir(self.dir("processed")).map_err(storage)?.flatten() {
            let path = ent.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let stored: StoredEvent = match Self::read_json(&path) {
                Ok(s) => s,
                Err(_) => continue,
            };
            let id = stored.event_id.clone();
            if stored.is_telemetry() {
                if now.saturating_sub(stored.state_changed_at_unix_s) as u64
                    >= policy.telemetry_max_ttl_s
                {
                    telemetry.push(id);
                }
            } else if now.saturating_sub(stored.state_changed_at_unix_s) as u64
                >= policy.processed_grace_ttl_s
            {
                processed.push(id);
            }
        }
        for ent in fs::read_dir(self.dir("events")).map_err(storage)?.flatten() {
            let path = ent.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let stored: StoredEvent = match Self::read_json(&path) {
                Ok(s) => s,
                Err(_) => continue,
            };
            if stored.is_telemetry()
                && now.saturating_sub(stored.state_changed_at_unix_s) as u64
                    >= policy.telemetry_max_ttl_s
            {
                telemetry.push(stored.event_id);
            }
        }
        for ent in fs::read_dir(self.dir("dlq")).map_err(storage)?.flatten() {
            let path = ent.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let rec: DlqRec = match Self::read_json(&path) {
                Ok(r) => r,
                Err(_) => continue,
            };
            let id = rec.event.event_id.clone();
            if rec.event.is_telemetry() {
                if now.saturating_sub(rec.event.state_changed_at_unix_s) as u64
                    >= policy.telemetry_max_ttl_s
                {
                    telemetry.push(id);
                }
            } else if now.saturating_sub(rec.event.state_changed_at_unix_s) as u64 >= policy.dlq_ttl_s
            {
                dlq_ids.push(id);
            }
        }
        for ent in fs::read_dir(self.dir("meta").join("dlt_seals"))
            .map_err(storage)?
            .flatten()
        {
            let path = ent.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let sealed_at = if let Ok(s) = Self::read_json::<StoredSeal>(&path) {
                s.sealed_at_unix_s
            } else {
                0
            };
            if now.saturating_sub(sealed_at) as u64 >= policy.dlt_seal_ttl_s {
                if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                    seal_ids.push(stem.to_string());
                }
            }
        }

        for id in processed {
            if !take() {
                result.has_more = true;
                break;
            }
            let _ = self.purge_event_inner(&id);
            result.processed_purged += 1;
        }
        if !result.has_more {
            for id in telemetry {
                if !take() {
                    result.has_more = true;
                    break;
                }
                let _ = self.purge_event_inner(&id);
                result.telemetry_purged += 1;
            }
        }
        if !result.has_more {
            for id in dlq_ids {
                if !take() {
                    result.has_more = true;
                    break;
                }
                let _ = self.purge_event_inner(&id);
                result.dlq_purged += 1;
            }
        }
        if !result.has_more {
            for id in seal_ids {
                if !take() {
                    result.has_more = true;
                    break;
                }
                let _ = fs::remove_file(self.dlt_seal_path(&id));
                result.dlt_seals_purged += 1;
            }
        }

        if !result.has_more && policy.purge_orphan_deliveries {
            let live = self.live_event_ids()?;
            let mut orphans = Vec::new();
            for ent in fs::read_dir(self.dir("deliveries")).map_err(storage)?.flatten() {
                let path = ent.path();
                if path.extension().and_then(|e| e.to_str()) != Some("json") {
                    continue;
                }
                let stem = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_string();
                let raw = match fs::read(&path) {
                    Ok(b) => b,
                    Err(_) => continue,
                };
                let orphan = match parse_delivery_bytes(&raw) {
                    Ok(ParsedDelivery::Record(r)) => !live.contains(&r.event_id),
                    Ok(ParsedDelivery::Legacy(_)) => {
                        let eid = stem.split(':').next().unwrap_or("");
                        !eid.is_empty() && !live.contains(eid)
                    }
                    Err(_) => false,
                };
                if orphan {
                    orphans.push(path);
                }
            }
            for path in orphans {
                if !take() {
                    result.has_more = true;
                    break;
                }
                let _ = fs::remove_file(&path);
                result.orphan_deliveries_purged += 1;
                result.unsubscribed_purged += 1;
            }
        }

        Ok(result)
    }

    fn maintain(&self) -> Result<MaintainResult, EventManagerError> {
        let mut parts_removed = 0u32;
        fn walk_parts(dir: &Path, count: &mut u32) {
            let Ok(rd) = fs::read_dir(dir) else {
                return;
            };
            for ent in rd.flatten() {
                let path = ent.path();
                if path.is_dir() {
                    walk_parts(&path, count);
                    continue;
                }
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
                if name.ends_with(".json.part") {
                    if fs::remove_file(&path).is_ok() {
                        *count = count.saturating_add(1);
                    }
                }
            }
        }
        walk_parts(&self.root, &mut parts_removed);
        Ok(MaintainResult {
            supported: true,
            compacted: None,
            parts_removed: Some(parts_removed),
            shrink_to_fit: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sddia_core::ports::event_manager::{
        run_event_manager_contract_suite_ephemeral, DeliveryStatus, ManualClock,
    };
    use tempfile::tempdir;

    #[test]
    fn contract_suite_on_fs_tempdir() {
        let dir = tempdir().expect("tempdir");
        let clock = Arc::new(ManualClock::new(1_700_000_000));
        let adapter = FsEventAdapter::open_with_clock(dir.path(), clock.clone()).expect("open");
        run_event_manager_contract_suite_ephemeral(
            &adapter,
            clock.as_ref(),
            &|eid, did| {
                adapter
                    .seed_legacy_delivery(eid, did, DeliveryStatus::Ack)
                    .expect("seed");
            },
            &|eid| adapter.count_legacy_for_event(eid).unwrap_or(0),
        );
        let adapter2 = FsEventAdapter::open(dir.path()).expect("reopen");
        let _ = adapter2.manifest();
    }
}
