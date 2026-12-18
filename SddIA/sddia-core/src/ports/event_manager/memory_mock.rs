//! Mock in-memory con fault injection (rol `test`) — contrato 2.1.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, Mutex};

use serde_json::Value;

use crate::ports::event_manager::{
    legacy_delivery_key_matches, AppendTraceRequest, ClaimPendingRequest, ClaimPendingResult,
    ClaimedEvent, Clock, CONTRACT_ID, CONTRACT_VERSION, DeliveryRecord, DeliveryStatus,
    EventQueueState, GetDltSealRequest, GetDltSealResult, GetEventRequest, GetEventResult,
    HandshakeVersionRequest, HandshakeVersionResult, IndexedEvent, ListDeliveriesRequest,
    ListDeliveriesResult, ListedDelivery, ListedDlqEvent, ListDlqRequest, ListDlqResult,
    ListEventsRequest, ListEventsResult, ListPendingRequest, ListPendingResult, ListedPendingEvent,
    ListTerminalEventsRequest, ListTracesRequest, ListTracesResult, MaintainResult,
    MoveToDlqRequest, PublishEcstRequest, PublishEcstResult, PurgeEventRequest,
    RecordDeliveryRequest, ReplayDlqRequest, SealDltRequest, SubscribeEventsRequest,
    SubscribeEventsResult, SweepExpiredResult, SweepPolicy, SystemClock,
};
use crate::ports::event_manager::event_query::{
    filter_and_page_events, filter_terminal_events, indexed_from_parts, level_for_subscription_uri,
    paginate_subscribe_request, page_deliveries, SubscriptionEntry,
};
use crate::ports::event_manager::error::EventManagerError;
use crate::ports::event_manager::port::EventManagerPort;
use crate::ports::event_manager::version_gate::version_gate;

#[derive(Debug, Clone, Default)]
pub struct FaultInjection {
    pub fail_write: bool,
    pub steal_lease: bool,
    pub duplicate_ack_noop: bool,
}

#[derive(Debug, Clone)]
#[allow(dead_code)] // ingested_at_unix_s: metadato de envoltorio L-META (paridad adaptadores)
struct StoredEvent {
    event_uri: Option<crate::ports::event_manager::EventUri>,
    event_id: String,
    ecst: Value,
    trace_id: Option<String>,
    lease_owner: Option<String>,
    lease_until_unix_s: Option<i64>,
    dlq_reason: Option<String>,
    ingested_at_unix_s: i64,
    state_changed_at_unix_s: i64,
}

impl StoredEvent {
    fn indexed(&self, state: EventQueueState) -> IndexedEvent {
        indexed_from_parts(
            self.event_uri.clone(),
            self.event_id.clone(),
            self.ecst.clone(),
            self.trace_id.clone(),
            state,
        )
    }

    fn touch(&mut self, now: i64) {
        self.state_changed_at_unix_s = now;
    }
}

#[derive(Debug, Clone)]
struct LegacyDelivery {
    event_id: String,
    #[allow(dead_code)]
    status: DeliveryStatus,
    ingested_at_unix_s: i64,
}

#[derive(Debug, Clone)]
struct SealRec {
    seal: GetDltSealResult,
    sealed_at_unix_s: i64,
}

fn collect_indexed(g: &Inner) -> Vec<IndexedEvent> {
    let mut rows = Vec::new();
    for ev in g.pending.values() {
        rows.push(ev.indexed(EventQueueState::Pending));
    }
    for ev in g.claimed.values() {
        rows.push(ev.indexed(EventQueueState::Claimed));
    }
    for ev in g.processed.values() {
        rows.push(ev.indexed(EventQueueState::Processed));
    }
    for ev in g.dlq.values() {
        rows.push(ev.indexed(EventQueueState::DeadLetter));
    }
    rows
}

#[derive(Debug, Default)]
struct Inner {
    pending: BTreeMap<String, StoredEvent>,
    claimed: BTreeMap<String, StoredEvent>,
    processed: BTreeMap<String, StoredEvent>,
    dlq: BTreeMap<String, StoredEvent>,
    deliveries: HashMap<String, DeliveryRecord>,
    legacy_deliveries: HashMap<String, LegacyDelivery>,
    delivery_times: HashMap<String, i64>,
    traces: HashMap<String, Vec<Value>>,
    dlt_seals: HashMap<String, SealRec>,
    faults: FaultInjection,
    subscription_head: u64,
    subscriptions: BTreeMap<u64, SubscriptionEntry>,
}

