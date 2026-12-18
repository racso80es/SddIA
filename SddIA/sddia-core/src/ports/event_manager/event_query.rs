//! Filtros, cursor y paginación compartidos (MAN-43 O1).

use super::contract::{
    default_filtro_c_levels, EventFamily, EventQueueState, EventUri, IndexedEvent,
    ListDeliveriesRequest, ListDeliveriesResult, ListEventsRequest, ListEventsResult,
    ListTerminalEventsRequest, ListedDelivery, ListedEvent, SubscribeEventsRequest,
    SubscribeEventsResult, SubscribedEvent,
};
use super::error::EventManagerError;

pub fn parse_family_filter(
    family: &Option<String>,
) -> Result<Option<EventFamily>, EventManagerError> {
    match family.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        None => Ok(None),
        Some(raw) => EventFamily::parse(raw)
            .map(Some)
            .map_err(EventManagerError::InvalidRequest),
    }
}

fn apply_event_filters(
    rows: Vec<IndexedEvent>,
    family: Option<EventFamily>,
    state: Option<EventQueueState>,
    event_type: Option<&str>,
) -> Vec<ListedEvent> {
    rows.into_iter()
        .filter(|r| {
            if let Some(st) = state {
                if r.state != st {
                    return false;
                }
            }
            if let Some(f) = family {
                let Some(uri) = &r.event_uri else {
                    return false;
                };
                if uri.family != f {
                    return false;
                }
            }
            if let Some(et) = event_type {
                if r.ecst.get("event_type").and_then(|v| v.as_str()) != Some(et) {
                    return false;
                }
            }
            true
        })
        .map(|r| ListedEvent {
            event_id: r.event_id,
            ecst: r.ecst,
            trace_id: r.trace_id,
        })
        .collect()
}

fn page_events(
    mut events: Vec<ListedEvent>,
    cursor: &Option<String>,
    limit: usize,
) -> Result<(Vec<ListedEvent>, Option<String>), EventManagerError> {
    events.sort_by(|a, b| a.event_id.cmp(&b.event_id));
    if let Some(c) = cursor.as_deref().filter(|s| !s.is_empty()) {
        let c = c.to_string();
        if events.iter().all(|e| e.event_id <= c) && !events.is_empty() {
            return Err(EventManagerError::InvalidRequest(format!("unknown cursor: {c}")));
        }
        events.retain(|e| e.event_id > c);
    }
    let has_more = events.len() > limit;
    events.truncate(limit);
    let next_cursor = if has_more {
        events.last().map(|e| e.event_id.clone())
    } else {
        None
    };
    Ok((events, next_cursor))
}

pub fn filter_and_page_events(
    rows: Vec<IndexedEvent>,
    req: &ListEventsRequest,
) -> Result<ListEventsResult, EventManagerError> {
    let family = parse_family_filter(&req.family)?;
    let limit = req.limit.unwrap_or(100) as usize;
    let filtered = apply_event_filters(rows, family, req.state, req.event_type.as_deref());
    let (events, next_cursor) = page_events(filtered, &req.cursor, limit)?;
    Ok(ListEventsResult {
        events,
        next_cursor,
    })
}

pub fn filter_terminal_events(
    rows: Vec<IndexedEvent>,
    req: &ListTerminalEventsRequest,
) -> Result<ListEventsResult, EventManagerError> {
    let terminal: Vec<IndexedEvent> = rows
        .into_iter()
        .filter(|r| {
            matches!(
                r.state,
                EventQueueState::Processed | EventQueueState::DeadLetter
            )
        })
        .collect();
    let list_req = ListEventsRequest {
        family: req.family.clone(),
        event_type: None,
        state: None,
        limit: req.limit,
        cursor: req.cursor.clone(),
    };
    filter_and_page_events(terminal, &list_req)
}

