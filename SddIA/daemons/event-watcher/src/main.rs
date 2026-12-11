use sddia_daemon_runtime::{
    find_repo_root, install_termination_handlers, load_bus_topology, shutdown_requested,
    sleep_interruptible, BusTopology, DaemonRuntime,
};
use sddia_core::ports::event_manager::{
    ClaimPendingRequest, DeliveryStatus, EventManagerError, GetEventRequest,
    ListDeliveriesRequest, ListEventsRequest, RecordDeliveryRequest,
};
use event_watcher::hygiene::{
    classify_hygiene_error, default_sweep_policy, run_hygiene_pass, HygieneBackoff, HygieneClock,
};
use sddia_event_manager_host::with_productive_port;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::env;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use std::{thread, time::Duration};

const POLL_SECONDS: u64 = 2;
const MAX_ROUTE_ATTEMPTS: u32 = 3;
const HEARTBEAT_TICK_SECONDS: u64 = 10;
/// Crash-Only (Vía D): fallos consecutivos de emisión side-channel.
const HEARTBEAT_EMIT_FAIL_BUDGET: u32 = 5;
/// Tope de rutas en vuelo (evita inanición: pending largo no bloquea domain/telemetry).
const MAX_IN_FLIGHT_ROUTES: usize = 16;
/// Misma cadencia que el sweeper. El watcher la dispara aunque ese proceso no corra.
const HEARTBEAT_AUDIT_SWEEP_SECONDS: u64 = 30;
/// Volcado de contadores acumulados en log de claim (AUT-32).
const CLAIM_METRICS_EVERY_N_TICKS: u64 = 15;
/// Entrega del watcher al cerrar `route-domain-event` (MAN-43 O3).
const WATCHER_ROUTE_DOMAIN_SUBSCRIBER: &str = "watcher.route-domain-event";

static METRIC_ROUTES_CLAIMED: AtomicU64 = AtomicU64::new(0);
static METRIC_ROUTES_OK: AtomicU64 = AtomicU64::new(0);
static METRIC_ROUTES_FAIL: AtomicU64 = AtomicU64::new(0);
static CLAIM_TICK_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct ClaimTickStats {
    pending_rows: usize,
    claimed: u32,
    skipped_file: u32,
    skipped_book: u32,
    skipped_inflight: u32,
    open_failed: u32,
}

fn log_claim_tick(store_label: &str, stats: ClaimTickStats) {
    println!(
        "[WATCHER] claim_store_pending store={store_label} pending_rows={} claimed={} skipped_file={} skipped_book={} skipped_inflight={} open_failed={}",
        stats.pending_rows,
        stats.claimed,
        stats.skipped_file,
        stats.skipped_book,
        stats.skipped_inflight,
        stats.open_failed,
    );
    let tick = CLAIM_TICK_COUNTER.fetch_add(1, Ordering::Relaxed) + 1;
    if tick.is_multiple_of(CLAIM_METRICS_EVERY_N_TICKS) {
        println!(
            "[WATCHER] claim_metrics cumulative routes_claimed={} routes_ok={} routes_fail={}",
            METRIC_ROUTES_CLAIMED.load(Ordering::Relaxed),
            METRIC_ROUTES_OK.load(Ordering::Relaxed),
            METRIC_ROUTES_FAIL.load(Ordering::Relaxed),
        );
    }
}

struct ProbeClock {
    last_audit: Instant,
    last_vitality: Instant,
    vitality_secs: u64,
}

struct RouteBook {
    processing: HashSet<String>,
    routed_ok: HashSet<String>,
    attempts: HashMap<String, u32>,
}

impl RouteBook {
    fn new() -> Self {
        Self {
            processing: HashSet::new(),
            routed_ok: HashSet::new(),
            attempts: HashMap::new(),
        }
    }

    fn in_flight(&self) -> usize {
        self.processing.len()
    }
}

/// AUT-67: no abrir `events.redb` para claim mientras hijos `route-*` siguen en vuelo.
fn routes_block_store_claim(book: &RouteBook) -> bool {
    book.in_flight() > 0
}