pub struct InMemoryEventManagerMock {
    inner: Mutex<Inner>,
    clock: Arc<dyn Clock>,
}

impl Default for InMemoryEventManagerMock {
    fn default() -> Self {
        Self::new()
    }
}

impl InMemoryEventManagerMock {
    pub fn new() -> Self {
        Self::with_clock(Arc::new(SystemClock))
    }

    pub fn with_clock(clock: Arc<dyn Clock>) -> Self {
        Self {
            inner: Mutex::new(Inner::default()),
            clock,
        }
    }

    pub fn with_faults(faults: FaultInjection) -> Self {
        Self {
            inner: Mutex::new(Inner {
                faults,
                ..Inner::default()
            }),
            clock: Arc::new(SystemClock),
        }
    }

    pub fn set_faults(&self, faults: FaultInjection) {
        let mut g = self.inner.lock().expect("mock lock");
        g.faults = faults;
    }

    pub fn traces_for(&self, trace_id: &str) -> Vec<Value> {
        let g = self.inner.lock().expect("mock lock");
        g.traces.get(trace_id).cloned().unwrap_or_default()
    }

    pub fn seed_legacy_delivery(
        &self,
        event_id: &str,
        delivery_id: &str,
        status: DeliveryStatus,
    ) {
        let now = self.clock.now_unix_s();
        let mut g = self.inner.lock().expect("mock lock");
        g.legacy_deliveries.insert(
            delivery_id.to_string(),
            LegacyDelivery {
                event_id: event_id.to_string(),
                status,
                ingested_at_unix_s: now,
            },
        );
    }

    pub fn count_legacy_for_event(&self, event_id: &str) -> usize {
        let g = self.inner.lock().expect("mock lock");
        g.legacy_deliveries
            .iter()
            .filter(|(k, leg)| {
                leg.event_id == event_id || legacy_delivery_key_matches(event_id, k)
            })
            .count()
    }

    fn now(&self) -> i64 {
        self.clock.now_unix_s()
    }
}

impl EventManagerPort for InMemoryEventManagerMock {
    fn publish_ecst(
        &self,
        req: PublishEcstRequest,
    ) -> Result<PublishEcstResult, EventManagerError> {
        let mut g = self.inner.lock().expect("mock lock");
        if g.faults.fail_write {
            return Err(EventManagerError::InjectedFault("fail_write".into()));
        }
        req.validate()?;
        if g.pending.contains_key(&req.event_id)
            || g.claimed.contains_key(&req.event_id)
            || g.processed.contains_key(&req.event_id)
            || g.dlq.contains_key(&req.event_id)
        {
            return Err(EventManagerError::already_exists("event", req.event_id.clone()));
        }
        let now = self.clock.now_unix_s();
        let seq = g.subscription_head.saturating_add(1);
        g.subscription_head = seq;
        let level = level_for_subscription_uri(&Some(req.event_uri.clone())).unwrap_or(0);
        if level != 0 {
            g.subscriptions.insert(
                seq,
                SubscriptionEntry {
                    seq,
                    event_id: req.event_id.clone(),
                    level,
                    ecst: req.ecst.clone(),
                    trace_id: req.trace_id.clone(),
                    event_uri: Some(req.event_uri.clone()),
                },
            );
        }
        g.pending.insert(
            req.event_id.clone(),
            StoredEvent {
                event_uri: Some(req.event_uri.clone()),
                event_id: req.event_id.clone(),
                ecst: req.ecst,
                trace_id: req.trace_id,
                lease_owner: None,
                lease_until_unix_s: None,
                dlq_reason: None,
                ingested_at_unix_s: now,
                state_changed_at_unix_s: now,
            },
        );
        Ok(PublishEcstResult {
            event_id: req.event_id,
        })
    }

