//! Puente NFT-ready: delegación a proceso externo vía JSON por stdin/stdout (contrato 2.1).

use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};

use serde_json::{json, Value};
use sddia_core::ports::event_manager::{
    AppendTraceRequest, ClaimPendingRequest, ClaimPendingResult, DeliveryStatus, EventManagerError,
    EventManagerPort, GetDltSealRequest, GetDltSealResult, GetEventRequest, GetEventResult,
    HandshakeVersionRequest, HandshakeVersionResult, ListDeliveriesRequest, ListDeliveriesResult,
    ListDlqRequest, ListDlqResult, ListEventsRequest, ListEventsResult, ListPendingRequest,
    ListPendingResult, ListTerminalEventsRequest, ListTracesRequest, ListTracesResult,
    MaintainResult, ManualClock, MoveToDlqRequest, PublishEcstRequest, PublishEcstResult,
    PurgeEventRequest, RecordDeliveryRequest, ReplayDlqRequest, SealDltRequest, SweepExpiredResult,
    SweepPolicy,
};

struct ExternalCapsuleInner {
    exe: PathBuf,
    child: Option<Child>,
    /// Si presente, el hijo lee `FileClock` vía `SDDIA_EM_CLOCK_PATH`.
    clock_path: Option<PathBuf>,
}

/// Delegación stateful: un único hijo mantiene estado (mock en el dummy).
pub struct ExternalCapsuleEventAdapter {
    inner: Mutex<ExternalCapsuleInner>,
    /// Reloj padre: se materializa en `clock_path` antes de cada RPC (suite efímera).
    clock: Option<Arc<ManualClock>>,
}

impl ExternalCapsuleEventAdapter {
    pub fn new(exe: impl Into<PathBuf>) -> Self {
        Self {
            inner: Mutex::new(ExternalCapsuleInner {
                exe: exe.into(),
                child: None,
                clock_path: None,
            }),
            clock: None,
        }
    }

    /// Dummy External con `FileClock` sincronizado desde `ManualClock` en cada RPC.
    pub fn with_file_clock(
        exe: impl Into<PathBuf>,
        clock: Arc<ManualClock>,
        clock_path: impl Into<PathBuf>,
    ) -> Result<Self, EventManagerError> {
        let clock_path = clock_path.into();
        let _ = clock.mirror_to_file(&clock_path);
        clock
            .write_to_file(&clock_path)
            .map_err(|e| EventManagerError::ExternalCapsule(format!("clock file: {e}")))?;
        Ok(Self {
            inner: Mutex::new(ExternalCapsuleInner {
                exe: exe.into(),
                child: None,
                clock_path: Some(clock_path),
            }),
            clock: Some(clock),
        })
    }

    /// Alias: abre con fichero de reloj (el padre debe espejar/avanzar el mismo path).
    pub fn open_with_clock_file(exe: impl Into<PathBuf>, clock_file: PathBuf) -> Self {
        Self {
            inner: Mutex::new(ExternalCapsuleInner {
                exe: exe.into(),
                child: None,
                clock_path: Some(clock_file),
            }),
            clock: None,
        }
    }

    fn sync_clock(&self) {
        let Some(clock) = &self.clock else {
            return;
        };
        let Ok(g) = self.inner.lock() else {
            return;
        };
        if let Some(path) = &g.clock_path {
            let _ = clock.write_to_file(path);
        }
    }

    pub fn seed_legacy_delivery(
        &self,
        event_id: &str,
        delivery_id: &str,
        status: DeliveryStatus,
    ) -> Result<(), EventManagerError> {
        self.sync_clock();
        let mut g = self.inner.lock().expect("capsule lock");
        let payload = json!({
            "event_id": event_id,
            "delivery_id": delivery_id,
            "status": status,
        });
        let _: Value = Self::rpc_result(&mut g, "seed_legacy_delivery", payload)?;
        Ok(())
    }

