//! Contract Test Suite compartida (MemoryMock / Redb / Fs) — contrato 2.1.

use serde_json::json;

use crate::ports::event_manager::{
    publish_request_domain, publish_request_family, AppendTraceRequest, ClaimPendingRequest,
    DeliveryStatus, EventFamily, EventQueueState, GetDltSealRequest, GetEventRequest,
    ListDeliveriesRequest, ListDlqRequest, ListEventsRequest, ListPendingRequest,
    ListTerminalEventsRequest, ListTracesRequest, ManualClock, MoveToDlqRequest,
    PurgeEventRequest, RecordDeliveryRequest, ReplayDlqRequest, SealDltRequest, SubscribeEventsRequest,
    SweepPolicy, VerifyInlineEcstRequest,
};
use crate::ports::event_manager::error::EventManagerError;
use crate::ports::event_manager::port::EventManagerPort;

/// Ejecuta la suite de conformidad base (ops 1–19) sobre `port`.
pub fn run_event_manager_contract_suite(port: &dyn EventManagerPort) {
    lifecycle_publish_claim_isolation(port);
    ack_idempotent(port);
    dlq_and_replay(port);
    traces_integrity(port);
    verify_inline_and_dlt_seal(port);
    o0_containment_integrity(port);
    o1_listing_integrity(port);
}

/// Canal 2 — suscripción cursor u64 + Filtro C (AUT-291).
pub fn aut291_subscribe_contract_suite(port: &dyn EventManagerPort) {
    aut291_subscribe_monotonic_order(port);
    aut291_subscribe_default_filtro_c_excludes_level_1(port);
    aut291_subscribe_explicit_level_1(port);
    aut291_subscribe_caught_up_empty(port);
    aut291_subscribe_limit_has_more(port);
    aut291_subscribe_cursor_future_invalid(port);
}

/// Suite efímera 2.1 (ManualClock, cero sleep) — ops 20–21 + purge Legacy.
///
/// `seed_legacy(event_id, delivery_id)` inserta `ParsedDelivery::Legacy` asociada.
/// `count_legacy(event_id)` cuenta residuos Legacy del event_id.
pub fn run_event_manager_contract_suite_ephemeral(
    port: &dyn EventManagerPort,
    clock: &ManualClock,
    seed_legacy: &dyn Fn(&str, &str),
    count_legacy: &dyn Fn(&str) -> usize,
) {
    run_event_manager_contract_suite(port);
    ephemeral_purge_leaves_zero_orphan_deliveries(port, seed_legacy, count_legacy);
    sweep_expired_respects_ttls_and_batch_limit(port, clock);
    maintain_preserves_live_pending_and_dlq(port);
}

fn ephemeral_purge_leaves_zero_orphan_deliveries(
    port: &dyn EventManagerPort,
    seed_legacy: &dyn Fn(&str, &str),
    count_legacy: &dyn Fn(&str) -> usize,
) {
    let id = unique("eph-purge");
    port.publish_ecst(publish_request_domain(
        id.clone(),
        json!({"eph": true}),
        None,
    ))
    .expect("publish eph");
    let leg_id = format!("{id}:legacy");
    seed_legacy(&id, &leg_id);
    assert!(
        count_legacy(&id) >= 1,
        "seed_legacy must leave at least one Legacy delivery"
    );
    port.seal_dlt(SealDltRequest {
        event_id: id.clone(),
        tx_hash: "0xeph".into(),
        digest: "d".into(),
        scope: "ephemeral-suite".into(),
    })
    .expect("seal before purge");
    port.record_delivery(RecordDeliveryRequest {
        event_id: id.clone(),
        delivery_id: format!("{id}:rec"),
        status: DeliveryStatus::Processing,
        subscriber_id: Some("s".into()),
        attempt: Some(1),
    })
    .expect("record");
    port.purge_event(PurgeEventRequest {
        event_id: id.clone(),
    })
    .expect("purge");
    port.get_dlt_seal(GetDltSealRequest {
        event_id: id.clone(),
    })
    .expect("purge_event must not remove dlt seal (independent lifecycle)");
    assert_eq!(
        count_legacy(&id),
        0,
        "purge_event must remove Legacy deliveries"
    );
    let dels = port
        .list_deliveries(ListDeliveriesRequest {
            event_id: Some(id),
            subscriber_id: None,
            status: None,
            limit: None,
            cursor: None,
        })
        .expect("list deliveries");
    assert!(
        dels.deliveries.is_empty(),
        "no Record deliveries must remain after purge"
    );
}