    fn claim_pending(
        &self,
        req: ClaimPendingRequest,
    ) -> Result<ClaimPendingResult, EventManagerError> {
        let mut g = self.inner.lock().expect("mock lock");
        let now = self.clock.now_unix_s();
        let ttl_s = ((req.lease_ttl_ms.unwrap_or(30_000) as i64) + 999) / 1000;

        let expired: Vec<String> = g
            .claimed
            .iter()
            .filter(|(_, e)| e.lease_until_unix_s.map(|u| u <= now).unwrap_or(true))
            .map(|(id, _)| id.clone())
            .collect();
        for id in expired {
            if let Some(mut ev) = g.claimed.remove(&id) {
                ev.lease_owner = None;
                ev.lease_until_unix_s = None;
                ev.touch(now);
                g.pending.insert(id, ev);
            }
        }

        if g.faults.steal_lease {
            if let Some(id) = g.claimed.keys().next().cloned() {
                if let Some(mut ev) = g.claimed.remove(&id) {
                    ev.lease_owner = None;
                    ev.lease_until_unix_s = None;
                    ev.touch(now);
                    g.pending.insert(id, ev);
                }
            }
        }

        let mut taken = Vec::new();
        let keys: Vec<String> = g.pending.keys().cloned().collect();
        for id in keys {
            if taken.len() as u32 >= req.limit {
                break;
            }
            if let Some(mut ev) = g.pending.remove(&id) {
                ev.lease_owner = Some(req.lease_owner.clone());
                ev.lease_until_unix_s = Some(now + ttl_s);
                ev.touch(now);
                taken.push(ClaimedEvent {
                    event_id: ev.event_id.clone(),
                    ecst: ev.ecst.clone(),
                    trace_id: ev.trace_id.clone(),
                    lease_owner: req.lease_owner.clone(),
                });
                g.claimed.insert(id, ev);
            }
        }
        Ok(ClaimPendingResult { events: taken })
    }

    fn record_delivery(&self, req: RecordDeliveryRequest) -> Result<(), EventManagerError> {
        let mut g = self.inner.lock().expect("mock lock");
        let now = self.clock.now_unix_s();
        if let Some(prev) = g.deliveries.get(&req.delivery_id) {
            if prev.status == DeliveryStatus::Ack && req.status == DeliveryStatus::Ack {
                let _ = g.faults.duplicate_ack_noop;
                return Ok(());
            }
        }
        g.deliveries.insert(
            req.delivery_id.clone(),
            DeliveryRecord::from_request(&req),
        );
        g.delivery_times.insert(req.delivery_id.clone(), now);

        match req.status {
            DeliveryStatus::Ack => {
                if let Some(mut ev) = g.claimed.remove(&req.event_id) {
                    ev.touch(now);
                    g.processed.insert(req.event_id.clone(), ev);
                }
                g.pending.remove(&req.event_id);
            }
            DeliveryStatus::Nack => {
                if let Some(mut ev) = g.claimed.remove(&req.event_id) {
                    ev.lease_owner = None;
                    ev.lease_until_unix_s = None;
                    ev.touch(now);
                    g.pending.insert(req.event_id, ev);
                }
            }
            DeliveryStatus::Processing => {}
        }
        Ok(())
    }

    fn move_to_dlq(&self, req: MoveToDlqRequest) -> Result<(), EventManagerError> {
        let mut g = self.inner.lock().expect("mock lock");
        let now = self.clock.now_unix_s();
        let mut ev = g
            .claimed
            .remove(&req.event_id)
            .or_else(|| g.pending.remove(&req.event_id))
            .ok_or_else(|| EventManagerError::NotFound(req.event_id.clone()))?;
        ev.dlq_reason = Some(req.reason);
        ev.lease_owner = None;
        ev.lease_until_unix_s = None;
        ev.touch(now);
        g.dlq.insert(req.event_id, ev);
        Ok(())
    }

    fn replay_dlq(&self, req: ReplayDlqRequest) -> Result<(), EventManagerError> {
        let mut g = self.inner.lock().expect("mock lock");
        let now = self.clock.now_unix_s();
        let ids: Vec<String> = if req.all.unwrap_or(false) {
            g.dlq.keys().cloned().collect()
        } else if let Some(id) = req.event_id {
            vec![id]
        } else {
            return Err(EventManagerError::InvalidRequest(
                "replay_dlq requires event_id or all=true".into(),
            ));
        };
        for id in ids {
            let mut ev = g
                .dlq
                .remove(&id)
                .ok_or_else(|| EventManagerError::NotFound(id.clone()))?;
            ev.dlq_reason = None;
            ev.touch(now);
            g.pending.insert(id, ev);
        }
        Ok(())
    }