    pub fn count_legacy_for_event(&self, event_id: &str) -> Result<usize, EventManagerError> {
        self.sync_clock();
        let mut g = self.inner.lock().expect("capsule lock");
        let payload = json!({ "event_id": event_id });
        let v: Value = Self::rpc_result(&mut g, "count_legacy_for_event", payload)?;
        v.get("count")
            .and_then(|c| c.as_u64())
            .map(|n| n as usize)
            .ok_or_else(|| EventManagerError::ExternalCapsule("missing count".into()))
    }

    fn spawn_if_needed(inner: &mut ExternalCapsuleInner) -> Result<&mut Child, EventManagerError> {
        if inner.child.is_none() {
            let mut cmd = Command::new(&inner.exe);
            cmd.env("SDDIA_BYPASS_THERMO_TOLL", "1")
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());
            if let Some(path) = &inner.clock_path {
                cmd.env("SDDIA_EM_CLOCK_PATH", path);
            }
            inner.child = Some(cmd.spawn().map_err(|e| {
                EventManagerError::ExternalCapsule(format!("spawn: {e}"))
            })?);
        }
        inner
            .child
            .as_mut()
            .ok_or_else(|| EventManagerError::ExternalCapsule("no child".into()))
    }

    fn rpc(inner: &mut ExternalCapsuleInner, operation: &str, payload: Value) -> Result<Value, EventManagerError> {
        let envelope = json!({
            "operation": operation,
            "payload": payload,
        });
        let child = Self::spawn_if_needed(inner)?;
        let stdin = child
            .stdin
            .as_mut()
            .ok_or_else(|| EventManagerError::ExternalCapsule("stdin closed".into()))?;
        let line = serde_json::to_string(&envelope).map_err(|e| EventManagerError::ExternalCapsule(e.to_string()))?;
        writeln!(stdin, "{line}").map_err(|e| EventManagerError::ExternalCapsule(e.to_string()))?;
        stdin.flush().map_err(|e| EventManagerError::ExternalCapsule(e.to_string()))?;

        let stdout = child
            .stdout
            .as_mut()
            .ok_or_else(|| EventManagerError::ExternalCapsule("stdout closed".into()))?;
        let mut reader = BufReader::new(stdout);
        let mut out_line = String::new();
        reader
            .read_line(&mut out_line)
            .map_err(|e| EventManagerError::ExternalCapsule(e.to_string()))?;
        let v: Value = serde_json::from_str(out_line.trim())
            .map_err(|e| EventManagerError::ExternalCapsule(format!("json: {e}")))?;
        if !v.get("success").and_then(|x| x.as_bool()).unwrap_or(false) {
            let msg = v
                .pointer("/error/message")
                .and_then(|x| x.as_str())
                .unwrap_or("capsule error");
            return Err(EventManagerError::ExternalCapsule(msg.to_string()));
        }
        Ok(v)
    }

    fn rpc_result<T: serde::de::DeserializeOwned>(
        inner: &mut ExternalCapsuleInner,
        operation: &str,
        payload: Value,
    ) -> Result<T, EventManagerError> {
        let v = Self::rpc(inner, operation, payload)?;
        let r = v
            .get("result")
            .ok_or_else(|| EventManagerError::ExternalCapsule("missing result".into()))?;
        serde_json::from_value(r.clone()).map_err(|e| EventManagerError::ExternalCapsule(e.to_string()))
    }
}

impl EventManagerPort for ExternalCapsuleEventAdapter {
    fn publish_ecst(
        &self,
        req: PublishEcstRequest,
    ) -> Result<PublishEcstResult, EventManagerError> {
        self.sync_clock();
        let mut g = self.inner.lock().expect("capsule lock");
        let payload =
            serde_json::to_value(&req).map_err(|e| EventManagerError::ExternalCapsule(e.to_string()))?;
        let v = match Self::rpc(&mut g, "publish_ecst", payload) {
            Ok(v) => v,
            Err(EventManagerError::ExternalCapsule(msg))
                if msg.contains("already exists:") =>
            {
                return Err(EventManagerError::already_exists("event", req.event_id));
            }
            Err(e) => return Err(e),
        };
        let r = v.get("result").ok_or_else(|| EventManagerError::ExternalCapsule("missing result".into()))?;
        let out: PublishEcstResult = serde_json::from_value(r.clone())
            .map_err(|e| EventManagerError::ExternalCapsule(e.to_string()))?;
        Ok(out)
    }