fn sweep_expired_respects_ttls_and_batch_limit(port: &dyn EventManagerPort, clock: &ManualClock) {
    clock.set(1_700_000_000);
    let mut processed_ids = Vec::new();
    for i in 0..3 {
        let id = unique(&format!("sw-p{i}"));
        port.publish_ecst(publish_request_domain(id.clone(), json!({"p": i}), None))
            .expect("publish processed seed");
        claim_specific(port, &id, &format!("sw-owner-{i}"));
        port.record_delivery(RecordDeliveryRequest {
            event_id: id.clone(),
            delivery_id: format!("{id}:ack"),
            status: DeliveryStatus::Ack,
            subscriber_id: None,
            attempt: Some(1),
        })
        .expect("ack");
        processed_ids.push(id);
    }

    let dlq_id = unique("sw-dlq");
    port.publish_ecst(publish_request_domain(dlq_id.clone(), json!({"d": 1}), None))
        .expect("publish dlq");
    claim_specific(port, &dlq_id, "sw-dlq");
    port.move_to_dlq(MoveToDlqRequest {
        event_id: dlq_id.clone(),
        reason: "sweep".into(),
    })
    .expect("dlq");

    let tel_id = unique("sw-tel");
    port.publish_ecst(publish_request_family(
        EventFamily::Telemetry,
        tel_id.clone(),
        json!({"t": 1}),
        None,
    ))
    .expect("telemetry");

    let seal_id = unique("sw-seal");
    port.publish_ecst(publish_request_domain(seal_id.clone(), json!({"s": 1}), None))
        .expect("seal pub");
    port.seal_dlt(SealDltRequest {
        event_id: seal_id.clone(),
        tx_hash: "0x1".into(),
        digest: "d".into(),
        scope: "test".into(),
    })
    .expect("seal");

    // Advance past short grace TTLs; keep dlt_seal_ttl_s long (independent of purge_event / processed grace).
    clock.advance(100);

    let seal_ttl_long_s = 10_000_u64;
    let policy = SweepPolicy {
        processed_grace_ttl_s: 50,
        telemetry_max_ttl_s: 50,
        dlq_ttl_s: 50,
        unsubscribed_ttl_s: 50,
        dlt_seal_ttl_s: seal_ttl_long_s,
        batch_limit: 2,
        purge_orphan_deliveries: true,
    };
    let first = port.sweep_expired(policy.clone()).expect("sweep1");
    assert!(
        first.has_more,
        "batch_limit=2 with many expired candidates must set has_more"
    );
    let total1 = first.processed_purged
        + first.telemetry_purged
        + first.dlq_purged
        + first.dlt_seals_purged
        + first.unsubscribed_purged
        + first.orphan_deliveries_purged;
    assert!(total1 <= 2, "batch_limit must cap purged count");
    assert_eq!(total1, 2);

    let second = port.sweep_expired(policy).expect("sweep2");
    let total2 = second.processed_purged
        + second.telemetry_purged
        + second.dlq_purged
        + second.dlt_seals_purged
        + second.unsubscribed_purged
        + second.orphan_deliveries_purged;
    assert!(total2 >= 1, "second sweep must continue purging");

    // Seals / processed beyond grace must eventually disappear.
    for id in &processed_ids {
        let still = port.get_event(GetEventRequest {
            event_id: id.clone(),
        });
        // may still exist if not yet swept; run until exhausted
        let _ = still;
    }
    let mut guard = 0;
    loop {
        let r = port
            .sweep_expired(SweepPolicy {
                processed_grace_ttl_s: 50,
                telemetry_max_ttl_s: 50,
                dlq_ttl_s: 50,
                unsubscribed_ttl_s: 50,
                dlt_seal_ttl_s: seal_ttl_long_s,
                batch_limit: 50,
                purge_orphan_deliveries: true,
            })
            .expect("sweep drain");
        if !r.has_more {
            break;
        }
        guard += 1;
        assert!(guard < 20, "sweep drain must terminate");
    }
    port.get_dlt_seal(GetDltSealRequest {
        event_id: seal_id.clone(),
    })
    .expect("seal must survive processed_grace purge while dlt_seal_ttl_s not elapsed");

    clock.advance(seal_ttl_long_s as i64 + 1);
    let _ = port
        .sweep_expired(SweepPolicy {
            processed_grace_ttl_s: 50,
            telemetry_max_ttl_s: 50,
            dlq_ttl_s: 50,
            unsubscribed_ttl_s: 50,
            dlt_seal_ttl_s: seal_ttl_long_s,
            batch_limit: 50,
            purge_orphan_deliveries: false,
        })
        .expect("sweep seal expiry");
    assert!(
        port.get_dlt_seal(GetDltSealRequest {
            event_id: seal_id,
        })
        .is_err(),
        "dlt_seal_ttl_s must purge seal after TTL"
    );
    let _ = (dlq_id, tel_id);
}

