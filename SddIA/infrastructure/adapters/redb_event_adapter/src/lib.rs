//! RedbEventAdapter — persistencia ACID para `eda.event_manager` **2.1.0**.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::{Arc, RwLock, RwLockReadGuard, RwLockWriteGuard};

use redb::{Database, ReadableTable, TableDefinition};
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
    PurgeEventRequest, RecordDeliveryRequest, ReplayDlqRequest, SealDltRequest,
    SubscribeEventsRequest, SubscribeEventsResult, SweepExpiredResult, SweepPolicy, SystemClock,
    CONTRACT_ID, CONTRACT_VERSION,
};
use sddia_core::ports::event_manager::{
    level_for_subscription_uri, paginate_subscribe_request, SubscriptionEntry,
};
use sddia_core::ports::event_manager::version_gate;

#[cfg(test)]
use std::cell::Cell;

#[cfg(test)]
thread_local! {
    /// Aislamiento por hilo: evita contaminación entre tests `--lib` paralelos (AUT-220 vs AUT-221).
    static TEST_SCHEMA_MANIFEST_LEASE_WRITES: Cell<usize> = const { Cell::new(0) };
}

#[cfg(test)]
pub fn test_reset_write_commits() {
    TEST_SCHEMA_MANIFEST_LEASE_WRITES.with(|c| c.set(0));
}

#[cfg(test)]
pub fn test_write_commits() -> usize {
    TEST_SCHEMA_MANIFEST_LEASE_WRITES.with(|c| c.get())
}

fn note_test_write_commit() {
    #[cfg(test)]
    TEST_SCHEMA_MANIFEST_LEASE_WRITES.with(|c| c.set(c.get() + 1));
}

#[cfg(test)]
thread_local! {
    static TEST_COMPACT_CALLS: Cell<usize> = const { Cell::new(0) };
}

#[cfg(test)]
pub fn test_reset_compact_calls() {
    TEST_COMPACT_CALLS.with(|c| c.set(0));
}

#[cfg(test)]
pub fn test_compact_calls() -> usize {
    TEST_COMPACT_CALLS.with(|c| c.get())
}

fn note_test_compact_call() {
    #[cfg(test)]
    TEST_COMPACT_CALLS.with(|c| c.set(c.get() + 1));
}

const EVENTS: TableDefinition<&str, &[u8]> = TableDefinition::new("em_events");
const LEASES: TableDefinition<&str, &[u8]> = TableDefinition::new("em_leases");
const DELIVERIES: TableDefinition<&str, &[u8]> = TableDefinition::new("em_deliveries");
const DLQ: TableDefinition<&str, &[u8]> = TableDefinition::new("em_dlq");
const PROCESSED: TableDefinition<&str, &[u8]> = TableDefinition::new("em_processed");
const TRACES: TableDefinition<&str, &[u8]> = TableDefinition::new("em_traces");
const META: TableDefinition<&str, &[u8]> = TableDefinition::new("em_meta");
const SUB_BY_SEQ: TableDefinition<u64, &[u8]> = TableDefinition::new("em_sub_seq");
const META_SUBSCRIPTION_HEAD: &str = "subscription_head";