    fn claim_pending(
        &self,
        req: ClaimPendingRequest,
    ) -> Result<ClaimPendingResult, EventManagerError> {
        self.sync_clock();
        let mut g = self.inner.lock().expect("capsule lock");
        let v = Self::rpc(
            &mut g,
            "claim_pending",
            serde_json::to_value(&req).map_err(|e| EventManagerError::ExternalCapsule(e.to_string()))?,
        )?;
        let r = v.get("result").ok_or_else(|| EventManagerError::ExternalCapsule("missing result".into()))?;
        serde_json::from_value(r.clone()).map_err(|e| EventManagerError::ExternalCapsule(e.to_string()))
    }

    fn record_delivery(&self, req: RecordDeliveryRequest) -> Result<(), EventManagerError> {
        self.sync_clock();
        let mut g = self.inner.lock().expect("capsule lock");
        let _ = Self::rpc(
            &mut g,
            "record_delivery",
            serde_json::to_value(&req).map_err(|e| EventManagerError::ExternalCapsule(e.to_string()))?,
        )?;
        Ok(())
    }

    fn move_to_dlq(&self, req: MoveToDlqRequest) -> Result<(), EventManagerError> {
        self.sync_clock();
        let mut g = self.inner.lock().expect("capsule lock");
        let _ = Self::rpc(
            &mut g,
            "move_to_dlq",
            serde_json::to_value(&req).map_err(|e| EventManagerError::ExternalCapsule(e.to_string()))?,
        )?;
        Ok(())
    }

    fn replay_dlq(&self, req: ReplayDlqRequest) -> Result<(), EventManagerError> {
        self.sync_clock();
        let mut g = self.inner.lock().expect("capsule lock");
        let _ = Self::rpc(
            &mut g,
            "replay_dlq",
            serde_json::to_value(&req).map_err(|e| EventManagerError::ExternalCapsule(e.to_string()))?,
        )?;
        Ok(())
    }

    fn append_trace(&self, req: AppendTraceRequest) -> Result<(), EventManagerError> {
        self.sync_clock();
        let mut g = self.inner.lock().expect("capsule lock");
        let _ = Self::rpc(
            &mut g,
            "append_trace",
            serde_json::to_value(&req).map_err(|e| EventManagerError::ExternalCapsule(e.to_string()))?,
        )?;
        Ok(())
    }

    fn handshake_version(
        &self,
        req: HandshakeVersionRequest,
    ) -> Result<HandshakeVersionResult, EventManagerError> {
        self.sync_clock();
        let mut g = self.inner.lock().expect("capsule lock");
        let payload = serde_json::to_value(&req)
            .map_err(|e| EventManagerError::ExternalCapsule(e.to_string()))?;
        Self::rpc_result(&mut g, "handshake_version", payload)
    }

    fn get_event(&self, req: GetEventRequest) -> Result<GetEventResult, EventManagerError> {
        self.sync_clock();
        let mut g = self.inner.lock().expect("capsule lock");
        let payload =
            serde_json::to_value(&req).map_err(|e| EventManagerError::ExternalCapsule(e.to_string()))?;
        Self::rpc_result(&mut g, "get_event", payload)
    }

    fn list_pending(
        &self,
        req: ListPendingRequest,
    ) -> Result<ListPendingResult, EventManagerError> {
        self.sync_clock();
        let mut g = self.inner.lock().expect("capsule lock");
        let payload =
            serde_json::to_value(&req).map_err(|e| EventManagerError::ExternalCapsule(e.to_string()))?;
        Self::rpc_result(&mut g, "list_pending", payload)
    }

    fn list_dlq(&self, req: ListDlqRequest) -> Result<ListDlqResult, EventManagerError> {
        self.sync_clock();
        let mut g = self.inner.lock().expect("capsule lock");
        let payload =
            serde_json::to_value(&req).map_err(|e| EventManagerError::ExternalCapsule(e.to_string()))?;
        Self::rpc_result(&mut g, "list_dlq", payload)
    }