    fn append_trace(&self, req: AppendTraceRequest) -> Result<(), EventManagerError> {
        let mut g = self.inner.lock().expect("mock lock");
        g.traces.entry(req.trace_id).or_default().push(req.frame);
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
        let g = self.inner.lock().expect("mock lock");
        let ev = g
            .pending
            .get(&req.event_id)
            .or_else(|| g.claimed.get(&req.event_id))
            .or_else(|| g.processed.get(&req.event_id))
            .ok_or_else(|| EventManagerError::NotFound(req.event_id.clone()))?;
        Ok(GetEventResult {
            event_id: ev.event_id.clone(),
            ecst: ev.ecst.clone(),
            trace_id: ev.trace_id.clone(),
        })
    }

    fn list_pending(&self, req: ListPendingRequest) -> Result<ListPendingResult, EventManagerError> {
        let g = self.inner.lock().expect("mock lock");
        let limit = req.limit.unwrap_or(u32::MAX) as usize;
        let mut events = Vec::new();
        for (_, ev) in g.pending.iter().take(limit) {
            events.push(ListedPendingEvent {
                event_id: ev.event_id.clone(),
                ecst: ev.ecst.clone(),
                trace_id: ev.trace_id.clone(),
            });
        }
        Ok(ListPendingResult { events })
    }

    fn list_dlq(&self, req: ListDlqRequest) -> Result<ListDlqResult, EventManagerError> {
        let g = self.inner.lock().expect("mock lock");
        let limit = req.limit.unwrap_or(u32::MAX) as usize;
        let mut events = Vec::new();
        for (id, ev) in g.dlq.iter().take(limit) {
            events.push(ListedDlqEvent {
                event_id: id.clone(),
                reason: ev
                    .dlq_reason
                    .clone()
                    .unwrap_or_else(|| "unknown".into()),
                ecst: ev.ecst.clone(),
            });
        }
        Ok(ListDlqResult { events })
    }

    fn list_traces(&self, req: ListTracesRequest) -> Result<ListTracesResult, EventManagerError> {
        let g = self.inner.lock().expect("mock lock");
        let frames = g.traces.get(&req.trace_id).cloned().unwrap_or_default();
        Ok(ListTracesResult { frames })
    }

    fn purge_event(&self, req: PurgeEventRequest) -> Result<(), EventManagerError> {
        let mut g = self.inner.lock().expect("mock lock");
        let trace_id = g
            .pending
            .get(&req.event_id)
            .or_else(|| g.claimed.get(&req.event_id))
            .or_else(|| g.processed.get(&req.event_id))
            .or_else(|| g.dlq.get(&req.event_id))
            .and_then(|ev| ev.trace_id.clone());
        let removed = g.pending.remove(&req.event_id).is_some()
            || g.claimed.remove(&req.event_id).is_some()
            || g.processed.remove(&req.event_id).is_some()
            || g.dlq.remove(&req.event_id).is_some();
        if !removed {
            return Err(EventManagerError::NotFound(req.event_id));
        }
        g.deliveries.retain(|_, d| d.event_id != req.event_id);
        let surviving_keys: std::collections::HashSet<_> = g.deliveries.keys().cloned().collect();
        g.delivery_times
            .retain(|k, _| surviving_keys.contains(k));
        g.legacy_deliveries.retain(|k, leg| {
            leg.event_id != req.event_id && !legacy_delivery_key_matches(&req.event_id, k)
        });
        if let Some(tid) = trace_id {
            g.traces.remove(&tid);
        }
        Ok(())
    }

    fn list_deliveries(
        &self,
        req: ListDeliveriesRequest,
    ) -> Result<ListDeliveriesResult, EventManagerError> {
        let g = self.inner.lock().expect("mock lock");
        let deliveries: Vec<ListedDelivery> = g
            .deliveries
            .values()
            .filter(|d| {
                if let Some(eid) = req.event_id.as_deref() {
                    if d.event_id != eid {
                        return false;
                    }
                }
                if let Some(sid) = req.subscriber_id.as_deref() {
                    if d.subscriber_id.as_deref() != Some(sid) {
                        return false;
                    }
                }
                if let Some(st) = req.status {
                    if d.status != st {
                        return false;
                    }
                }
                true
            })
            .map(|d| ListedDelivery {
                delivery_id: d.delivery_id.clone(),
                event_id: d.event_id.clone(),
                status: d.status,
                subscriber_id: d.subscriber_id.clone(),
            })
            .collect();
        page_deliveries(deliveries, &req)
    }