fn tick_hygiene(
    repo: &Path,
    book: &SharedBook,
    clock: &mut HygieneClock,
    backoff: &mut HygieneBackoff,
) {
    let now = Instant::now();
    if backoff.active(now) {
        return;
    }
    if !clock.tick_due(now) {
        return;
    }
    if let Ok(b) = book.lock() {
        if routes_block_store_claim(&b) {
            return;
        }
    }
    let policy = default_sweep_policy();
    match with_productive_port(repo, "hygiene_tick", |port| {
        run_hygiene_pass(port, &policy, clock, now)
    }) {
        Ok(_) => {
            backoff.reset_on_success();
            clock.mark_tick_ran(now);
            println!("[WATCHER] hygiene_tick outcome=ok");
        }
        Err(e) => {
            let outcome = classify_hygiene_error(&e);
            eprintln!("[WATCHER] hygiene_tick outcome={outcome} err={e}");
            if outcome == "locked" {
                backoff.on_lock_contention(now);
            }
            clock.mark_tick_ran(now);
        }
    }
}

type SharedBook = Arc<Mutex<RouteBook>>;

fn spawn_heartbeat_worker(
    centinela: Arc<Mutex<DaemonRuntime>>,
    top: BusTopology,
) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        let mut fails = 0u32;
        while !shutdown_requested() {
            let tick_result = {
                if let Ok(mut rt) = centinela.lock() {
                    rt.tick(&top)
                } else {
                    Err("lock poisoned".into())
                }
            };
            match tick_result {
                Ok(()) => fails = 0,
                Err(e) => {
                    fails += 1;
                    eprintln!("[WATCHER] heartbeat keepalive: {e} (fail {fails}/{HEARTBEAT_EMIT_FAIL_BUDGET})");
                    if fails >= HEARTBEAT_EMIT_FAIL_BUDGET {
                        panic!(
                            "Fallo crítico termodinámico: Incapacidad de reportar telemetría (side-channel). Abortando entidad para evitar estado Zombi. last_error={e}"
                        );
                    }
                }
            }
            if sleep_interruptible(Duration::from_secs(HEARTBEAT_TICK_SECONDS)) {
                break;
            }
        }
    })
}

fn execute_process_bin(repo: &Path) -> PathBuf {
    if let Ok(p) = env::var("SDDIA_EXECUTE_PROCESS_BIN") {
        if !p.trim().is_empty() {
            return PathBuf::from(p);
        }
    }
    sddia_daemon_runtime::resolve_execute_process_elf(repo)
        .unwrap_or_else(|| repo.join("SddIA/target/debug/execute-process"))
}

fn fractal_watch_enabled() -> bool {
    !matches!(
        env::var("SDDIA_LAB_WATCH_FRACTAL")
            .unwrap_or_else(|_| "0".into())
            .to_ascii_lowercase()
            .as_str(),
        "0" | "false" | "no"
    )
}

fn watch_targets(repo: &Path, top: &sddia_daemon_runtime::BusTopology) -> Vec<(PathBuf, String)> {
    // Vía B: telemetría (Daemon_Heartbeat) antes que pending/dominio/orquestación.
    let mut targets = Vec::new();
    if fractal_watch_enabled() {
        targets.push((top.telemetry.clone(), "route-telemetry".into()));
    }
    // Dominio: solo claim_pending (MAN-43 O3); no read_dir sobre pending.
    if fractal_watch_enabled() {
        targets.push((top.domain.clone(), "route-domain".into()));
        targets.push((top.orchestration.clone(), "route-orchestration".into()));
    }
    let _ = repo;
    targets
}

fn has_dead_letter_witnesses(repo: &Path, _top: &sddia_daemon_runtime::BusTopology, event_uuid: &str) -> bool {
    with_productive_port(repo, "watcher_dl_witness", |port| {
        let rows = port
            .list_deliveries(ListDeliveriesRequest {
                event_id: Some(event_uuid.to_string()),
                subscriber_id: None,
                status: Some(DeliveryStatus::Nack),
                limit: Some(100),
                cursor: None,
            })
            .map_err(|e| e.to_string())?;
        Ok(!rows.deliveries.is_empty())
    })
    .unwrap_or(false)
}