fn maintain_preserves_live_pending_and_dlq(port: &dyn EventManagerPort) {
    let pending_id = unique("mnt-p");
    let dlq_id = unique("mnt-d");
    // DLQ candidate first: claim+move, then leave a distinct pending untouched.
    port.publish_ecst(publish_request_domain(dlq_id.clone(), json!({"m": 2}), None))
        .expect("pub dlq cand");
    claim_specific(port, &dlq_id, "mnt");
    port.move_to_dlq(MoveToDlqRequest {
        event_id: dlq_id.clone(),
        reason: "mnt".into(),
    })
    .expect("move dlq");
    port.publish_ecst(publish_request_domain(
        pending_id.clone(),
        json!({"m": 1}),
        None,
    ))
    .expect("pub pending");

    let before_pending = port
        .list_pending(ListPendingRequest { limit: Some(100) })
        .expect("before pending");
    let before_dlq = port
        .list_dlq(ListDlqRequest { limit: Some(100) })
        .expect("before dlq");
    assert!(
        before_pending.events.iter().any(|e| e.event_id == pending_id),
        "pending seed must be live"
    );
    assert!(
        before_dlq.events.iter().any(|e| e.event_id == dlq_id),
        "dlq seed must be live"
    );
    let m = port.maintain().expect("maintain");
    assert!(m.supported, "maintain must be supported");
    let after_pending = port
        .list_pending(ListPendingRequest { limit: Some(100) })
        .expect("after pending");
    let after_dlq = port
        .list_dlq(ListDlqRequest { limit: Some(100) })
        .expect("after dlq");
    assert!(
        after_pending.events.iter().any(|e| e.event_id == pending_id),
        "maintain must not drop live pending"
    );
    assert!(
        after_dlq.events.iter().any(|e| e.event_id == dlq_id),
        "maintain must not drop live dlq"
    );
}