    fn list_events(
        &self,
        req: ListEventsRequest,
    ) -> Result<ListEventsResult, EventManagerError> {
        let g = self.inner.lock().expect("mock lock");
        filter_and_page_events(collect_indexed(&g), &req)
    }

    fn list_terminal_events(
        &self,
        req: ListTerminalEventsRequest,
    ) -> Result<ListEventsResult, EventManagerError> {
        let g = self.inner.lock().expect("mock lock");
        filter_terminal_events(collect_indexed(&g), &req)
    }

    fn seal_dlt(&self, req: SealDltRequest) -> Result<(), EventManagerError> {
        let mut g = self.inner.lock().expect("mock lock");
        let now = self.clock.now_unix_s();
        g.dlt_seals.insert(
            req.event_id.clone(),
            SealRec {
                seal: GetDltSealResult {
                    event_id: req.event_id,
                    tx_hash: req.tx_hash,
                    digest: req.digest,
                    scope: req.scope,
                },
                sealed_at_unix_s: now,
            },
        );
        Ok(())
    }

    fn get_dlt_seal(
        &self,
        req: GetDltSealRequest,
    ) -> Result<GetDltSealResult, EventManagerError> {
        let g = self.inner.lock().expect("mock lock");
        g.dlt_seals
            .get(&req.event_id)
            .map(|r| r.seal.clone())
            .ok_or(EventManagerError::NotFound(req.event_id))
    }