const LEGACY_REDB_TABLES: &[&str] = &[
    "events",
    "family_index",
    "subscriber_delivery",
    "dead_letter_index",
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SanitizeStoreReport {
    pub bytes_before: u64,
    pub bytes_after: u64,
    pub legacy_tables_removed: Vec<String>,
    pub sweep_passes: u32,
    pub sweep: SweepExpiredResult,
    pub compacted: bool,
}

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

pub struct RedbEventAdapter {
    db: RwLock<Database>,
    clock: Arc<dyn Clock>,
}

impl RedbEventAdapter {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, EventManagerError> {
        Self::open_with_clock(path, Arc::new(SystemClock))
    }

    pub fn open_with_clock(
        path: impl AsRef<Path>,
        clock: Arc<dyn Clock>,
    ) -> Result<Self, EventManagerError> {
        let path_ref = path.as_ref();
        let db = if path_ref.exists() {
            Database::open(path_ref).map_err(|e| {
                EventManagerError::Storage(format!("redb open: {e}"))
            })?
        } else {
            if let Some(parent) = path_ref.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            Database::create(path_ref).map_err(|e| {
                EventManagerError::Storage(format!("redb create: {e}"))
            })?
        };
        let adapter = Self {
            db: RwLock::new(db),
            clock,
        };
        adapter.ensure_schema()?;
        adapter.seal_manifest()?;
        Ok(adapter)
    }

    fn db_read(&self) -> Result<RwLockReadGuard<'_, Database>, EventManagerError> {
        self.db
            .read()
            .map_err(|_| EventManagerError::Storage("redb lock poisoned".into()))
    }

    fn db_write(&self) -> Result<RwLockWriteGuard<'_, Database>, EventManagerError> {
        self.db
            .write()
            .map_err(|_| EventManagerError::Storage("redb lock poisoned".into()))
    }

    /// Compactación exclusiva (`Database::compact`) — camino compartido maintain / one_shot.
    fn compact_exclusive(&self) -> Result<bool, EventManagerError> {
        let mut db = self.db_write()?;
        note_test_compact_call();
        db.compact()
            .map_err(|e| EventManagerError::Storage(format!("compact: {e}")))
    }

    pub fn manifest(&self) -> DualVersionManifest {
        DualVersionManifest::builtin_v2("1.0.0")
    }

    /// Elimina tablas Redb abandonadas del layout pre-`em_*` (saneamiento único).
    pub fn drop_legacy_tables(&self) -> Result<Vec<String>, EventManagerError> {
        let txn = self.db_read()?.begin_write().map_err(storage)?;
        let mut removed = Vec::new();
        for name in LEGACY_REDB_TABLES {
            let def = TableDefinition::<&str, &[u8]>::new(name);
            if txn.delete_table(def).map_err(storage)? {
                removed.push((*name).to_string());
            }
        }
        txn.commit().map_err(storage)?;
        Ok(removed)
    }

    /// Respaldar, barrer TTL/huérfanos en bucle y `Database::compact` con handle exclusivo.
    pub fn one_shot_sanitize(
        path: impl AsRef<Path>,
        policy: SweepPolicy,
        backup_to: Option<&Path>,
    ) -> Result<SanitizeStoreReport, EventManagerError> {
        let path_ref = path.as_ref();
        let bytes_before = std::fs::metadata(path_ref)
            .map(|m| m.len())
            .unwrap_or(0);
        if let Some(bkp) = backup_to {
            if let Some(parent) = bkp.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            std::fs::copy(path_ref, bkp).map_err(|e| {
                EventManagerError::Storage(format!("backup copy: {e}"))
            })?;
        }
        let adapter = Self::open(path_ref)?;
        let legacy_tables_removed = adapter.drop_legacy_tables()?;
        let mut sweep = SweepExpiredResult::default();
        let mut passes = 0u32;
        loop {
            passes += 1;
            let batch = adapter.sweep_expired(policy.clone())?;
            let has_more = batch.has_more;
            sweep.orphan_deliveries_purged += batch.orphan_deliveries_purged;
            sweep.unsubscribed_purged += batch.unsubscribed_purged;
            sweep.dlq_purged += batch.dlq_purged;
            sweep.telemetry_purged += batch.telemetry_purged;
            sweep.processed_purged += batch.processed_purged;
            sweep.dlt_seals_purged += batch.dlt_seals_purged;
            sweep.has_more = has_more;
            if !has_more {
                break;
            }
            if passes > 10_000 {
                return Err(EventManagerError::InvalidRequest(
                    "sanitize: sweep budget exceeded".into(),
                ));
            }
        }
        let compacted = adapter.compact_exclusive()?;
        let bytes_after = std::fs::metadata(path_ref)
            .map(|m| m.len())
            .unwrap_or(bytes_before);
        Ok(SanitizeStoreReport {
            bytes_before,
            bytes_after,
            legacy_tables_removed,
            sweep_passes: passes,
            sweep,
            compacted,
        })
    }

    pub fn seed_legacy_delivery(
        &self,
        event_id: &str,
        delivery_id: &str,
        status: DeliveryStatus,
    ) -> Result<(), EventManagerError> {
        let _ = event_id;
        let bytes = serde_json::to_vec(&status).map_err(json_err)?;
        let txn = self.db_read()?.begin_write().map_err(storage)?;
        {
            let mut deliveries = txn.open_table(DELIVERIES).map_err(storage)?;
            deliveries
                .insert(delivery_id, bytes.as_slice())
                .map_err(storage)?;
        }
        txn.commit().map_err(storage)?;
        Ok(())
    }

    pub fn count_legacy_for_event(&self, event_id: &str) -> Result<usize, EventManagerError> {
        let txn = self.db_read()?.begin_read().map_err(storage)?;
        let deliveries = txn.open_table(DELIVERIES).map_err(storage)?;
        let mut n = 0usize;
        for item in deliveries.iter().map_err(storage)? {
            let (k, v) = item.map_err(storage)?;
            let key = k.value();
            if !legacy_delivery_key_matches(event_id, key) {
                continue;
            }
            if matches!(parse_delivery_bytes(v.value())?, ParsedDelivery::Legacy(_)) {
                n += 1;
            }
        }
        Ok(n)
    }

    fn ensure_schema(&self) -> Result<(), EventManagerError> {
        if self.schema_tables_readable().is_ok() {
            return Ok(());
        }
        let txn = self
            .db_read()?
            .begin_write()
            .map_err(|e| EventManagerError::Storage(e.to_string()))?;
        {
            let _ = txn.open_table(EVENTS).map_err(storage)?;
            let _ = txn.open_table(LEASES).map_err(storage)?;
            let _ = txn.open_table(DELIVERIES).map_err(storage)?;
            let _ = txn.open_table(DLQ).map_err(storage)?;
            let _ = txn.open_table(PROCESSED).map_err(storage)?;
            let _ = txn.open_table(TRACES).map_err(storage)?;
            let _ = txn.open_table(META).map_err(storage)?;
        }
        txn.commit().map_err(storage)?;
        note_test_write_commit();
        Ok(())
    }

    fn schema_tables_readable(&self) -> Result<(), EventManagerError> {
        let txn = self.db_read()?.begin_read().map_err(storage)?;
        let _ = txn.open_table(EVENTS).map_err(storage)?;
        let _ = txn.open_table(LEASES).map_err(storage)?;
        let _ = txn.open_table(DELIVERIES).map_err(storage)?;
        let _ = txn.open_table(DLQ).map_err(storage)?;
        let _ = txn.open_table(PROCESSED).map_err(storage)?;
        let _ = txn.open_table(TRACES).map_err(storage)?;
        let _ = txn.open_table(META).map_err(storage)?;
        Ok(())
    }

    fn seal_manifest(&self) -> Result<(), EventManagerError> {
        let bytes = serde_json::to_vec(&self.manifest())
            .map_err(|e| EventManagerError::Storage(e.to_string()))?;
        let txn = self.db_read()?.begin_read().map_err(storage)?;
        let current_matches = {
            let meta = txn.open_table(META).map_err(storage)?;
            meta.get("manifest")
                .map_err(storage)?
                .map(|v| v.value() == bytes.as_slice())
                .unwrap_or(false)
        };
        if current_matches {
            return Ok(());
        }
        let txn = self.db_read()?.begin_write().map_err(storage)?;
        {
            let mut meta = txn.open_table(META).map_err(storage)?;
            meta.insert("manifest", bytes.as_slice()).map_err(storage)?;
        }
        txn.commit().map_err(storage)?;
        note_test_write_commit();
        Ok(())
    }

    fn now_unix_s(&self) -> i64 {
        self.clock.now_unix_s()
    }

    fn now_ms(&self) -> u64 {
        (self.now_unix_s().max(0) as u64).saturating_mul(1000)
    }

    fn expire_leases(&self) -> Result<(), EventManagerError> {
        let now = self.now_ms();
        let txn = self.db_read()?.begin_read().map_err(storage)?;
        let has_expired = {
            let leases = txn.open_table(LEASES).map_err(storage)?;
            let mut found = false;
            for item in leases.iter().map_err(storage)? {
                let (_, v) = item.map_err(storage)?;
                let rec: LeaseRec = serde_json::from_slice(v.value()).map_err(json_err)?;
                if rec.until_ms <= now {
                    found = true;
                    break;
                }
            }
            found
        };
        if !has_expired {
            return Ok(());
        }
        let txn = self.db_read()?.begin_write().map_err(storage)?;
        {
            let mut leases = txn.open_table(LEASES).map_err(storage)?;
            let expired: Vec<String> = {
                let mut out = Vec::new();
                let iter = leases.iter().map_err(storage)?;
                for item in iter {
                    let (k, v) = item.map_err(storage)?;
                    let rec: LeaseRec = serde_json::from_slice(v.value()).map_err(json_err)?;
                    if rec.until_ms <= now {
                        out.push(k.value().to_string());
                    }
                }
                out
            };
            for id in expired {
                let _ = leases.remove(id.as_str()).map_err(storage)?;
            }
        }
        txn.commit().map_err(storage)?;
        note_test_write_commit();
        Ok(())
    }

    fn collect_indexed(&self) -> Result<Vec<IndexedEvent>, EventManagerError> {
        self.expire_leases()?;
        let txn = self.db_read()?.begin_read().map_err(storage)?;
        let events = txn.open_table(EVENTS).map_err(storage)?;
        let leases = txn.open_table(LEASES).map_err(storage)?;
        let processed = txn.open_table(PROCESSED).map_err(storage)?;
        let dlq = txn.open_table(DLQ).map_err(storage)?;
        let mut rows = Vec::new();
        for item in events.iter().map_err(storage)? {
            let (k, v) = item.map_err(storage)?;
            let stored: StoredEvent = serde_json::from_slice(v.value()).map_err(json_err)?;
            let leased = leases.get(k.value()).map_err(storage)?.is_some();
            let state = if leased {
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
        for item in processed.iter().map_err(storage)? {
            let (_, v) = item.map_err(storage)?;
            let stored: StoredEvent = serde_json::from_slice(v.value()).map_err(json_err)?;
            rows.push(indexed_from_parts(
                stored.event_uri.clone(),
                stored.event_id,
                stored.ecst,
                stored.trace_id,
                EventQueueState::Processed,
            ));
        }
        for item in dlq.iter().map_err(storage)? {
            let (_, v) = item.map_err(storage)?;
            let rec: DlqRec = serde_json::from_slice(v.value()).map_err(json_err)?;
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

    fn read_subscription_head(txn: &redb::ReadTransaction) -> Result<u64, EventManagerError> {
        let meta = txn.open_table(META).map_err(storage)?;
        let Some(v) = meta.get(META_SUBSCRIPTION_HEAD).map_err(storage)? else {
            return Ok(0);
        };
        if v.value().len() == 8 {
            let mut buf = [0u8; 8];
            buf.copy_from_slice(v.value());
            return Ok(u64::from_be_bytes(buf));
        }
        Ok(0)
    }

    fn next_subscription_seq(txn: &redb::WriteTransaction) -> Result<u64, EventManagerError> {
        let mut meta = txn.open_table(META).map_err(storage)?;
        let head = match meta.get(META_SUBSCRIPTION_HEAD).map_err(storage)? {
            Some(v) if v.value().len() == 8 => {
                let mut buf = [0u8; 8];
                buf.copy_from_slice(v.value());
                u64::from_be_bytes(buf)
            }
            _ => 0,
        };
        let seq = head.saturating_add(1);
        meta.insert(META_SUBSCRIPTION_HEAD, seq.to_be_bytes().as_slice())
            .map_err(storage)?;
        Ok(seq)
    }

    fn collect_subscription_rows(&self) -> Result<Vec<SubscriptionEntry>, EventManagerError> {
        let txn = self.db_read()?.begin_read().map_err(storage)?;
        let sub = txn.open_table(SUB_BY_SEQ).map_err(storage)?;
        let mut rows = Vec::new();
        for item in sub.iter().map_err(storage)? {
            let (_, v) = item.map_err(storage)?;
            let entry: SubscriptionEntry = serde_json::from_slice(v.value()).map_err(json_err)?;
            rows.push(entry);
        }
        Ok(rows)
    }

    fn subscription_head(&self) -> Result<u64, EventManagerError> {
        let txn = self.db_read()?.begin_read().map_err(storage)?;
        Self::read_subscription_head(&txn)
    }

    pub fn load_traces(&self, trace_id: &str) -> Result<Vec<Value>, EventManagerError> {
        let txn = self.db_read()?.begin_read().map_err(storage)?;
        let table = txn.open_table(TRACES).map_err(storage)?;
        match table.get(trace_id).map_err(storage)? {
            Some(v) => serde_json::from_slice(v.value()).map_err(json_err),
            None => Ok(Vec::new()),
        }
    }

    fn live_event_ids(&self) -> Result<BTreeSet<String>, EventManagerError> {
        let txn = self.db_read()?.begin_read().map_err(storage)?;
        let mut ids = BTreeSet::new();
        for table in [EVENTS, PROCESSED] {
            let t = txn.open_table(table).map_err(storage)?;
            for item in t.iter().map_err(storage)? {
                let (k, _) = item.map_err(storage)?;
                ids.insert(k.value().to_string());
            }
        }
        let dlq = txn.open_table(DLQ).map_err(storage)?;
        for item in dlq.iter().map_err(storage)? {
            let (k, _) = item.map_err(storage)?;
            ids.insert(k.value().to_string());
        }
        Ok(ids)
    }

    fn purge_event_inner(&self, event_id: &str) -> Result<(), EventManagerError> {
        let trace_id = {
            let txn = self.db_read()?.begin_read().map_err(storage)?;
            let events = txn.open_table(EVENTS).map_err(storage)?;
            if let Some(v) = events.get(event_id).map_err(storage)? {
                let stored: StoredEvent = serde_json::from_slice(v.value()).map_err(json_err)?;
                stored.trace_id
            } else if let Some(v) = txn
                .open_table(PROCESSED)
                .map_err(storage)?
                .get(event_id)
                .map_err(storage)?
            {
                let stored: StoredEvent = serde_json::from_slice(v.value()).map_err(json_err)?;
                stored.trace_id
            } else if let Some(v) = txn
                .open_table(DLQ)
                .map_err(storage)?
                .get(event_id)
                .map_err(storage)?
            {
                let rec: DlqRec = serde_json::from_slice(v.value()).map_err(json_err)?;
                rec.event.trace_id
            } else {
                None
            }
        };

        let txn = self.db_read()?.begin_write().map_err(storage)?;
        {
            let mut events = txn.open_table(EVENTS).map_err(storage)?;
            let mut leases = txn.open_table(LEASES).map_err(storage)?;
            let mut dlq = txn.open_table(DLQ).map_err(storage)?;
            let mut processed = txn.open_table(PROCESSED).map_err(storage)?;
            let mut traces = txn.open_table(TRACES).map_err(storage)?;
            let mut deliveries = txn.open_table(DELIVERIES).map_err(storage)?;
            let removed_event = events.remove(event_id).map_err(storage)?.is_some();
            let removed_dlq = dlq.remove(event_id).map_err(storage)?.is_some();
            let removed_processed = processed.remove(event_id).map_err(storage)?.is_some();
            if !removed_event && !removed_dlq && !removed_processed {
                return Err(EventManagerError::NotFound(event_id.to_string()));
            }
            let _ = leases.remove(event_id).map_err(storage)?;

            let delivery_keys: Vec<String> = deliveries
                .iter()
                .map_err(storage)?
                .filter_map(|item| {
                    item.ok().and_then(|(k, v)| {
                        let key = k.value().to_string();
                        match parse_delivery_bytes(v.value()).ok()? {
                            ParsedDelivery::Record(r) if r.event_id == event_id => Some(key),
                            ParsedDelivery::Legacy(_)
                                if legacy_delivery_key_matches(event_id, &key) =>
                            {
                                Some(key)
                            }
                            ParsedDelivery::Record(_) | ParsedDelivery::Legacy(_) => None,
                        }
                    })
                })
                .collect();
            for key in delivery_keys {
                let _ = deliveries.remove(key.as_str()).map_err(storage)?;
            }

            if let Some(tid) = trace_id.filter(|t| !t.trim().is_empty()) {
                let _ = traces.remove(tid.as_str()).map_err(storage)?;
            }
        }
        txn.commit().map_err(storage)?;
        Ok(())
    }
}

fn storage<E: std::fmt::Display>(e: E) -> EventManagerError {
    EventManagerError::Storage(e.to_string())
}

fn json_err<E: std::fmt::Display>(e: E) -> EventManagerError {
    EventManagerError::Storage(format!("json: {e}"))
}

impl EventManagerPort for RedbEventAdapter {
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
        let bytes = serde_json::to_vec(&stored).map_err(json_err)?;
        let txn = self.db_read()?.begin_write().map_err(storage)?;
        {
            let events = txn.open_table(EVENTS).map_err(storage)?;
            if events.get(req.event_id.as_str()).map_err(storage)?.is_some() {
                return Err(EventManagerError::already_exists("event", req.event_id.clone()));
            }
            let dlq = txn.open_table(DLQ).map_err(storage)?;
            if dlq.get(req.event_id.as_str()).map_err(storage)?.is_some() {
                return Err(EventManagerError::already_exists("event", req.event_id.clone()));
            }
            let processed = txn.open_table(PROCESSED).map_err(storage)?;
            if processed.get(req.event_id.as_str()).map_err(storage)?.is_some() {
                return Err(EventManagerError::already_exists("event", req.event_id.clone()));
            }
            drop(dlq);
            drop(processed);
            drop(events);
            let mut events = txn.open_table(EVENTS).map_err(storage)?;
            events
                .insert(req.event_id.as_str(), bytes.as_slice())
                .map_err(storage)?;
            if let Some(level) = level_for_subscription_uri(&Some(req.event_uri.clone())) {
                let seq = Self::next_subscription_seq(&txn)?;
                let entry = SubscriptionEntry {
                    seq,
                    event_id: req.event_id.clone(),
                    level,
                    ecst: stored.ecst.clone(),
                    trace_id: stored.trace_id.clone(),
                    event_uri: Some(req.event_uri.clone()),
                };
                let sub_bytes = serde_json::to_vec(&entry).map_err(json_err)?;
                let mut sub = txn.open_table(SUB_BY_SEQ).map_err(storage)?;
                sub.insert(seq, sub_bytes.as_slice())
                    .map_err(storage)?;
            }
        }
        txn.commit().map_err(storage)?;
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
        let txn = self.db_read()?.begin_write().map_err(storage)?;
        let mut taken = Vec::new();
        {
            let events = txn.open_table(EVENTS).map_err(storage)?;
            let leases = txn.open_table(LEASES).map_err(storage)?;
            let mut candidates = Vec::new();
            for item in events.iter().map_err(storage)? {
                let (k, v) = item.map_err(storage)?;
                let id = k.value().to_string();
                if leases.get(id.as_str()).map_err(storage)?.is_some() {
                    continue;
                }
                let mut stored: StoredEvent = serde_json::from_slice(v.value()).map_err(json_err)?;
                stored.touch(now_s);
                candidates.push(stored);
                if candidates.len() as u32 >= req.limit {
                    break;
                }
            }
            drop(leases);
            drop(events);
            let mut events = txn.open_table(EVENTS).map_err(storage)?;
            let mut leases = txn.open_table(LEASES).map_err(storage)?;
            for ev in candidates {
                let lease = LeaseRec {
                    event_id: ev.event_id.clone(),
                    owner: req.lease_owner.clone(),
                    until_ms: now_ms.saturating_add(ttl),
                };
                let lb = serde_json::to_vec(&lease).map_err(json_err)?;
                leases
                    .insert(ev.event_id.as_str(), lb.as_slice())
                    .map_err(storage)?;
                let eb = serde_json::to_vec(&ev).map_err(json_err)?;
                events
                    .insert(ev.event_id.as_str(), eb.as_slice())
                    .map_err(storage)?;
                taken.push(ClaimedEvent {
                    event_id: ev.event_id,
                    ecst: ev.ecst,
                    trace_id: ev.trace_id,
                    lease_owner: req.lease_owner.clone(),
                });
            }
        }
        txn.commit().map_err(storage)?;
        Ok(ClaimPendingResult { events: taken })
    }

    fn record_delivery(&self, req: RecordDeliveryRequest) -> Result<(), EventManagerError> {
        let now = self.now_unix_s();
        let txn = self.db_read()?.begin_write().map_err(storage)?;
        {
            let mut deliveries = txn.open_table(DELIVERIES).map_err(storage)?;
            if let Some(prev) = deliveries.get(req.delivery_id.as_str()).map_err(storage)? {
                let ack_dup = match parse_delivery_bytes(prev.value())? {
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
            let bytes = serde_json::to_vec(&record).map_err(json_err)?;
            deliveries
                .insert(req.delivery_id.as_str(), bytes.as_slice())
                .map_err(storage)?;
            drop(deliveries);

            match req.status {
                DeliveryStatus::Processing => {}
                DeliveryStatus::Ack => {
                    let mut leases = txn.open_table(LEASES).map_err(storage)?;
                    let _ = leases.remove(req.event_id.as_str()).map_err(storage)?;
                    drop(leases);
                    let mut events = txn.open_table(EVENTS).map_err(storage)?;
                    let raw_bytes = events
                        .remove(req.event_id.as_str())
                        .map_err(storage)?
                        .ok_or_else(|| EventManagerError::NotFound(req.event_id.clone()))?
                        .value()
                        .to_vec();
                    drop(events);
                    let mut stored: StoredEvent =
                        serde_json::from_slice(&raw_bytes).map_err(json_err)?;
                    stored.touch(now);
                    let mut processed = txn.open_table(PROCESSED).map_err(storage)?;
                    let pb = serde_json::to_vec(&stored).map_err(json_err)?;
                    processed
                        .insert(req.event_id.as_str(), pb.as_slice())
                        .map_err(storage)?;
                }
                DeliveryStatus::Nack => {
                    let mut leases = txn.open_table(LEASES).map_err(storage)?;
                    let _ = leases.remove(req.event_id.as_str()).map_err(storage)?;
                    drop(leases);
                    let mut events = txn.open_table(EVENTS).map_err(storage)?;
                    let updated = match events.get(req.event_id.as_str()).map_err(storage)? {
                        Some(v) => {
                            let mut stored: StoredEvent =
                                serde_json::from_slice(v.value()).map_err(json_err)?;
                            stored.touch(now);
                            Some(serde_json::to_vec(&stored).map_err(json_err)?)
                        }
                        None => None,
                    };
                    if let Some(eb) = updated {
                        events
                            .insert(req.event_id.as_str(), eb.as_slice())
                            .map_err(storage)?;
                    }
                }
            }
        }
        txn.commit().map_err(storage)?;
        Ok(())
    }

    fn move_to_dlq(&self, req: MoveToDlqRequest) -> Result<(), EventManagerError> {
        let now = self.now_unix_s();
        let txn = self.db_read()?.begin_write().map_err(storage)?;
        {
            let mut events = txn.open_table(EVENTS).map_err(storage)?;
            let raw = events
                .remove(req.event_id.as_str())
                .map_err(storage)?
                .ok_or_else(|| EventManagerError::NotFound(req.event_id.clone()))?;
            let raw_bytes = raw.value().to_vec();
            drop(raw);
            let mut event: StoredEvent = serde_json::from_slice(&raw_bytes).map_err(json_err)?;
            event.touch(now);
            drop(events);
            let mut leases = txn.open_table(LEASES).map_err(storage)?;
            let _ = leases.remove(req.event_id.as_str()).map_err(storage)?;
            drop(leases);
            let rec = DlqRec {
                event,
                reason: req.reason,
            };
            let bytes = serde_json::to_vec(&rec).map_err(json_err)?;
            let mut dlq = txn.open_table(DLQ).map_err(storage)?;
            dlq.insert(req.event_id.as_str(), bytes.as_slice())
                .map_err(storage)?;
        }
        txn.commit().map_err(storage)?;
        Ok(())
    }

    fn replay_dlq(&self, req: ReplayDlqRequest) -> Result<(), EventManagerError> {
        let now = self.now_unix_s();
        let txn = self.db_read()?.begin_write().map_err(storage)?;
        {
            let mut dlq = txn.open_table(DLQ).map_err(storage)?;
            let ids: Vec<String> = if req.all.unwrap_or(false) {
                let mut out = Vec::new();
                for item in dlq.iter().map_err(storage)? {
                    let (k, _) = item.map_err(storage)?;
                    out.push(k.value().to_string());
                }
                out
            } else if let Some(id) = req.event_id.clone() {
                vec![id]
            } else {
                return Err(EventManagerError::InvalidRequest(
                    "replay_dlq requires event_id or all=true".into(),
                ));
            };

            let mut restored = BTreeMap::new();
            for id in ids {
                let raw = dlq
                    .remove(id.as_str())
                    .map_err(storage)?
                    .ok_or_else(|| EventManagerError::NotFound(id.clone()))?;
                let mut rec: DlqRec = serde_json::from_slice(raw.value()).map_err(json_err)?;
                rec.event.touch(now);
                restored.insert(id, rec.event);
            }
            drop(dlq);
            let mut events = txn.open_table(EVENTS).map_err(storage)?;
            for (id, ev) in restored {
                let bytes = serde_json::to_vec(&ev).map_err(json_err)?;
                events
                    .insert(id.as_str(), bytes.as_slice())
                    .map_err(storage)?;
            }
        }
        txn.commit().map_err(storage)?;
        Ok(())
    }

    fn append_trace(&self, req: AppendTraceRequest) -> Result<(), EventManagerError> {
        let txn = self.db_read()?.begin_write().map_err(storage)?;
        {
            let mut traces = txn.open_table(TRACES).map_err(storage)?;
            let mut frames: Vec<Value> = match traces.get(req.trace_id.as_str()).map_err(storage)? {
                Some(v) => serde_json::from_slice(v.value()).map_err(json_err)?,
                None => Vec::new(),
            };
            frames.push(req.frame);
            let bytes = serde_json::to_vec(&frames).map_err(json_err)?;
            traces
                .insert(req.trace_id.as_str(), bytes.as_slice())
                .map_err(storage)?;
        }
        txn.commit().map_err(storage)?;
        Ok(())
    }

    fn handshake_version(
        &self,
        req: HandshakeVersionRequest,
    ) -> Result<HandshakeVersionResult, EventManagerError> {
        version_gate(&req.requested_range, CONTRACT_VERSION)?;
        Ok(HandshakeVersionResult {
            contract: CONTRACT_ID.to_string(),
            contract_version: CONTRACT_VERSION.to_string(),
            compatible: true,
        })
    }

    fn get_event(&self, req: GetEventRequest) -> Result<GetEventResult, EventManagerError> {
        let txn = self.db_read()?.begin_read().map_err(storage)?;
        let events = txn.open_table(EVENTS).map_err(storage)?;
        let leases = txn.open_table(LEASES).map_err(storage)?;
        if let Some(v) = events.get(req.event_id.as_str()).map_err(storage)? {
            let stored: StoredEvent = serde_json::from_slice(v.value()).map_err(json_err)?;
            return Ok(GetEventResult {
                event_id: stored.event_id,
                ecst: stored.ecst,
                trace_id: stored.trace_id,
            });
        }
        if let Some(v) = txn
            .open_table(PROCESSED)
            .map_err(storage)?
            .get(req.event_id.as_str())
            .map_err(storage)?
        {
            let stored: StoredEvent = serde_json::from_slice(v.value()).map_err(json_err)?;
            return Ok(GetEventResult {
                event_id: stored.event_id,
                ecst: stored.ecst,
                trace_id: stored.trace_id,
            });
        }
        if let Some(v) = txn.open_table(DLQ).map_err(storage)?.get(req.event_id.as_str()).map_err(storage)? {
            let rec: DlqRec = serde_json::from_slice(v.value()).map_err(json_err)?;
            return Ok(GetEventResult {
                event_id: rec.event.event_id,
                ecst: rec.event.ecst,
                trace_id: rec.event.trace_id,
            });
        }
        let _ = leases;
        Err(EventManagerError::NotFound(req.event_id))
    }

    fn list_pending(
        &self,
        req: ListPendingRequest,
    ) -> Result<ListPendingResult, EventManagerError> {
        self.expire_leases()?;
        let limit = req.limit.unwrap_or(u32::MAX) as usize;
        let txn = self.db_read()?.begin_read().map_err(storage)?;
        let events = txn.open_table(EVENTS).map_err(storage)?;
        let leases = txn.open_table(LEASES).map_err(storage)?;
        let mut out = Vec::new();
        for item in events.iter().map_err(storage)? {
            if out.len() >= limit {
                break;
            }
            let (k, v) = item.map_err(storage)?;
            let id = k.value();
            if leases.get(id).map_err(storage)?.is_some() {
                continue;
            }
            let stored: StoredEvent = serde_json::from_slice(v.value()).map_err(json_err)?;
            out.push(ListedPendingEvent {
                event_id: stored.event_id,
                ecst: stored.ecst,
                trace_id: stored.trace_id,
            });
        }
        Ok(ListPendingResult { events: out })
    }

    fn list_events(&self, req: ListEventsRequest) -> Result<ListEventsResult, EventManagerError> {
        filter_and_page_events(self.collect_indexed()?, &req)
    }

    fn list_terminal_events(
        &self,
        req: ListTerminalEventsRequest,
    ) -> Result<ListEventsResult, EventManagerError> {
        filter_terminal_events(self.collect_indexed()?, &req)
    }

    fn list_dlq(&self, req: ListDlqRequest) -> Result<ListDlqResult, EventManagerError> {
        let limit = req.limit.unwrap_or(u32::MAX) as usize;
        let txn = self.db_read()?.begin_read().map_err(storage)?;
        let dlq = txn.open_table(DLQ).map_err(storage)?;
        let mut out = Vec::new();
        for item in dlq.iter().map_err(storage)? {
            if out.len() >= limit {
                break;
            }
            let (k, v) = item.map_err(storage)?;
            let rec: DlqRec = serde_json::from_slice(v.value()).map_err(json_err)?;
            out.push(ListedDlqEvent {
                event_id: k.value().to_string(),
                reason: rec.reason,
                ecst: rec.event.ecst,
            });
        }
        Ok(ListDlqResult { events: out })
    }

    fn list_traces(&self, req: ListTracesRequest) -> Result<ListTracesResult, EventManagerError> {
        let frames = self.load_traces(&req.trace_id)?;
        Ok(ListTracesResult { frames })
    }

    fn purge_event(&self, req: PurgeEventRequest) -> Result<(), EventManagerError> {
        self.purge_event_inner(&req.event_id)
    }

    fn list_deliveries(
        &self,
        req: ListDeliveriesRequest,
    ) -> Result<ListDeliveriesResult, EventManagerError> {
        let txn = self.db_read()?.begin_read().map_err(storage)?;
        let deliveries = txn.open_table(DELIVERIES).map_err(storage)?;
        let mut out = Vec::new();
        for item in deliveries.iter().map_err(storage)? {
            let (k, v) = item.map_err(storage)?;
            let delivery_id = k.value().to_string();
            let ParsedDelivery::Record(record) = parse_delivery_bytes(v.value())? else {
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
            out.push(ListedDelivery {
                delivery_id,
                event_id: record.event_id,
                status: record.status,
                subscriber_id: record.subscriber_id.clone(),
            });
        }
        page_deliveries(out, &req)
    }

    fn seal_dlt(&self, req: SealDltRequest) -> Result<(), EventManagerError> {
        let record = StoredSeal {
            event_id: req.event_id.clone(),
            tx_hash: req.tx_hash,
            digest: req.digest,
            scope: req.scope,
            sealed_at_unix_s: self.now_unix_s(),
        };
        let key = format!("dlt_seal:{}", req.event_id);
        let bytes = serde_json::to_vec(&record).map_err(json_err)?;
        let txn = self.db_read()?.begin_write().map_err(storage)?;
        {
            let mut meta = txn.open_table(META).map_err(storage)?;
            meta.insert(key.as_str(), bytes.as_slice())
                .map_err(storage)?;
        }
        txn.commit().map_err(storage)?;
        Ok(())
    }

    fn get_dlt_seal(
        &self,
        req: GetDltSealRequest,
    ) -> Result<GetDltSealResult, EventManagerError> {
        let key = format!("dlt_seal:{}", req.event_id);
        let txn = self.db_read()?.begin_read().map_err(storage)?;
        let meta = txn.open_table(META).map_err(storage)?;
        let Some(v) = meta.get(key.as_str()).map_err(storage)? else {
            return Err(EventManagerError::NotFound(req.event_id));
        };
        if let Ok(s) = serde_json::from_slice::<StoredSeal>(v.value()) {
            return Ok(s.to_result());
        }
        // backward compat: plain GetDltSealResult
        serde_json::from_slice(v.value()).map_err(json_err)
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

        // Collect candidates
        let mut processed: Vec<String> = Vec::new();
        let mut telemetry: Vec<(EventQueueState, String)> = Vec::new();
        let mut dlq_ids: Vec<String> = Vec::new();
        let mut seal_ids: Vec<String> = Vec::new();
        {
            let txn = self.db_read()?.begin_read().map_err(storage)?;
            let proc = txn.open_table(PROCESSED).map_err(storage)?;
            for item in proc.iter().map_err(storage)? {
                let (k, v) = item.map_err(storage)?;
                let stored: StoredEvent = serde_json::from_slice(v.value()).map_err(json_err)?;
                if stored.is_telemetry() {
                    if now.saturating_sub(stored.state_changed_at_unix_s) as u64
                        >= policy.telemetry_max_ttl_s
                    {
                        telemetry.push((EventQueueState::Processed, k.value().to_string()));
                    }
                } else if now.saturating_sub(stored.state_changed_at_unix_s) as u64
                    >= policy.processed_grace_ttl_s
                {
                    processed.push(k.value().to_string());
                }
            }
            let leases = txn.open_table(LEASES).map_err(storage)?;
            let events = txn.open_table(EVENTS).map_err(storage)?;
            for item in events.iter().map_err(storage)? {
                let (k, v) = item.map_err(storage)?;
                let stored: StoredEvent = serde_json::from_slice(v.value()).map_err(json_err)?;
                if stored.is_telemetry()
                    && now.saturating_sub(stored.state_changed_at_unix_s) as u64
                        >= policy.telemetry_max_ttl_s
                {
                    let state = if leases.get(k.value()).map_err(storage)?.is_some() {
                        EventQueueState::Claimed
                    } else {
                        EventQueueState::Pending
                    };
                    telemetry.push((state, k.value().to_string()));
                }
            }
            drop(events);
            drop(leases);
            let dlq = txn.open_table(DLQ).map_err(storage)?;
            for item in dlq.iter().map_err(storage)? {
                let (k, v) = item.map_err(storage)?;
                let rec: DlqRec = serde_json::from_slice(v.value()).map_err(json_err)?;
                if rec.event.is_telemetry() {
                    if now.saturating_sub(rec.event.state_changed_at_unix_s) as u64
                        >= policy.telemetry_max_ttl_s
                    {
                        telemetry.push((EventQueueState::DeadLetter, k.value().to_string()));
                    }
                } else if now.saturating_sub(rec.event.state_changed_at_unix_s) as u64
                    >= policy.dlq_ttl_s
                {
                    dlq_ids.push(k.value().to_string());
                }
            }
            let meta = txn.open_table(META).map_err(storage)?;
            for item in meta.iter().map_err(storage)? {
                let (k, v) = item.map_err(storage)?;
                let key = k.value();
                if let Some(eid) = key.strip_prefix("dlt_seal:") {
                    let sealed_at = if let Ok(s) = serde_json::from_slice::<StoredSeal>(v.value()) {
                        s.sealed_at_unix_s
                    } else {
                        0
                    };
                    if now.saturating_sub(sealed_at) as u64 >= policy.dlt_seal_ttl_s {
                        seal_ids.push(eid.to_string());
                    }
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
            for (_state, id) in telemetry {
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
                let key = format!("dlt_seal:{id}");
                let txn = self.db_read()?.begin_write().map_err(storage)?;
                {
                    let mut meta = txn.open_table(META).map_err(storage)?;
                    let _ = meta.remove(key.as_str()).map_err(storage)?;
                }
                txn.commit().map_err(storage)?;
                result.dlt_seals_purged += 1;
            }
        }

        if !result.has_more && policy.purge_orphan_deliveries {
            let live = self.live_event_ids()?;
            let txn = self.db_read()?.begin_read().map_err(storage)?;
            let deliveries = txn.open_table(DELIVERIES).map_err(storage)?;
            let mut orphans: Vec<String> = Vec::new();
            for item in deliveries.iter().map_err(storage)? {
                let (k, v) = item.map_err(storage)?;
                let key = k.value().to_string();
                match parse_delivery_bytes(v.value())? {
                    ParsedDelivery::Record(r) if !live.contains(&r.event_id) => {
                        orphans.push(key);
                    }
                    ParsedDelivery::Legacy(_) => {
                        // associate via key prefix; if no live event matches prefix head, orphan
                        let eid = key.split(':').next().unwrap_or("");
                        if !eid.is_empty() && !live.contains(eid) {
                            orphans.push(key);
                        }
                    }
                    _ => {}
                }
            }
            drop(deliveries);
            drop(txn);
            for id in orphans {
                if !take() {
                    result.has_more = true;
                    break;
                }
                let txn = self.db_read()?.begin_write().map_err(storage)?;
                {
                    let mut deliveries = txn.open_table(DELIVERIES).map_err(storage)?;
                    let _ = deliveries.remove(id.as_str()).map_err(storage)?;
                }
                txn.commit().map_err(storage)?;
                result.orphan_deliveries_purged += 1;
                result.unsubscribed_purged += 1;
            }
        }

        Ok(result)
    }

    fn subscribe_events(
        &self,
        req: SubscribeEventsRequest,
    ) -> Result<SubscribeEventsResult, EventManagerError> {
        let rows = self.collect_subscription_rows()?;
        let head = self.subscription_head()?;
        paginate_subscribe_request(rows, head, &req)
    }

    fn maintain(&self) -> Result<MaintainResult, EventManagerError> {
        let did = self.compact_exclusive()?;
        Ok(MaintainResult {
            supported: true,
            compacted: Some(did),
            parts_removed: None,
            shrink_to_fit: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sddia_core::ports::event_manager::{
        aut291_subscribe_contract_suite, run_event_manager_contract_suite_ephemeral,
        DeliveryStatus, ManualClock, SweepPolicy,
    };
    use tempfile::tempdir;

    #[test]
    fn aut291_subscribe_suite_redb_ephemeral() {
        let dir = tempdir().expect("tempdir");
        let path = dir.path().join("aut291-subscribe.redb");
        let adapter = RedbEventAdapter::open(&path).expect("open");
        aut291_subscribe_contract_suite(&adapter);
    }

    #[test]
    fn aut220_open_idempotent_reopen_and_read_no_extra_writes() {
        use sddia_core::ports::event_manager::ListEventsRequest;

        let dir = tempdir().expect("tempdir");
        let path = dir.path().join("aut220-open-idem.redb");
        let clock = Arc::new(ManualClock::new(1_700_000_000));
        {
            let _first =
                RedbEventAdapter::open_with_clock(&path, clock.clone()).expect("first open");
        }
        test_reset_write_commits();
        let size_before = std::fs::metadata(&path).expect("meta").len();
        let manifest_before;
        {
            let reopened =
                RedbEventAdapter::open_with_clock(&path, clock.clone()).expect("reopen");
            manifest_before = serde_json::to_vec(&reopened.manifest()).expect("manifest");
            let _ = reopened.get_event(GetEventRequest {
                event_id: "missing".into(),
            });
            let _ = reopened
                .list_pending(ListPendingRequest { limit: Some(10) })
                .expect("list_pending");
            let _ = reopened
                .list_events(ListEventsRequest {
                    limit: Some(10),
                    event_type: None,
                    state: None,
                    cursor: None,
                    family: None,
                })
                .expect("list read");
            let _ = reopened
                .list_terminal_events(ListTerminalEventsRequest {
                    family: None,
                    limit: Some(10),
                    cursor: None,
                })
                .expect("list_terminal");
            assert_eq!(
                test_write_commits(),
                0,
                "reopen+read must not write schema/manifest/leases"
            );
        }
        let size_after = std::fs::metadata(&path).expect("meta2").len();
        assert_eq!(size_before, size_after, "file size must stay stable on hot reopen");
        {
            let reopened2 =
                RedbEventAdapter::open_with_clock(&path, clock).expect("reopen2");
            let manifest_after = serde_json::to_vec(&reopened2.manifest()).expect("manifest2");
            assert_eq!(manifest_before, manifest_after);
            assert_eq!(test_write_commits(), 0);
        }
    }

    #[test]
    fn aut221_drops_legacy_tables_and_counts_removed() {
        let dir = tempdir().expect("tempdir");
        let path = dir.path().join("legacy.redb");
        {
            let db = Database::create(&path).expect("create");
            let txn = db.begin_write().expect("write");
            let def = TableDefinition::<&str, &[u8]>::new("events");
            {
                let mut legacy = txn.open_table(def).expect("open legacy");
                legacy.insert("k", b"v".as_slice()).expect("insert");
            }
            txn.commit().expect("commit");
        }
        let adapter = RedbEventAdapter::open(&path).expect("open em");
        let removed = adapter.drop_legacy_tables().expect("drop");
        assert!(removed.contains(&"events".to_string()));
        let read = adapter
            .db_read()
            .expect("lock")
            .begin_read()
            .expect("read");
        let def = TableDefinition::<&str, &[u8]>::new("events");
        assert!(read.open_table(def).is_err());
    }

    #[test]
    fn aut320_maintain_invokes_compact_and_reports_engine_bool() {
        let dir = tempdir().expect("tempdir");
        let path = dir.path().join("aut320-maintain.redb");
        let adapter = RedbEventAdapter::open(&path).expect("open");
        test_reset_compact_calls();
        let m = adapter.maintain().expect("maintain");
        assert!(m.supported, "maintain must remain supported");
        let did = m.compacted.expect("compacted must be Some(engine bool)");
        assert_eq!(
            test_compact_calls(),
            1,
            "maintain must call Database::compact via exclusive path"
        );
        // Second pass still invokes compact; engine bool may be false if nothing to reclaim.
        test_reset_compact_calls();
        let m2 = adapter.maintain().expect("maintain2");
        assert!(m2.supported);
        assert!(m2.compacted.is_some());
        assert_eq!(test_compact_calls(), 1);
        let _ = did;
    }

    #[test]
    fn aut320_one_shot_sanitize_still_compacts() {
        let dir = tempdir().expect("tempdir");
        let path = dir.path().join("aut320-sanitize.redb");
        {
            let _ = RedbEventAdapter::open(&path).expect("seed open");
        }
        test_reset_compact_calls();
        let report = RedbEventAdapter::one_shot_sanitize(
            &path,
            SweepPolicy {
                processed_grace_ttl_s: 1,
                telemetry_max_ttl_s: 1,
                dlq_ttl_s: 1,
                unsubscribed_ttl_s: 1,
                dlt_seal_ttl_s: 1,
                batch_limit: 100,
                purge_orphan_deliveries: true,
            },
            None,
        )
        .expect("sanitize");
        assert_eq!(
            test_compact_calls(),
            1,
            "one_shot_sanitize must keep calling compact (AUT-221)"
        );
        let _ = report.compacted;
    }

    #[test]
    fn contract_suite_on_redb_tempdir() {
        let dir = tempdir().expect("tempdir");
        let path = dir.path().join("em.redb");
        let clock = Arc::new(ManualClock::new(1_700_000_000));
        {
            let adapter =
                RedbEventAdapter::open_with_clock(&path, clock.clone()).expect("open");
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
        }
        let adapter2 = RedbEventAdapter::open(&path).expect("reopen");
        let _ = adapter2.manifest();
    }
}