fn fractal_process_family(process_name: &str) -> Option<&'static str> {
    match process_name {
        "route-telemetry" => Some("telemetry"),
        "route-domain" => Some("domain"),
        "route-orchestration" => Some("orchestration"),
        _ => None,
    }
}

fn fractal_deliveries_all_terminal(repo: &Path, event_id: &str) -> bool {
    with_productive_port(repo, "watcher_fractal_terminal", |port| {
        let rows = port
            .list_deliveries(ListDeliveriesRequest {
                event_id: Some(event_id.to_string()),
                subscriber_id: None,
                status: None,
                limit: Some(500),
                cursor: None,
            })
            .map_err(|e| e.to_string())?;
        if rows.deliveries.is_empty() {
            return Ok(false);
        }
        Ok(rows.deliveries.iter().all(|d| {
            matches!(d.status, DeliveryStatus::Ack | DeliveryStatus::Nack)
        }))
    })
    .unwrap_or(false)
}

fn list_fractal_events(repo: &Path, family: &str) -> Result<Vec<(String, Value)>, String> {
    with_productive_port(repo, "watcher_list_fractal", |port| {
        port.list_events(ListEventsRequest {
            family: Some(family.to_string()),
            event_type: None,
            state: None,
            limit: Some(500),
            cursor: None,
        })
        .map(|r| {
            r.events
                .into_iter()
                .map(|e| (e.event_id, e.ecst))
                .collect()
        })
        .map_err(|e| e.to_string())
    })
}

fn tick_fractal_routes(
    repo: &Path,
    shared: &Arc<Mutex<DaemonRuntime>>,
    book: &SharedBook,
    watch_dir: &Path,
    process_name: &str,
    family: &str,
) -> Result<(), String> {
    let mut events = list_fractal_events(repo, family)?;
    if process_name == "route-telemetry" {
        events.sort_by_key(|(_, ecst)| {
            let hb = ecst.get("event_type").and_then(|v| v.as_str()) == Some("Daemon_Heartbeat");
            (
                !hb,
                ecst.get("event_id")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
            )
        });
    } else {
        events.sort_by(|a, b| a.0.cmp(&b.0));
    }
    for (event_uuid, _ecst) in events {
        {
            let b = book.lock().map_err(|_| "route book lock poisoned".to_string())?;
            if b.in_flight() >= MAX_IN_FLIGHT_ROUTES {
                break;
            }
        }
        let rel = format!("eda://{family}/{event_uuid}");
        let key = format!(
            "{}/{}.json",
            watch_dir.file_name().unwrap_or_default().to_string_lossy(),
            event_uuid
        );
        {
            let b = book.lock().map_err(|_| "route book lock poisoned".to_string())?;
            if let Some(skip) = watcher_skip_reason(
                &event_uuid,
                &key,
                process_name,
                &b,
                repo,
                &load_bus_topology(repo),
            ) {
                let _ = watcher_skip_emits_hot_path_trace(&skip);
                continue;
            }
        }
        println!("[WATCHER] Puerto: {key} → {process_name} (async)");
        if let Ok(mut rt) = shared.lock() {
            rt.note_stimulus();
        }
        {
            let mut b = book.lock().map_err(|_| "route book lock poisoned".to_string())?;
            b.processing.insert(event_uuid.clone());
            *b.attempts.entry(key.clone()).or_insert(0) += 1;
        }
        let book_c = Arc::clone(book);
        let repo_c = repo.to_path_buf();
        let pname = process_name.to_string();
        let uri_c = rel.clone();
        let uuid_c = event_uuid.clone();
        let key_c = key.clone();
        thread::spawn(move || {
            let out = invoke_route_process(&repo_c, &uri_c, &pname);
            if let Ok(mut b) = book_c.lock() {
                apply_route_outcome_fractal(
                    &mut b, &pname, &repo_c, &uuid_c, &key_c, &uri_c, &out,
                );
            }
        });
    }
    Ok(())
}