    fn sweep_expired(
        &self,
        policy: SweepPolicy,
    ) -> Result<SweepExpiredResult, EventManagerError> {
        let now = self.now();
        let mut g = self.inner.lock().expect("mock lock");
        let mut result = SweepExpiredResult::default();
        let mut budget = policy.batch_limit;

        let take = |budget: &mut u32| -> bool {
            if *budget == 0 {
                return false;
            }
            *budget -= 1;
            true
        };

        // Processed grace
        let processed_ids: Vec<String> = g
            .processed
            .iter()
            .filter(|(_, ev)| now.saturating_sub(ev.state_changed_at_unix_s) as u64 >= policy.processed_grace_ttl_s)
            .map(|(id, _)| id.clone())
            .collect();
        for id in processed_ids {
            if !take(&mut budget) {
                result.has_more = true;
                break;
            }
            g.processed.remove(&id);
            g.deliveries.retain(|_, d| d.event_id != id);
            g.legacy_deliveries.retain(|k, leg| leg.event_id != id && !legacy_delivery_key_matches(&id, k));
            result.processed_purged += 1;
        }

        // Telemetry max TTL (any state with Telemetry family)
        if budget > 0 {
            let mut tel: Vec<(EventQueueState, String)> = Vec::new();
            for (state, map) in [
                (EventQueueState::Pending, &g.pending),
                (EventQueueState::Claimed, &g.claimed),
                (EventQueueState::Processed, &g.processed),
                (EventQueueState::DeadLetter, &g.dlq),
            ] {
                for (id, ev) in map.iter() {
                    let is_tel = ev
                        .event_uri
                        .as_ref()
                        .map(|u| matches!(u.family, crate::ports::event_manager::EventFamily::Telemetry))
                        .unwrap_or(false);
                    if is_tel
                        && now.saturating_sub(ev.state_changed_at_unix_s) as u64
                            >= policy.telemetry_max_ttl_s
                    {
                        tel.push((state, id.clone()));
                    }
                }
            }
            for (state, id) in tel {
                if !take(&mut budget) {
                    result.has_more = true;
                    break;
                }
                match state {
                    EventQueueState::Pending => {
                        g.pending.remove(&id);
                    }
                    EventQueueState::Claimed => {
                        g.claimed.remove(&id);
                    }
                    EventQueueState::Processed => {
                        g.processed.remove(&id);
                    }
                    EventQueueState::DeadLetter => {
                        g.dlq.remove(&id);
                    }
                }
                result.telemetry_purged += 1;
            }
        }

        // DLQ TTL
        if budget > 0 {
            let dlq_ids: Vec<String> = g
                .dlq
                .iter()
                .filter(|(_, ev)| now.saturating_sub(ev.state_changed_at_unix_s) as u64 >= policy.dlq_ttl_s)
                .map(|(id, _)| id.clone())
                .collect();
            for id in dlq_ids {
                if !take(&mut budget) {
                    result.has_more = true;
                    break;
                }
                g.dlq.remove(&id);
                result.dlq_purged += 1;
            }
        }

        // DLT seals
        if budget > 0 {
            let seal_ids: Vec<String> = g
                .dlt_seals
                .iter()
                .filter(|(_, r)| now.saturating_sub(r.sealed_at_unix_s) as u64 >= policy.dlt_seal_ttl_s)
                .map(|(id, _)| id.clone())
                .collect();
            for id in seal_ids {
                if !take(&mut budget) {
                    result.has_more = true;
                    break;
                }
                g.dlt_seals.remove(&id);
                result.dlt_seals_purged += 1;
            }
        }

        // Orphan / unsubscribed deliveries
        if budget > 0 && policy.purge_orphan_deliveries {
            let live: BTreeSet<String> = g
                .pending
                .keys()
                .chain(g.claimed.keys())
                .chain(g.processed.keys())
                .chain(g.dlq.keys())
                .cloned()
                .collect();
            let orphan_recs: Vec<String> = g
                .deliveries
                .iter()
                .filter(|(did, d)| {
                    !live.contains(&d.event_id)
                        && g.delivery_times
                            .get(*did)
                            .map(|t| now.saturating_sub(*t) as u64 >= policy.unsubscribed_ttl_s)
                            .unwrap_or(true)
                })
                .map(|(id, _)| id.clone())
                .collect();
            for id in orphan_recs {
                if !take(&mut budget) {
                    result.has_more = true;
                    break;
                }
                g.deliveries.remove(&id);
                g.delivery_times.remove(&id);
                result.orphan_deliveries_purged += 1;
                result.unsubscribed_purged += 1;
            }
            let orphan_leg: Vec<String> = g
                .legacy_deliveries
                .iter()
                .filter(|(_, leg)| {
                    !live.contains(&leg.event_id)
                        && now.saturating_sub(leg.ingested_at_unix_s) as u64
                            >= policy.unsubscribed_ttl_s
                })
                .map(|(id, _)| id.clone())
                .collect();
            for id in orphan_leg {
                if !take(&mut budget) {
                    result.has_more = true;
                    break;
                }
                g.legacy_deliveries.remove(&id);
                result.orphan_deliveries_purged += 1;
                result.unsubscribed_purged += 1;
            }
        }

        // Detect remaining eligible without consuming (has_more)
        if !result.has_more && budget == 0 {
            // already set when budget exhausted mid-loop
        } else if budget == 0 {
            // check if more candidates exist
            let more_processed = g.processed.values().any(|ev| {
                now.saturating_sub(ev.state_changed_at_unix_s) as u64 >= policy.processed_grace_ttl_s
            });
            let more_dlq = g.dlq.values().any(|ev| {
                now.saturating_sub(ev.state_changed_at_unix_s) as u64 >= policy.dlq_ttl_s
            });
            result.has_more = more_processed || more_dlq;
        }

        Ok(result)
    }

    fn maintain(&self) -> Result<MaintainResult, EventManagerError> {
        let mut g = self.inner.lock().expect("mock lock");
        g.deliveries.shrink_to_fit();
        g.legacy_deliveries.shrink_to_fit();
        g.delivery_times.shrink_to_fit();
        g.traces.shrink_to_fit();
        g.dlt_seals.shrink_to_fit();
        Ok(MaintainResult {
            supported: true,
            compacted: None,
            parts_removed: None,
            shrink_to_fit: Some(true),
        })
    }

    fn subscribe_events(
        &self,
        req: SubscribeEventsRequest,
    ) -> Result<SubscribeEventsResult, EventManagerError> {
        let g = self.inner.lock().expect("mock lock");
        let rows: Vec<SubscriptionEntry> = g.subscriptions.values().cloned().collect();
        let head = g.subscription_head;
        paginate_subscribe_request(rows, head, &req)
    }
}

/// Helper para asserts de suite: conjunto de event_ids reclamados.
pub fn claimed_ids(result: &ClaimPendingResult) -> BTreeSet<String> {
    result.events.iter().map(|e| e.event_id.clone()).collect()
}