    fn list_traces(&self, req: ListTracesRequest) -> Result<ListTracesResult, EventManagerError> {
        self.sync_clock();
        let mut g = self.inner.lock().expect("capsule lock");
        let payload =
            serde_json::to_value(&req).map_err(|e| EventManagerError::ExternalCapsule(e.to_string()))?;
        Self::rpc_result(&mut g, "list_traces", payload)
    }

    fn list_deliveries(
        &self,
        req: ListDeliveriesRequest,
    ) -> Result<ListDeliveriesResult, EventManagerError> {
        self.sync_clock();
        let mut g = self.inner.lock().expect("capsule lock");
        let payload =
            serde_json::to_value(&req).map_err(|e| EventManagerError::ExternalCapsule(e.to_string()))?;
        Self::rpc_result(&mut g, "list_deliveries", payload)
    }

    fn list_events(
        &self,
        req: ListEventsRequest,
    ) -> Result<ListEventsResult, EventManagerError> {
        self.sync_clock();
        let mut g = self.inner.lock().expect("capsule lock");
        let payload =
            serde_json::to_value(&req).map_err(|e| EventManagerError::ExternalCapsule(e.to_string()))?;
        match Self::rpc_result::<ListEventsResult>(&mut g, "list_events", payload) {
            Ok(v) => Ok(v),
            Err(EventManagerError::ExternalCapsule(msg))
                if msg.contains("estado de cola") || msg.contains("familia URI") =>
            {
                Err(EventManagerError::InvalidRequest(msg))
            }
            Err(e) => Err(e),
        }
    }

    fn list_terminal_events(
        &self,
        req: ListTerminalEventsRequest,
    ) -> Result<ListEventsResult, EventManagerError> {
        self.sync_clock();
        let mut g = self.inner.lock().expect("capsule lock");
        let payload =
            serde_json::to_value(&req).map_err(|e| EventManagerError::ExternalCapsule(e.to_string()))?;
        Self::rpc_result(&mut g, "list_terminal_events", payload)
    }

    fn purge_event(&self, req: PurgeEventRequest) -> Result<(), EventManagerError> {
        self.sync_clock();
        let mut g = self.inner.lock().expect("capsule lock");
        let payload =
            serde_json::to_value(&req).map_err(|e| EventManagerError::ExternalCapsule(e.to_string()))?;
        let _: Value = Self::rpc_result(&mut g, "purge_event", payload)?;
        Ok(())
    }

    fn seal_dlt(&self, req: SealDltRequest) -> Result<(), EventManagerError> {
        self.sync_clock();
        let mut g = self.inner.lock().expect("capsule lock");
        let payload =
            serde_json::to_value(&req).map_err(|e| EventManagerError::ExternalCapsule(e.to_string()))?;
        let _ = Self::rpc(&mut g, "seal_dlt", payload)?;
        Ok(())
    }

    fn get_dlt_seal(
        &self,
        req: GetDltSealRequest,
    ) -> Result<GetDltSealResult, EventManagerError> {
        self.sync_clock();
        let mut g = self.inner.lock().expect("capsule lock");
        let payload =
            serde_json::to_value(&req).map_err(|e| EventManagerError::ExternalCapsule(e.to_string()))?;
        Self::rpc_result(&mut g, "get_dlt_seal", payload)
    }

    fn sweep_expired(
        &self,
        policy: SweepPolicy,
    ) -> Result<SweepExpiredResult, EventManagerError> {
        self.sync_clock();
        let mut g = self.inner.lock().expect("capsule lock");
        let payload = serde_json::to_value(&policy)
            .map_err(|e| EventManagerError::ExternalCapsule(e.to_string()))?;
        Self::rpc_result(&mut g, "sweep_expired", payload)
    }

    fn maintain(&self) -> Result<MaintainResult, EventManagerError> {
        self.sync_clock();
        let mut g = self.inner.lock().expect("capsule lock");
        Self::rpc_result(&mut g, "maintain", json!({}))
    }
}