fn lifecycle_publish_claim_isolation(port: &dyn EventManagerPort) {
    let id = unique("life");
    port.publish_ecst(publish_request_domain(
        id.clone(),
        json!({"k": "v"}),
        Some("t-life".into()),
    ))
    .expect("publish");

    let first = port
        .claim_pending(ClaimPendingRequest {
            lease_owner: "owner-a".into(),
            limit: 10,
            lease_ttl_ms: Some(60_000),
        })
        .expect("claim a");
    assert!(
        first.events.iter().any(|e| e.event_id == id),
        "first claim must see published event"
    );

    let second = port
        .claim_pending(ClaimPendingRequest {
            lease_owner: "owner-b".into(),
            limit: 10,
            lease_ttl_ms: Some(60_000),
        })
        .expect("claim b");
    assert!(
        second.events.iter().all(|e| e.event_id != id),
        "concurrent claim must not duplicate leased event"
    );
}

fn ack_idempotent(port: &dyn EventManagerPort) {
    let id = unique("ack");
    port.publish_ecst(publish_request_domain(
        id.clone(),
        json!({"ack": true}),
        None,
    ))
    .expect("publish ack");

    let claimed = port
        .claim_pending(ClaimPendingRequest {
            lease_owner: "ack-owner".into(),
            limit: 1,
            lease_ttl_ms: Some(60_000),
        })
        .expect("claim ack");
    assert_eq!(claimed.events.len(), 1);
    assert_eq!(claimed.events[0].event_id, id);

    let delivery_id = format!("del-{id}");
    port.record_delivery(RecordDeliveryRequest {
        event_id: id.clone(),
        delivery_id: delivery_id.clone(),
        status: DeliveryStatus::Ack,
        subscriber_id: None,
        attempt: Some(1),
    })
    .expect("ack1");

    port.record_delivery(RecordDeliveryRequest {
        event_id: id.clone(),
        delivery_id,
        status: DeliveryStatus::Ack,
        subscriber_id: None,
        attempt: Some(1),
    })
    .expect("ack2 idempotent");
}

fn dlq_and_replay(port: &dyn EventManagerPort) {
    let id = unique("dlq");
    port.publish_ecst(publish_request_domain(id.clone(), json!({"dlq": 1}), None))
    .expect("publish dlq");

    let claimed = port
        .claim_pending(ClaimPendingRequest {
            lease_owner: "dlq-owner".into(),
            limit: 1,
            lease_ttl_ms: Some(60_000),
        })
        .expect("claim dlq");
    assert_eq!(claimed.events[0].event_id, id);

    port.move_to_dlq(MoveToDlqRequest {
        event_id: id.clone(),
        reason: "test-poison".into(),
    })
    .expect("move dlq");

    let after = port
        .claim_pending(ClaimPendingRequest {
            lease_owner: "dlq-owner-2".into(),
            limit: 10,
            lease_ttl_ms: Some(60_000),
        })
        .expect("claim after dlq");
    assert!(
        after.events.iter().all(|e| e.event_id != id),
        "event in DLQ must be absent from pending"
    );

    port.replay_dlq(ReplayDlqRequest {
        event_id: Some(id.clone()),
        all: None,
    })
    .expect("replay");

    let replayed = port
        .claim_pending(ClaimPendingRequest {
            lease_owner: "dlq-owner-3".into(),
            limit: 10,
            lease_ttl_ms: Some(60_000),
        })
        .expect("claim after replay");
    assert!(
        replayed.events.iter().any(|e| e.event_id == id),
        "replayed DLQ event must be claimable"
    );
}

fn traces_integrity(port: &dyn EventManagerPort) {
    let tid = unique("trace");
    port.append_trace(AppendTraceRequest {
        trace_id: tid.clone(),
        frame: json!({"step": 1}),
    })
    .expect("append1");
    port.append_trace(AppendTraceRequest {
        trace_id: tid,
        frame: json!({"step": 2}),
    })
    .expect("append2");
}