fn parse_vitality_probe_seconds(raw: Option<&str>) -> u64 {
    match raw.map(str::trim).filter(|s| !s.is_empty()) {
        None => 300,
        Some(s) => match s.parse::<u64>() {
            Ok(n) if n >= 30 => n,
            _ => 30,
        },
    }
}

fn probe_clock_due_now() -> ProbeClock {
    let vitality_secs =
        parse_vitality_probe_seconds(env::var("SDDIA_VITALITY_PROBE_SECONDS").ok().as_deref());
    ProbeClock {
        last_audit: Instant::now() - Duration::from_secs(HEARTBEAT_AUDIT_SWEEP_SECONDS),
        last_vitality: Instant::now() - Duration::from_secs(vitality_secs),
        vitality_secs,
    }
}

fn invoke_named_probe(repo: &Path, process: &str, inputs: &str, label: &str) {
    let runner = execute_process_bin(repo);
    let mut child = match Command::new(&runner)
        .args(["--process", process, "--inputs", inputs])
        .current_dir(repo)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            eprintln!("[WATCHER] {label} spawn: {e}");
            return;
        }
    };
    loop {
        if shutdown_requested() {
            let _ = child.kill();
            let _ = child.wait();
            return;
        }
        match child.try_wait() {
            Ok(Some(_)) => {
                if let Ok(out) = child.wait_with_output() {
                    if !out.status.success() {
                        let err = String::from_utf8_lossy(&out.stderr);
                        let so = String::from_utf8_lossy(&out.stdout);
                        eprintln!(
                            "[WATCHER] {label}: {}",
                            if !err.trim().is_empty() {
                                err.trim()
                            } else {
                                so.trim()
                            }
                        );
                    }
                }
                return;
            }
            Ok(None) => thread::sleep(Duration::from_millis(100)),
            Err(e) => {
                eprintln!("[WATCHER] {label} wait: {e}");
                return;
            }
        }
    }
}

fn tick_probes(repo: &Path, clock: &mut ProbeClock) {
    if shutdown_requested() {
        return;
    }
    if clock.last_audit.elapsed() >= Duration::from_secs(HEARTBEAT_AUDIT_SWEEP_SECONDS) {
        invoke_named_probe(
            repo,
            "daemon-heartbeat-audit",
            r#"{"sweep":true}"#,
            "daemon-heartbeat-audit",
        );
        clock.last_audit = Instant::now();
    }
    if shutdown_requested() {
        return;
    }
    if clock.last_vitality.elapsed() >= Duration::from_secs(clock.vitality_secs) {
        invoke_named_probe(repo, "system-vitality-probe", "{}", "system-vitality-probe");
        clock.last_vitality = Instant::now();
    }
}