pub fn page_deliveries(
    mut deliveries: Vec<ListedDelivery>,
    req: &ListDeliveriesRequest,
) -> Result<ListDeliveriesResult, EventManagerError> {
    deliveries.sort_by(|a, b| a.delivery_id.cmp(&b.delivery_id));
    let limit = req.limit.unwrap_or(u32::MAX) as usize;
    if let Some(c) = req.cursor.as_deref().filter(|s| !s.is_empty()) {
        let c = c.to_string();
        if deliveries.iter().all(|d| d.delivery_id <= c) && !deliveries.is_empty() {
            return Err(EventManagerError::InvalidRequest(format!("unknown cursor: {c}")));
        }
        deliveries.retain(|d| d.delivery_id > c);
    }
    let has_more = deliveries.len() > limit;
    deliveries.truncate(limit);
    let next_cursor = if has_more {
        deliveries.last().map(|d| d.delivery_id.clone())
    } else {
        None
    };
    Ok(ListDeliveriesResult {
        deliveries,
        next_cursor,
    })
}

pub fn indexed_from_parts(
    event_uri: Option<EventUri>,
    event_id: String,
    ecst: serde_json::Value,
    trace_id: Option<String>,
    state: EventQueueState,
) -> IndexedEvent {
    IndexedEvent {
        event_uri,
        event_id,
        ecst,
        trace_id,
        state,
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SubscriptionEntry {
    pub seq: u64,
    pub event_id: String,
    pub level: u8,
    pub ecst: serde_json::Value,
    pub trace_id: Option<String>,
    pub event_uri: Option<EventUri>,
}

pub fn normalize_subscribe_levels(levels: &Option<Vec<u8>>) -> Result<Vec<u8>, EventManagerError> {
    let raw = match levels {
        Some(v) if !v.is_empty() => v.clone(),
        _ => default_filtro_c_levels(),
    };
    let mut out = Vec::new();
    for level in raw {
        if !(1..=3).contains(&level) {
            return Err(EventManagerError::InvalidRequest(format!("invalid level: {level}")));
        }
        if !out.contains(&level) {
            out.push(level);
        }
    }
    out.sort_unstable();
    Ok(out)
}

pub fn clamp_subscribe_limit(limit: Option<u32>) -> u32 {
    limit.unwrap_or(100).clamp(1, 5000)
}

pub fn level_for_subscription_uri(uri: &Option<EventUri>) -> Option<u8> {
    uri.as_ref().map(|u| u.family.filtro_c_level())
}

pub fn filter_subscription_rows(
    mut rows: Vec<SubscriptionEntry>,
    levels: &[u8],
    family: Option<EventFamily>,
) -> Vec<SubscriptionEntry> {
    rows.retain(|r| levels.contains(&r.level));
    if let Some(f) = family {
        rows.retain(|r| r.event_uri.as_ref().map(|u| u.family) == Some(f));
    }
    rows.sort_by_key(|r| r.seq);
    rows
}

pub fn page_subscribe_rows(
    rows: Vec<SubscriptionEntry>,
    cursor: u64,
    head: u64,
    limit: u32,
) -> Result<SubscribeEventsResult, EventManagerError> {
    if cursor > head {
        return Err(EventManagerError::InvalidRequest("cursor_out_of_range".into()));
    }
    if cursor == head {
        return Ok(SubscribeEventsResult {
            events: vec![],
            next_cursor: cursor,
            has_more: false,
        });
    }
    let limit = limit as usize;
    let filtered: Vec<SubscriptionEntry> = rows.into_iter().filter(|r| r.seq > cursor).collect();
    let has_more = filtered.len() > limit;
    let chunk: Vec<SubscriptionEntry> = filtered.into_iter().take(limit).collect();
    let next_cursor = chunk.last().map(|r| r.seq).unwrap_or(cursor);
    let events = chunk
        .into_iter()
        .map(|r| SubscribedEvent {
            seq: r.seq,
            event_id: r.event_id,
            level: r.level,
            ecst: r.ecst,
            trace_id: r.trace_id,
            event_uri: r.event_uri,
        })
        .collect();
    Ok(SubscribeEventsResult {
        events,
        next_cursor,
        has_more,
    })
}

pub fn paginate_subscribe_request(
    rows: Vec<SubscriptionEntry>,
    head: u64,
    req: &SubscribeEventsRequest,
) -> Result<SubscribeEventsResult, EventManagerError> {
    let levels = normalize_subscribe_levels(&req.levels)?;
    let family = parse_family_filter(&req.family)?;
    let limit = clamp_subscribe_limit(req.limit);
    let filtered = filter_subscription_rows(rows, &levels, family);
    page_subscribe_rows(filtered, req.cursor, head, limit)
}