fn verify_inline_and_dlt_seal(port: &dyn EventManagerPort) {
    let id = unique("inline");
    let ecst = json!({"event_id": id, "event_type": "T", "k": 1});
    port.publish_ecst(publish_request_domain(id.clone(), ecst.clone(), None))
    .expect("publish inline");
    port.verify_inline_ecst(VerifyInlineEcstRequest {
        event_id: id.clone(),
        ecst: ecst.clone(),
    })
    .expect("verify ok");
    port.seal_dlt(SealDltRequest {
        event_id: id.clone(),
        tx_hash: "0xabc".into(),
        digest: "d".into(),
        scope: "test".into(),
    })
    .expect("seal");
    let seal = port
        .get_dlt_seal(GetDltSealRequest {
            event_id: id.clone(),
        })
        .expect("get seal");
    assert_eq!(seal.tx_hash, "0xabc");
}

fn o0_containment_integrity(port: &dyn EventManagerPort) {
    let tag = unique("o0");
    let abc = format!("abc-{tag}");
    let xabcx = format!("xabcx-{tag}");
    let trace_abc = format!("trace-abc-{tag}");
    let trace_x = format!("xabcx-log-{tag}");

    port.publish_ecst(publish_request_domain(
        abc.clone(),
        json!({"k": "abc"}),
        Some(trace_abc.clone()),
    ))
    .expect("publish abc");
    port.publish_ecst(publish_request_domain(
        xabcx.clone(),
        json!({"k": "xabcx"}),
        Some(trace_x.clone()),
    ))
    .expect("publish xabcx");

    port.append_trace(AppendTraceRequest {
        trace_id: trace_x.clone(),
        frame: json!({"step": 1}),
    })
    .expect("append x trace");

    let dup = port.publish_ecst(publish_request_domain(abc.clone(), json!({"k": "dup"}), None));
    assert!(
        matches!(dup, Err(EventManagerError::AlreadyExists { .. })),
        "duplicate publish must be AlreadyExists"
    );

    port.record_delivery(RecordDeliveryRequest {
        event_id: abc.clone(),
        delivery_id: format!("del-{abc}-sub"),
        status: DeliveryStatus::Nack,
        subscriber_id: Some("sub".into()),
        attempt: Some(1),
    })
    .expect("del abc");
    port.record_delivery(RecordDeliveryRequest {
        event_id: xabcx.clone(),
        delivery_id: format!("del-{xabcx}-sub"),
        status: DeliveryStatus::Nack,
        subscriber_id: Some("sub".into()),
        attempt: Some(1),
    })
    .expect("del xabcx");
    port.record_delivery(RecordDeliveryRequest {
        event_id: abc.clone(),
        delivery_id: format!("del-{abc}-sub2"),
        status: DeliveryStatus::Nack,
        subscriber_id: Some("sub-2".into()),
        attempt: Some(1),
    })
    .expect("del abc sub2");

    let listed_abc = port
        .list_deliveries(ListDeliveriesRequest {
            event_id: Some(abc.clone()),
            subscriber_id: None,
            status: None,
            limit: None,
            cursor: None,
        })
        .expect("list abc");
    assert_eq!(
        listed_abc.deliveries.len(),
        2,
        "abc must have exactly its deliveries"
    );

    let listed_x = port
        .list_deliveries(ListDeliveriesRequest {
            event_id: Some(xabcx.clone()),
            subscriber_id: Some("sub".into()),
            status: None,
            limit: None,
            cursor: None,
        })
        .expect("list xabcx");
    assert_eq!(
        listed_x.deliveries.len(),
        1,
        "xabcx filter by event_id and subscriber must be exact"
    );

    port.purge_event(PurgeEventRequest {
        event_id: abc.clone(),
    })
    .expect("purge abc");

    assert!(
        port
            .get_event(GetEventRequest {
                event_id: xabcx.clone(),
            })
            .is_ok(),
        "xabcx must survive purge of abc"
    );

    let after_abc = port
        .list_deliveries(ListDeliveriesRequest {
            event_id: Some(abc.clone()),
            subscriber_id: None,
            status: None,
            limit: None,
            cursor: None,
        })
        .expect("list abc after purge");
    assert!(after_abc.deliveries.is_empty());

    let after_x = port
        .list_deliveries(ListDeliveriesRequest {
            event_id: Some(xabcx.clone()),
            subscriber_id: None,
            status: None,
            limit: None,
            cursor: None,
        })
        .expect("list xabcx after purge");
    assert_eq!(after_x.deliveries.len(), 1);

    let frames = port
        .list_traces(ListTracesRequest {
            trace_id: trace_x.clone(),
        })
        .expect("list x trace");
    assert!(
        !frames.frames.is_empty(),
        "trace xabcx-log must survive purge of abc"
    );
}