/// Ids con entrega `pending`. No lee el ECST. Un fichero pending ya presente lo deja al barrido.
fn claim_store_pending(repo: &Path, top: &BusTopology, book: &SharedBook) {
    if let Ok(b) = book.lock() {
        if routes_block_store_claim(&b) {
            eprintln!(
                "[WATCHER] claim_store_pending deferred: in_flight={}",
                b.in_flight()
            );
            return;
        }
    }
    let mut stats = ClaimTickStats::default();
    let claimed = match with_productive_port(repo, "claim_pending", |port| {
        port.claim_pending(ClaimPendingRequest {
            lease_owner: "event-watcher".into(),
            limit: MAX_IN_FLIGHT_ROUTES as u32,
            lease_ttl_ms: Some(30_000),
        })
        .map(|r| r.events)
        .map_err(|e| e.to_string())
    }) {
        Ok(events) => events,
        Err(err) => {
            stats.open_failed = 1;
            log_claim_tick("port", stats);
            eprintln!("[WATCHER] claim_pending: {err}");
            return;
        }
    };
    stats.pending_rows = claimed.len();
    let mut launches: Vec<(String, String)> = Vec::new();
    for ev in claimed {
        let event_id = ev.event_id;
        {
            let Ok(mut b) = book.lock() else { break; };
            if b.processing.contains(&event_id) || b.in_flight() >= MAX_IN_FLIGHT_ROUTES {
                stats.skipped_inflight += 1;
                continue;
            }
            b.processing.insert(event_id.clone());
        }
        stats.claimed += 1;
        let key = format!("pending/{}.json", event_id);
        launches.push((event_id, key));
    }
    let _ = top;
    log_claim_tick("port", stats);
    for (uuid_c, key) in launches {
        METRIC_ROUTES_CLAIMED.fetch_add(1, Ordering::Relaxed);
        let repo_c = repo.to_path_buf();
        let book_c = Arc::clone(book);
        let event_id_log = uuid_c.clone();
        let uri_c = format!("eda://domain/{uuid_c}");
        thread::spawn(move || {
            println!(
                "[WATCHER] route spawn event_id={event_id_log} subscriber=route-domain-event"
            );
            let out = invoke_route_process(&repo_c, &event_id_log, "route-domain-event");
            let ack = if out.status.success() {
                METRIC_ROUTES_OK.fetch_add(1, Ordering::Relaxed);
                DeliveryStatus::Ack
            } else {
                METRIC_ROUTES_FAIL.fetch_add(1, Ordering::Relaxed);
                DeliveryStatus::Nack
            };
            let delivery_id = format!("{uuid_c}:{WATCHER_ROUTE_DOMAIN_SUBSCRIBER}");
            if let Err(e) = with_productive_port(&repo_c, "record_delivery", |port| {
                port.record_delivery(RecordDeliveryRequest {
                    event_id: uuid_c.clone(),
                    delivery_id,
                    status: ack,
                    subscriber_id: Some(WATCHER_ROUTE_DOMAIN_SUBSCRIBER.to_string()),
                    attempt: None,
                })
                .map_err(|e| e.to_string())
            }) {
                eprintln!("[WATCHER] record_delivery error event_id={uuid_c}: {e}");
            }
            if let Ok(mut b) = book_c.lock() {
                apply_route_outcome_fractal(
                    &mut b,
                    "route-domain-event",
                    &repo_c,
                    &uuid_c,
                    &key,
                    &uri_c,
                    &out,
                );
            }
        });
    }
}

fn claim_store_fractal(_repo: &Path, _book: &SharedBook) {}

fn invoke_route_process(repo: &Path, route_input: &str, process_name: &str) -> Output {
    let runner = execute_process_bin(repo);
    let payload = if process_name == "route-domain-event" {
        json!({ "event_id": route_input })
    } else {
        json!({ "event_uri": route_input })
    }
    .to_string();
    Command::new(&runner)
        .args(["--process", process_name, "--inputs", &payload])
        .current_dir(repo)
        .env("SDDIA_CLI_FOREGROUND", "1")
        .output()
        .unwrap_or_else(|e| {
            eprintln!("[WATCHER] spawn execute-process: {e}");
            Command::new("false").output().expect("false")
        })
}

fn event_exists_on_port(repo: &Path, event_id: &str) -> bool {
    with_productive_port(repo, "watcher_get_event", |port| {
        match port.get_event(GetEventRequest {
            event_id: event_id.to_string(),
        }) {
            Ok(_) => Ok(true),
            Err(EventManagerError::NotFound(_)) => Ok(false),
            Err(e) => Err(e.to_string()),
        }
    })
    .unwrap_or(false)
}

fn load_event_ecst(repo: &Path, event_id: &str) -> Option<Value> {
    with_productive_port(repo, "watcher_load_ecst", |port| {
        match port.get_event(GetEventRequest {
            event_id: event_id.to_string(),
        }) {
            Ok(r) => Ok(Some(r.ecst)),
            Err(EventManagerError::NotFound(_)) => Ok(None),
            Err(e) => Err(e.to_string()),
        }
    })
    .ok()
    .flatten()
}

fn prune_routed_ok(book: &mut RouteBook, repo: &Path) {
    book.routed_ok
        .retain(|u| event_exists_on_port(repo, u));
}

fn fractal_side_effect_committed(repo: &Path, event_uuid: &str) -> bool {
    let Some(body) = load_event_ecst(repo, event_uuid) else {
        return false;
    };
    let Some(ds) = body.get("delivery_state").and_then(|v| v.as_object()) else {
        return false;
    };
    // Eco Telegram: si el fallback ya entregó, no re-despachar mientras queden fallos no-terminales.
    ds.iter().any(|(k, v)| {
        let st = v.as_str().unwrap_or("");
        (k.contains("telegram-fallback") || k.contains("send-telegram"))
            && (st == "success" || st == "skipped-already-delivered" || st.starts_with("skipped"))
    })
}

fn watcher_skip_reason(
    event_uuid: &str,
    key: &str,
    process_name: &str,
    book: &RouteBook,
    repo: &Path,
    top: &sddia_daemon_runtime::BusTopology,
) -> Option<String> {
    if book.processing.contains(event_uuid) {
        return Some(format!("in-flight uuid={event_uuid}"));
    }
    if book.routed_ok.contains(event_uuid) && event_exists_on_port(repo, event_uuid) {
        return Some(format!("routed-ok pending event uuid={event_uuid}"));
    }
    if process_name != "route-domain-event" && fractal_deliveries_all_terminal(repo, event_uuid) {
        return Some(format!("fractal-terminal uuid={event_uuid}"));
    }
    if process_name == "route-domain-event" && has_dead_letter_witnesses(repo, top, event_uuid) {
        return Some("dead-letter kaizen".into());
    }
    if book.attempts.get(key).copied().unwrap_or(0) >= MAX_ROUTE_ATTEMPTS {
        if process_name != "route-domain-event" && fractal_side_effect_committed(repo, event_uuid) {
            return Some(format!("max attempts + side-effect committed ({MAX_ROUTE_ATTEMPTS})"));
        }
        return Some(format!("max attempts ({MAX_ROUTE_ATTEMPTS})"));
    }
    None
}

/// Poll-loop skip never emits console I/O (KA-DISK-1/2/3). One-shot traces live in apply_route_outcome_*.
fn watcher_skip_emits_hot_path_trace(_skip: &str) -> bool {
    false
}

fn run_route_cli(repo: &Path, event_uri: &str) -> i32 {
    let runner = execute_process_bin(repo);
    let payload = json!({ "event_uri": event_uri }).to_string();
    let out = Command::new(&runner)
        .args(["--process", "route-domain-event", "--inputs", &payload])
        .current_dir(repo)
        .env("SDDIA_CLI_FOREGROUND", "1")
        .output();
    match out {
        Ok(o) => {
            print!("{}", String::from_utf8_lossy(&o.stdout));
            if o.status.success() { 0 } else { 1 }
        }
        Err(e) => {
            eprintln!("{e}");
            1
        }
    }
}

fn apply_route_outcome_fractal(
    book: &mut RouteBook,
    process_name: &str,
    repo: &Path,
    event_uuid: &str,
    key: &str,
    event_uri: &str,
    out: &Output,
) {
    book.processing.remove(event_uuid);
    let still = event_exists_on_port(repo, event_uuid);
    if out.status.success() {
        if still {
            book.routed_ok.insert(event_uuid.to_string());
        } else {
            book.routed_ok.remove(event_uuid);
            book.attempts.remove(key);
        }
    } else if !(process_name != "route-domain-event"
        && still
        && fractal_side_effect_committed(repo, event_uuid))
    {
        book.routed_ok.remove(event_uuid);
    }
    if out.status.success() {
        if !still {
            book.attempts.remove(key);
        }
        let note = if still {
            " (evento persiste — consenso incompleto)"
        } else {
            " (purgado)"
        };
        println!("[WATCHER] {event_uri}: enrutado ({process_name}){note}");
    } else {
        let err = String::from_utf8_lossy(&out.stderr);
        let so = String::from_utf8_lossy(&out.stdout);
        eprintln!(
            "[WATCHER] {process_name} falló ({event_uri}): {}",
            if !err.trim().is_empty() {
                err.trim()
            } else {
                so.trim()
            }
        );
    }
}