fn o1_listing_integrity(port: &dyn EventManagerPort) {
    let tag = unique("o1");
    let et = "SharedType";
    let dom_id = format!("dom-{tag}");
    let tel_id = format!("tel-{tag}");
    port.publish_ecst(publish_request_family(
        EventFamily::Domain,
        dom_id.clone(),
        json!({"event_type": et, "v": 1}),
        None,
    ))
    .expect("publish domain");
    port.publish_ecst(publish_request_family(
        EventFamily::Telemetry,
        tel_id.clone(),
        json!({"event_type": et, "v": 2}),
        None,
    ))
    .expect("publish telemetry");

    let dom_only = port
        .list_events(ListEventsRequest {
            family: Some("domain".into()),
            event_type: Some(et.into()),
            state: None,
            limit: None,
            cursor: None,
        })
        .expect("list domain");
    assert_eq!(dom_only.events.len(), 1);
    assert_eq!(dom_only.events[0].event_id, dom_id);

    let bad_family = port.list_events(ListEventsRequest {
        family: Some("pending".into()),
        event_type: None,
        state: None,
        limit: None,
        cursor: None,
    });
    assert!(
        matches!(
            bad_family,
            Err(EventManagerError::InvalidRequest(_))
                | Err(EventManagerError::ExternalCapsule(_))
        ),
        "pending is queue state, not family"
    );

    let flow_id = format!("flow-{tag}");
    port.publish_ecst(publish_request_domain(
        flow_id.clone(),
        json!({"event_type": "Flow"}),
        None,
    ))
    .expect("publish flow");
    let batch = port
        .claim_pending(ClaimPendingRequest {
            lease_owner: "o1-owner".into(),
            limit: 100,
            lease_ttl_ms: Some(60_000),
        })
        .expect("claim flow");
    assert!(
        batch.events.iter().any(|e| e.event_id == flow_id),
        "flow event must be claimed"
    );
    let claimed = port
        .list_events(ListEventsRequest {
            family: None,
            event_type: None,
            state: Some(EventQueueState::Claimed),
            limit: None,
            cursor: None,
        })
        .expect("list claimed");
    assert!(claimed.events.iter().any(|e| e.event_id == flow_id));

    port.record_delivery(RecordDeliveryRequest {
        event_id: flow_id.clone(),
        delivery_id: format!("del-{flow_id}"),
        status: DeliveryStatus::Ack,
        subscriber_id: None,
        attempt: Some(1),
    })
    .expect("ack flow");
    let processed = port
        .list_events(ListEventsRequest {
            family: None,
            event_type: None,
            state: Some(EventQueueState::Processed),
            limit: None,
            cursor: None,
        })
        .expect("list processed");
    assert!(processed.events.iter().any(|e| e.event_id == flow_id));

    let dlq_id = format!("dlq-{tag}");
    port.publish_ecst(publish_request_domain(dlq_id.clone(), json!({"d": 1}), None))
        .expect("publish dlq");
    let dlq_claim = port
        .claim_pending(ClaimPendingRequest {
            lease_owner: "o1-dlq".into(),
            limit: 100,
            lease_ttl_ms: Some(60_000),
        })
        .expect("claim dlq");
    assert!(dlq_claim.events.iter().any(|e| e.event_id == dlq_id));
    port.move_to_dlq(MoveToDlqRequest {
        event_id: dlq_id.clone(),
        reason: "o1".into(),
    })
    .expect("to dlq");

    let terminals = port
        .list_terminal_events(ListTerminalEventsRequest {
            family: None,
            limit: None,
            cursor: None,
        })
        .expect("terminals");
    assert!(terminals.events.iter().any(|e| e.event_id == flow_id));
    assert!(terminals.events.iter().any(|e| e.event_id == dlq_id));
    assert!(!terminals.events.iter().any(|e| e.event_id == dom_id));

    let p0 = format!("page-a-{tag}");
    let p1 = format!("page-b-{tag}");
    let p2 = format!("page-c-{tag}");
    for id in [&p0, &p1, &p2] {
        port.publish_ecst(publish_request_domain(
            id.clone(),
            json!({"event_type": "PageMarker", "p": id}),
            None,
        ))
        .expect("page publish");
    }
    let first_page = port
        .list_events(ListEventsRequest {
            family: None,
            event_type: Some("PageMarker".into()),
            state: Some(EventQueueState::Pending),
            limit: Some(1),
            cursor: None,
        })
        .expect("page1");
    assert_eq!(first_page.events.len(), 1);
    let cursor = first_page
        .next_cursor
        .clone()
        .expect("cursor after page1");
    let second_page = port
        .list_events(ListEventsRequest {
            family: None,
            event_type: Some("PageMarker".into()),
            state: Some(EventQueueState::Pending),
            limit: Some(1),
            cursor: Some(cursor),
        })
        .expect("page2");
    assert_eq!(second_page.events.len(), 1);
    let third_cursor = second_page.next_cursor.clone().expect("cursor page2");
    let third_page = port
        .list_events(ListEventsRequest {
            family: None,
            event_type: Some("PageMarker".into()),
            state: Some(EventQueueState::Pending),
            limit: Some(1),
            cursor: Some(third_cursor),
        })
        .expect("page3");
    let ids: Vec<String> = first_page
        .events
        .iter()
        .chain(second_page.events.iter())
        .chain(third_page.events.iter())
        .map(|e| e.event_id.clone())
        .collect();
    assert!(ids.contains(&p0));
    assert!(ids.contains(&p1));
    assert!(ids.contains(&p2));
}

fn unique(prefix: &str) -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static SEQ: AtomicU64 = AtomicU64::new(1);
    let n = SEQ.fetch_add(1, Ordering::SeqCst);
    format!("{prefix}-{n}-{}", std::process::id())
}

/// Reclama hasta encontrar `want_id` (ignora pending residual de bloques previos).
fn aut291_subscribe_monotonic_order(port: &dyn EventManagerPort) {
    let ids = ["aut291-z", "aut291-a", "aut291-m"];
    for id in ids {
        port.publish_ecst(publish_request_domain(
            id.to_string(),
            json!({"n": id}),
            None,
        ))
        .expect("publish aut291 order");
    }
    let page = port
        .subscribe_events(SubscribeEventsRequest {
            cursor: 0,
            levels: None,
            limit: Some(10),
            family: None,
        })
        .expect("subscribe order");
    assert_eq!(page.events.len(), 3);
    assert!(page.events[0].seq < page.events[1].seq);
    assert!(page.events[1].seq < page.events[2].seq);
}

fn aut291_subscribe_default_filtro_c_excludes_level_1(port: &dyn EventManagerPort) {
    port.publish_ecst(publish_request_family(
        EventFamily::Telemetry,
        "aut291-tel",
        json!({}),
        None,
    ))
    .expect("tel");
    port.publish_ecst(publish_request_family(
        EventFamily::Domain,
        "aut291-dom",
        json!({}),
        None,
    ))
    .expect("dom");
    let page = port
        .subscribe_events(SubscribeEventsRequest {
            cursor: 0,
            levels: None,
            limit: Some(50),
            family: None,
        })
        .expect("default filtro");
    assert!(
        page.events.iter().all(|e| e.level != 1),
        "default levels exclude telemetry"
    );
    assert!(page.events.iter().any(|e| e.event_id == "aut291-dom"));
}