fn run_watcher(repo: PathBuf, once: bool) -> Result<(), String> {
    let top = load_bus_topology(&repo);
    let mut centinela = DaemonRuntime::new(repo.clone(), "event-watcher");
    centinela.bootstrap(&top)?;
    if !once {
        if let Err(e) = install_termination_handlers() {
            eprintln!("[WATCHER] {e}");
        }
    }
    let shared = Arc::new(Mutex::new(centinela));
    let book: SharedBook = Arc::new(Mutex::new(RouteBook::new()));
    let hb = if once {
        None
    } else {
        Some(spawn_heartbeat_worker(Arc::clone(&shared), top.clone()))
    };
    let targets = watch_targets(&repo, &top);
    let mut probes = probe_clock_due_now();
    let start = Instant::now();
    let mut hygiene_clock = HygieneClock::new(start);
    let mut hygiene_backoff = HygieneBackoff::new();
    if once {
        println!(
            "[WATCHER] Iniciado. roots= {:?}",
            targets.iter().map(|(p, _)| p.display().to_string()).collect::<Vec<_>>()
        );
    } else {
        println!(
            "[WATCHER] Iniciado (keepalive heartbeat cada {HEARTBEAT_TICK_SECONDS}s; rutas async max={MAX_IN_FLIGHT_ROUTES}). roots= {:?}",
            targets.iter().map(|(p, _)| p.display().to_string()).collect::<Vec<_>>()
        );
    }
    while !shutdown_requested() {
        tick_probes(&repo, &mut probes);
        tick_hygiene(&repo, &book, &mut hygiene_clock, &mut hygiene_backoff);
        claim_store_pending(&repo, &top, &book);
        {
            let mut b = book.lock().map_err(|_| "route book lock poisoned".to_string())?;
            prune_routed_ok(&mut b, &repo);
        }
        for (watch_dir, process_name) in &targets {
            if process_name == "route-domain-event" {
                continue;
            }
            if let Some(family) = fractal_process_family(process_name) {
                tick_fractal_routes(&repo, &shared, &book, watch_dir, process_name, family)?;
            }
        }
        claim_store_fractal(&repo, &book);
        {
            let mut rt = shared
                .lock()
                .map_err(|_| "lock poisoned".to_string())?;
            rt.tick(&top)?;
        }
        if once {
            // Modo once: espera breve a que vuelen los spawns (lab/CI).
            let deadline = std::time::Instant::now() + Duration::from_secs(120);
            while std::time::Instant::now() < deadline {
                let inflight = book
                    .lock()
                    .map(|b| b.in_flight())
                    .unwrap_or(0);
                if inflight == 0 {
                    break;
                }
                thread::sleep(Duration::from_millis(200));
            }
            println!("[WATCHER] Ciclo único (--once). Fin.");
            break;
        }
        if sleep_interruptible(Duration::from_secs(POLL_SECONDS)) {
            break;
        }
    }
    if let Some(h) = hb {
        let _ = h.join();
    }
    if let Ok(mut rt) = shared.lock() {
        if once {
            rt.shutdown();
        } else {
            rt.graceful_shutdown(&top);
        }
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let repo = match find_repo_root() {
        Ok(r) => r,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    if let Some(idx) = args.iter().position(|a| a == "--event-file-path") {
        let path = args.get(idx + 1).map(|s| s.as_str()).unwrap_or("");
        std::process::exit(run_route_cli(&repo, path));
    }
    let once = args.iter().any(|a| a == "--once");
    if let Err(e) = run_watcher(repo, once) {
        eprintln!("[WATCHER] {e}");
        std::process::exit(1);
    }
}