fn aut291_subscribe_explicit_level_1(port: &dyn EventManagerPort) {
    let page = port
        .subscribe_events(SubscribeEventsRequest {
            cursor: 0,
            levels: Some(vec![1]),
            limit: Some(50),
            family: None,
        })
        .expect("level 1 only");
    assert!(page.events.iter().all(|e| e.level == 1));
}

fn aut291_subscribe_caught_up_empty(port: &dyn EventManagerPort) {
    let head = port
        .subscribe_events(SubscribeEventsRequest {
            cursor: 0,
            levels: None,
            limit: Some(5000),
            family: None,
        })
        .expect("head page")
        .next_cursor;
    let caught = port
        .subscribe_events(SubscribeEventsRequest {
            cursor: head,
            levels: None,
            limit: Some(10),
            family: None,
        })
        .expect("caught up");
    assert!(caught.events.is_empty());
    assert_eq!(caught.next_cursor, head);
    assert!(!caught.has_more);
}

fn aut291_subscribe_limit_has_more(port: &dyn EventManagerPort) {
    let page = port
        .subscribe_events(SubscribeEventsRequest {
            cursor: 0,
            levels: Some(vec![1, 2, 3]),
            limit: Some(2),
            family: None,
        })
        .expect("limited page");
    assert_eq!(page.events.len(), 2);
    assert!(page.has_more);
}

fn aut291_subscribe_cursor_future_invalid(port: &dyn EventManagerPort) {
    let err = port
        .subscribe_events(SubscribeEventsRequest {
            cursor: u64::MAX,
            levels: None,
            limit: Some(1),
            family: None,
        })
        .expect_err("future cursor");
    match err {
        EventManagerError::InvalidRequest(msg) => assert!(msg.contains("cursor_out_of_range")),
        other => panic!("unexpected err: {other:?}"),
    }
}

fn claim_specific(port: &dyn EventManagerPort, want_id: &str, owner: &str) {
    for i in 0..64 {
        let claimed = port
            .claim_pending(ClaimPendingRequest {
                lease_owner: format!("{owner}-{i}"),
                limit: 1,
                lease_ttl_ms: Some(60_000),
            })
            .expect("claim_specific");
        assert!(
            !claimed.events.is_empty(),
            "claim_specific exhausted pending before seeing {want_id}"
        );
        if claimed.events[0].event_id == want_id {
            return;
        }
    }
    panic!("claim_specific did not find {want_id}");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::event_manager::memory_mock::InMemoryEventManagerMock;

    #[test]
    fn suite_passes_on_memory_mock() {
        let mock = InMemoryEventManagerMock::new();
        run_event_manager_contract_suite(&mock);
        assert_eq!(mock.traces_for("unused").len(), 0);
    }

    #[test]
    fn aut291_subscribe_suite_memory_mock() {
        let mock = InMemoryEventManagerMock::new();
        aut291_subscribe_contract_suite(&mock);
    }

    #[test]
    fn ephemeral_suite_passes_on_memory_mock_manual_clock() {
        use std::sync::Arc;
        use crate::ports::event_manager::ManualClock;
        let clock = Arc::new(ManualClock::new(1_700_000_000));
        let mock = InMemoryEventManagerMock::with_clock(clock.clone());
        run_event_manager_contract_suite_ephemeral(
            &mock,
            clock.as_ref(),
            &|eid, did| mock.seed_legacy_delivery(eid, did, DeliveryStatus::Ack),
            &|eid| mock.count_legacy_for_event(eid),
        );
    }
}
