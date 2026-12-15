//! Composition local: mock por hilo en lab; productivo scoped vía host (MAN-38).

use std::cell::RefCell;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::Value;
use sddia_core::ports::event_manager::{
    append_progress_monotonic, load_dispatched_event,
    publish_ecst as publish_ecst_on_port,
    record_delivery_ack as record_delivery_ack_on_port,
    record_delivery_nack as record_delivery_nack_on_port,
    record_delivery_processing as record_delivery_processing_on_port, record_ecst as record_ecst_on_port,
    EventManagerPort, GetDltSealRequest, GetDltSealResult, ListDlqRequest, ListEventsRequest,
    ListPendingRequest, SealDltRequest, VerifyInlineEcstRequest, PublishSeal,
};
pub use sddia_event_manager_host::with_productive_port;
use sddia_event_manager_host::{
    productive_store_present, resolve_productive_port,
};

/// Ruta de directorio (no fichero `.redb`).
pub fn is_filesystem_rel(raw: &str) -> bool {
    let s = raw.trim();
    !s.is_empty()
        && !s.ends_with(".redb")
        && (s.contains('/') || s.contains('\\') || s.starts_with('.'))
}

thread_local! {
    static PORT: RefCell<Option<Arc<dyn EventManagerPort>>> = const { RefCell::new(None) };
    static PORT_REPO: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
}

/// ¿Existe el store productivo en la ruta resuelta por el host?
pub fn store_present(repo: &Path) -> bool {
    productive_store_present(repo)
}

/// Mock / DI de test: persiste en thread-local sin abrir Redb.
/// En unitarios preferir [`EventManagerTestHarness`] (MAN-37); este API queda para labs ad hoc.
pub fn install_port(port: Arc<dyn EventManagerPort>) {
    PORT.with(|slot| *slot.borrow_mut() = Some(port));
    PORT_REPO.with(|slot| *slot.borrow_mut() = None);
}

pub fn clear_port() {
    PORT.with(|slot| *slot.borrow_mut() = None);
    PORT_REPO.with(|slot| *slot.borrow_mut() = None);
}

fn test_mock_installed() -> bool {
    PORT.with(|slot| slot.borrow().is_some())
        && PORT_REPO.with(|slot| slot.borrow().is_none())
}

/// Laboratorio: `InMemoryEventManagerMock` activo en el hilo (sin depender de env global).
#[cfg(test)]
pub fn mock_port_active() -> bool {
    test_mock_installed()
}

/// No instala puerto productivo (MAN-38). Compat: no-op.
pub fn install_productive_port(_repo: &Path) -> Result<(), String> {
    Ok(())
}

/// Deprecado: composición lazy por operación EDA (MAN-38).
pub fn bootstrap_composition_root(_repo: &Path) -> Result<(), String> {
    Ok(())
}

/// Puente apertura acotada (p. ej. sonda de topología) sin cache productivo.
pub fn probe_productive_handshake(repo: &Path) -> Result<(), String> {
    with_productive_port(repo, "probe_handshake", |port| {
        let hs = port
            .handshake_version(sddia_core::ports::event_manager::HandshakeVersionRequest {
                requested_range: sddia_core::ports::event_manager::REQUIRED_CONTRACT_RANGE.into(),
            })
            .map_err(|e| e.to_string())?;
        if hs.compatible {
            Ok(())
        } else {
            Err("EventManagerPort incompatible".into())
        }
    })
}

/// Ejecuta `f` contra mock de test o apertura productiva scoped.
pub fn with_event_port<R>(
    repo: &Path,
    op_label: &'static str,
    f: impl FnOnce(&dyn EventManagerPort) -> Result<R, String>,
) -> Result<R, String> {
    with_port(repo, op_label, f)
}

fn with_port<R>(
    repo: &Path,
    op_label: &'static str,
    f: impl FnOnce(&dyn EventManagerPort) -> Result<R, String>,
) -> Result<R, String> {
    if PORT_REPO.with(|slot| slot.borrow().is_some()) {
        clear_port();
    }
    if test_mock_installed() {
        return PORT.with(|slot| {
            let port = slot
                .borrow()
                .clone()
                .ok_or_else(|| "EventManagerPort mock no instalado".to_string())?;
            f(port.as_ref())
        });
    }
    with_productive_port(repo, op_label, f)
}

/// Publicación productiva vía `EventManagerPort`.
pub fn publish_ecst(repo: &Path, family: &str, event: &Value) -> Result<PublishSeal, String> {
    with_port(repo, "publish_ecst", |port| publish_ecst_on_port(port, repo, family, event))
}

pub fn record_ecst(repo: &Path, family: &str, event: &Value) -> Result<(), String> {
    with_port(repo, "record_ecst", |port| record_ecst_on_port(port, repo, family, event))
}

pub fn load_dispatched(
    repo: &Path,
    event_id: &str,
    logical: &Path,
) -> Result<Option<Value>, String> {
    with_port(repo, "load_dispatched", |port| {
        load_dispatched_event(port, event_id, logical)
    })
}

pub fn append_progress(repo: &Path, correlation_id: &str, frame: &Value) -> Result<u64, String> {
    with_port(repo, "append_progress", |port| {
        append_progress_monotonic(port, correlation_id, frame)
    })
}

pub fn load_domain_ecsts(repo: &Path, limit: u32) -> Result<Vec<Value>, String> {
    let out = with_port(repo, "load_domain_ecsts", |port| {
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        let listed = port
            .list_events(ListEventsRequest {
                family: None,
                event_type: None,
                state: None,
                limit: Some(limit),
                cursor: None,
            })
            .map_err(|e| e.to_string())?;
        for e in listed.events {
            let id = e
                .ecst
                .get("event_id")
                .and_then(|v| v.as_str())
                .unwrap_or(e.event_id.as_str())
                .to_string();
            if seen.insert(id) {
                out.push(e.ecst);
            }
        }
        Ok(out)
    })?;
    Ok(out.into_iter().take(limit as usize).collect())
}

pub fn record_delivery_ack(repo: &Path, event_id: &str, subscriber_id: &str) -> Result<(), String> {
    with_port(repo, "record_delivery_ack", |port| {
        record_delivery_ack_on_port(port, event_id, subscriber_id)
    })
}

pub fn record_delivery_nack(repo: &Path, event_id: &str, subscriber_id: &str) -> Result<(), String> {
    with_port(repo, "record_delivery_nack", |port| {
        record_delivery_nack_on_port(port, event_id, subscriber_id)
    })
}

pub fn record_delivery_processing(
    repo: &Path,
    event_id: &str,
    subscriber_id: &str,
) -> Result<(), String> {
    with_port(repo, "record_delivery_processing", |port| {
        record_delivery_processing_on_port(port, event_id, subscriber_id)
    })
}

pub fn delivery_terminal_for_subscriber(
    repo: &Path,
    event_id: &str,
    subscriber_id: &str,
) -> bool {
    use sddia_core::ports::event_manager::{DeliveryStatus, ListDeliveriesRequest};
    with_port(repo, "delivery_terminal_for_subscriber", |port| {
        let rows = port
            .list_deliveries(ListDeliveriesRequest {
                event_id: Some(event_id.to_string()),
                subscriber_id: Some(subscriber_id.to_string()),
                status: None,
                limit: Some(100),
                cursor: None,
            })
            .map_err(|e| e.to_string())?;
        Ok(rows
            .deliveries
            .iter()
            .any(|d| matches!(d.status, DeliveryStatus::Ack | DeliveryStatus::Nack)))
    })
    .unwrap_or(false)
}

pub fn move_to_dlq(repo: &Path, event_id: &str, reason: &str) -> Result<(), String> {
    with_port(repo, "move_to_dlq", |port| {
        port.move_to_dlq(sddia_core::ports::event_manager::MoveToDlqRequest {
            event_id: event_id.to_string(),
            reason: reason.to_string(),
        })
        .map_err(|e| e.to_string())
    })
}

pub fn purge_event(repo: &Path, event_id: &str) -> Result<(), String> {
    with_port(repo, "purge_event", |port| {
        port.purge_event(sddia_core::ports::event_manager::PurgeEventRequest {
            event_id: event_id.to_string(),
        })
        .map_err(|e| e.to_string())
    })
}

pub fn verify_inline_ecst(repo: &Path, event_id: &str, ecst: &Value) -> Result<(), String> {
    with_port(repo, "verify_inline_ecst", |port| {
        port.verify_inline_ecst(VerifyInlineEcstRequest {
            event_id: event_id.to_string(),
            ecst: ecst.clone(),
        })
        .map_err(|e| e.to_string())
    })
}

pub fn seal_dlt(
    repo: &Path,
    event_id: &str,
    tx_hash: &str,
    digest: &str,
    scope: &str,
) -> Result<(), String> {
    with_port(repo, "seal_dlt", |port| {
        port.seal_dlt(SealDltRequest {
            event_id: event_id.to_string(),
            tx_hash: tx_hash.to_string(),
            digest: digest.to_string(),
            scope: scope.to_string(),
        })
        .map_err(|e| e.to_string())
    })
}

pub fn get_dlt_seal(repo: &Path, event_id: &str) -> Result<GetDltSealResult, String> {
    with_port(repo, "get_dlt_seal", |port| {
        port.get_dlt_seal(GetDltSealRequest {
            event_id: event_id.to_string(),
        })
        .map_err(|e| e.to_string())
    })
}

pub fn list_dlq_event_ids(repo: &Path, limit: u32) -> Result<Vec<String>, String> {
    with_port(repo, "list_dlq", |port| {
        port.list_dlq(ListDlqRequest {
            limit: Some(limit),
        })
        .map(|r| r.events.into_iter().map(|e| e.event_id).collect())
        .map_err(|e| e.to_string())
    })
}

/// Solo vivos `pending` (AUT-218 — no reconstrucción `processed`).
pub fn list_pending_ecsts_live(repo: &Path, limit: u32) -> Result<Vec<Value>, String> {
    with_port(repo, "list_pending_live", |port| {
        port.list_pending(ListPendingRequest {
            limit: Some(limit),
        })
        .map(|r| r.events.into_iter().map(|e| e.ecst).collect())
        .map_err(|e| e.to_string())
    })
}

/// Solo vivos `dlq` (AUT-218).
pub fn list_dlq_ecsts_live(repo: &Path, limit: u32) -> Result<Vec<Value>, String> {
    with_port(repo, "list_dlq_live", |port| {
        port.list_dlq(ListDlqRequest {
            limit: Some(limit),
        })
        .map(|r| r.events.into_iter().map(|e| e.ecst).collect())
        .map_err(|e| e.to_string())
    })
}

/// Solo tests / ventanas breves; preferir operaciones scoped en productivo.
pub fn port_arc(repo: &Path) -> Result<Arc<dyn EventManagerPort>, String> {
    if test_mock_installed() {
        return PORT.with(|slot| {
            slot.borrow()
                .clone()
                .ok_or_else(|| "EventManagerPort mock no instalado".to_string())
        });
    }
    resolve_productive_port(repo)
}

/// Harness RAII canónico para unitarios EDA (MAN-37 / L-HARNESS).
/// Preferir sobre `install_port` ad hoc; `Drop` restaura TLS.
#[cfg(test)]
pub mod test_harness {
    use super::*;
    use super::test_lab::ParallelLabGuard;
    use sddia_core::ports::event_manager::{
        ClaimPendingRequest, DeliveryStatus, EventManagerError, FaultInjection,
        InMemoryEventManagerMock, RecordDeliveryRequest, publish_request_domain,
    };

    /// RAII: instala `InMemoryEventManagerMock` como `EventManagerPort`; restaura en `Drop`.
    ///
    /// Adquiere `ParallelLabGuard` solo para serializar TLS — **no** fija StoreMode FS/Redb.
    /// Guía: `EventManagerTestHarness::with_faults(FaultInjection { fail_write: true, ..Default::default() })`.
    pub struct EventManagerTestHarness {
        mock: Arc<InMemoryEventManagerMock>,
        _lab: ParallelLabGuard,
    }

    impl Default for EventManagerTestHarness {
        fn default() -> Self {
            Self::new()
        }
    }

    impl EventManagerTestHarness {
        pub fn new() -> Self {
            let _lab = ParallelLabGuard::acquire();
            let mock = Arc::new(InMemoryEventManagerMock::new());
            install_port(mock.clone());
            Self { mock, _lab }
        }

        pub fn with_faults(faults: FaultInjection) -> Self {
            let _lab = ParallelLabGuard::acquire();
            let mock = Arc::new(InMemoryEventManagerMock::with_faults(faults));
            install_port(mock.clone());
            Self { mock, _lab }
        }

        pub fn mock(&self) -> Arc<InMemoryEventManagerMock> {
            self.mock.clone()
        }

        pub fn port(&self) -> Arc<dyn EventManagerPort> {
            self.mock.clone()
        }

        pub fn set_faults(&self, faults: FaultInjection) {
            self.mock.set_faults(faults);
        }
    }

    impl Drop for EventManagerTestHarness {
        fn drop(&mut self) {
            clear_port();
        }
    }

    #[test]
    fn harness_fail_write_is_deterministic() {
        let h = EventManagerTestHarness::with_faults(FaultInjection {
            fail_write: true,
            ..Default::default()
        });
        let err = h
            .mock()
            .publish_ecst(publish_request_domain(
                "evt-fail-write",
                serde_json::json!({"k": 1}),
                None,
            ))
            .expect_err("fail_write");
        assert!(matches!(
            err,
            EventManagerError::InjectedFault(ref s) if s == "fail_write"
        ));
    }

    #[test]
    fn harness_steal_lease_returns_event_to_pending() {
        let h = EventManagerTestHarness::new();
        let id = "evt-steal".to_string();
        h.mock()
            .publish_ecst(publish_request_domain(
                id.clone(),
                serde_json::json!({"k": 1}),
                None,
            ))
            .expect("publish");
        let first = h
            .mock()
            .claim_pending(ClaimPendingRequest {
                lease_owner: "owner-a".into(),
                limit: 1,
                lease_ttl_ms: Some(60_000),
            })
            .expect("claim a");
        assert_eq!(first.events.len(), 1);
        assert_eq!(first.events[0].event_id, id);

        h.set_faults(FaultInjection {
            steal_lease: true,
            ..Default::default()
        });
        let second = h
            .mock()
            .claim_pending(ClaimPendingRequest {
                lease_owner: "owner-b".into(),
                limit: 1,
                lease_ttl_ms: Some(60_000),
            })
            .expect("claim b after steal");
        assert_eq!(second.events.len(), 1);
        assert_eq!(second.events[0].event_id, id);
        assert_eq!(second.events[0].lease_owner, "owner-b");
    }

    #[test]
    fn harness_duplicate_ack_noop_is_idempotent() {
        let h = EventManagerTestHarness::with_faults(FaultInjection {
            duplicate_ack_noop: true,
            ..Default::default()
        });
        let id = "evt-dup-ack".to_string();
        h.mock()
            .publish_ecst(publish_request_domain(
                id.clone(),
                serde_json::json!({"k": 1}),
                None,
            ))
            .expect("publish");
        h.mock()
            .claim_pending(ClaimPendingRequest {
                lease_owner: "owner-a".into(),
                limit: 1,
                lease_ttl_ms: Some(60_000),
            })
            .expect("claim");
        let delivery_id = format!("del-{id}");
        h.mock()
            .record_delivery(RecordDeliveryRequest {
                event_id: id.clone(),
                delivery_id: delivery_id.clone(),
                status: DeliveryStatus::Ack,
                subscriber_id: None,
                attempt: Some(1),
            })
            .expect("ack1");
        h.mock()
            .record_delivery(RecordDeliveryRequest {
                event_id: id,
                delivery_id,
                status: DeliveryStatus::Ack,
                subscriber_id: None,
                attempt: Some(1),
            })
            .expect("ack2 noop");
    }
}

#[cfg(test)]
pub use test_harness::EventManagerTestHarness;

#[cfg(test)]
mod scoped_tests {
    use super::*;

    #[test]
    fn productive_not_left_in_thread_local_after_op() {
        let dir = tempfile::tempdir().expect("tempdir");
        let repo = dir.path();
        with_port(repo, "unit_ca6", |port| {
            let _ = port.handshake_version(sddia_core::ports::event_manager::HandshakeVersionRequest {
                requested_range: sddia_core::ports::event_manager::REQUIRED_CONTRACT_RANGE.into(),
            });
            Ok(())
        })
        .expect("op");
        assert!(!test_mock_installed());
        PORT.with(|slot| assert!(slot.borrow().is_none()));
    }

    #[test]
    fn mock_stays_installed_across_ops() {
        // MAN-37: harness sustituye install_port/clear_port ad hoc (L-HARNESS).
        let _h = EventManagerTestHarness::new();
        assert!(test_mock_installed());
        with_port(Path::new("."), "mock_op", |port| {
            let hs = port
                .handshake_version(sddia_core::ports::event_manager::HandshakeVersionRequest {
                    requested_range: sddia_core::ports::event_manager::REQUIRED_CONTRACT_RANGE.into(),
                })
                .map_err(|e| e.to_string())?;
            assert!(hs.compatible);
            Ok(())
        })
        .expect("mock op");
    }
}

/// Laboratorio EDA: mutex global + modo store para tests paralelos estables.
/// Residuo lab (MAN-37): solo helpers **integration**; unitarios → [`EventManagerTestHarness`].
#[cfg(test)]
pub mod test_lab {
    use std::path::Path;
    use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
    use sddia_core::ports::event_manager::{GetEventRequest, InMemoryEventManagerMock};
    use serde_json::Value;

    static PARALLEL_LAB: OnceLock<Mutex<()>> = OnceLock::new();

    /// Serializa tests que mutan env lab, `EventManagerPort` o `override_store_mode`.
    pub fn parallel_lab_mutex() -> MutexGuard<'static, ()> {
        PARALLEL_LAB
            .get_or_init(|| Mutex::new(()))
            .lock()
            .unwrap_or_else(|e| e.into_inner())
    }

    /// RAII: mutex + `clear_port` + restablecer modo store al soltar.
    pub struct ParallelLabGuard {
        _lock: MutexGuard<'static, ()>,
    }

    impl ParallelLabGuard {
        pub fn acquire() -> Self {
            let lock = parallel_lab_mutex();
            super::clear_port();
            Self { _lock: lock }
        }
    }

    impl Drop for ParallelLabGuard {
        fn drop(&mut self) {
            super::clear_port();
        }
    }

    pub fn with_parallel_isolated<F: FnOnce()>(f: F) {
        let _g = ParallelLabGuard::acquire();
        f();
    }

    pub struct FilesystemEdaGuard {
        _scope: ParallelLabGuard,
    }

    /// Mutex global + mock `EventManagerPort` (sin `StoreMode::Filesystem`).
    pub fn filesystem_eda() -> FilesystemEdaGuard {
        let scope = ParallelLabGuard::acquire();
        let mock = Arc::new(InMemoryEventManagerMock::new());
        super::install_port(mock);
        FilesystemEdaGuard { _scope: scope }
    }

    pub fn ecst_for_event_id(repo: &Path, event_id: &str) -> Value {
        super::with_event_port(repo, "lab_get_ecst", |port| {
            port.get_event(GetEventRequest {
                event_id: event_id.to_string(),
            })
            .map(|r| r.ecst)
            .map_err(|e| e.to_string())
        })
        .expect("ecst_for_event_id")
    }

    pub fn event_exists(repo: &Path, event_id: &str) -> bool {
        super::with_event_port(repo, "lab_has_event", |port| {
            port.get_event(GetEventRequest {
                event_id: event_id.to_string(),
            })
            .map(|_| true)
            .map_err(|e| e.to_string())
        })
        .unwrap_or(false)
    }

    pub fn list_pending_ecsts(repo: &Path, limit: u32) -> Vec<Value> {
        use sddia_core::ports::event_manager::ListPendingRequest;
        super::with_event_port(repo, "lab_list_pending", |port| {
            port.list_pending(ListPendingRequest {
                limit: Some(limit),
            })
            .map(|r| r.events.into_iter().map(|e| e.ecst).collect())
            .map_err(|e| e.to_string())
        })
        .expect("list_pending_ecsts")
    }

    pub fn pending_count(repo: &Path) -> usize {
        list_pending_ecsts(repo, 10_000).len()
    }

    pub fn find_pending_by_event_type(repo: &Path, event_type: &str) -> Option<Value> {
        list_pending_ecsts(repo, 10_000).into_iter().find(|ecst| {
            ecst.get("event_type").and_then(|v| v.as_str()) == Some(event_type)
        })
    }

    pub fn domain_event_types(repo: &Path, limit: u32) -> Vec<String> {
        super::load_domain_ecsts(repo, limit)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|e| {
                e.get("event_type")
                    .and_then(|v| v.as_str())
                    .map(str::to_string)
            })
            .collect()
    }

    pub fn list_ecsts_by_event_type(repo: &Path, event_type: &str) -> Vec<Value> {
        use sddia_core::ports::event_manager::ListEventsRequest;
        super::with_event_port(repo, "lab_list_events_by_type", |port| {
            port.list_events(ListEventsRequest {
                family: None,
                event_type: Some(event_type.to_string()),
                state: None,
                limit: Some(10_000),
                cursor: None,
            })
            .map(|r| r.events.into_iter().map(|e| e.ecst).collect())
            .map_err(|e| e.to_string())
        })
        .unwrap_or_default()
    }

    /// Publica ECST de dominio en el mock (ruta lógica `.events/domain/{id}.json` sin JSON físico).
    pub fn seed_domain_ecst(
        repo: &Path,
        event_id: &str,
        event_type: &str,
        payload: Value,
    ) -> Result<String, String> {
        let mut event = serde_json::json!({
            "event_id": event_id,
            "event_type": event_type,
            "event_family": "domain",
            "payload": payload,
        });
        sddia_eda_catalog::stamp_published_event(repo, &mut event)?;
        super::record_ecst(repo, "domain", &event)?;
        Ok(format!(".events/domain/{event_id}.json"))
    }

    pub struct RedbEdaGuard {
        _scope: ParallelLabGuard,
    }

  /// Instala `RedbEventAdapter` en la ruta resuelta por el host para el repo de lab.
    pub fn redb_eda_for(repo: &Path) -> RedbEdaGuard {
        let scope = ParallelLabGuard::acquire();
        super::clear_port();
        if let Ok(port) = sddia_event_manager_host::open_lab_redb_port(repo) {
            super::install_port(port);
        }
        RedbEdaGuard { _scope: scope }
    }

    /// Mutex global para tests Redb; el caller debe invocar [`redb_eda_for`] con el repo temporal.
    pub fn redb_eda() -> RedbEdaGuard {
        RedbEdaGuard {
            _scope: ParallelLabGuard::acquire(),
        }
    }

    pub fn fs_lab_tempdir() -> (FilesystemEdaGuard, tempfile::TempDir) {
        (filesystem_eda(), tempfile::tempdir().expect("tempdir"))
    }

    /// Repo temporal con `SddIA/` enlazado al árbol real (solo lectura vía symlink).
    pub struct IsolatedRepoLab {
        pub _dir: tempfile::TempDir,
        pub root: std::path::PathBuf,
    }

    pub fn isolated_repo_with_sddia_symlink() -> IsolatedRepoLab {
        use crate::core::repo::find_repo_root;
        use std::fs;
        let real = find_repo_root().expect("repo root");
        let dir = tempfile::TempDir::new().expect("tempdir");
        let root = dir.path().to_path_buf();
        #[cfg(unix)]
        std::os::unix::fs::symlink(real.join("SddIA"), root.join("SddIA")).expect("symlink SddIA");
        #[cfg(not(unix))]
        compile_error!("isolated_repo_with_sddia_symlink requiere unix");
        fs::create_dir_all(root.join(".SddIA")).ok();
        IsolatedRepoLab { _dir: dir, root }
    }

    fn restore_env_var(key: &str, prev: Option<String>) {
        match prev {
            Some(v) => std::env::set_var(key, v),
            None => std::env::remove_var(key),
        }
    }

    /// RAII genérico: snapshot + set/remove de una env var; restaura en `Drop`.
    pub struct EnvVarGuard {
        key: &'static str,
        prev: Option<String>,
    }

    impl EnvVarGuard {
        pub fn set(key: &'static str, value: &str) -> Self {
            let prev = std::env::var(key).ok();
            std::env::set_var(key, value);
            Self { key, prev }
        }

        pub fn remove(key: &'static str) -> Self {
            let prev = std::env::var(key).ok();
            std::env::remove_var(key);
            Self { key, prev }
        }
    }

    impl Drop for EnvVarGuard {
        fn drop(&mut self) {
            restore_env_var(self.key, self.prev.take());
        }
    }

    fn skip_git_process_lock() -> &'static std::sync::Mutex<()> {
        static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        &LOCK
    }

    /// RAII + lock de proceso: serializa `SDDIA_LAB_SKIP_GIT` y restaura el valor previo en `Drop`.
    pub struct LabSkipGitEnvGuard {
        _lock: std::sync::MutexGuard<'static, ()>,
        prev: Option<String>,
    }

    impl LabSkipGitEnvGuard {
        fn acquire() -> Self {
            let lock = skip_git_process_lock()
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            let prev = std::env::var("SDDIA_LAB_SKIP_GIT").ok();
            Self { _lock: lock, prev }
        }

        pub fn set(value: &str) -> Self {
            let guard = Self::acquire();
            std::env::set_var("SDDIA_LAB_SKIP_GIT", value);
            guard
        }

        pub fn clear() -> Self {
            let guard = Self::acquire();
            std::env::remove_var("SDDIA_LAB_SKIP_GIT");
            guard
        }
    }

    impl Drop for LabSkipGitEnvGuard {
        fn drop(&mut self) {
            restore_env_var("SDDIA_LAB_SKIP_GIT", self.prev.take());
        }
    }

    /// RAII: restaura env lab compartido (incl. `SDDIA_REPO_ROOT`). Combinar con [`ParallelLabGuard`].
    pub struct LabOutboundEnvGuard {
        prev_out: Option<String>,
        prev_reset: Option<String>,
        prev_repo: Option<String>,
        prev_token: Option<String>,
        prev_sim_iota: Option<String>,
    }

    impl LabOutboundEnvGuard {
        pub fn enter(repo_root: Option<&Path>) -> Self {
            let prev_out = std::env::var("SDDIA_LAB_MOCK_OUTBOUND").ok();
            let prev_reset = std::env::var("SDDIA_LAB_RESET_STORE").ok();
            let prev_repo = std::env::var("SDDIA_REPO_ROOT").ok();
            let prev_token = std::env::var("LINEAR_API_TOKEN").ok();
            let prev_sim_iota = std::env::var("SDDIA_LAB_SIMULATE_IOTA").ok();
            std::env::set_var("SDDIA_LAB_MOCK_OUTBOUND", "1");
            if let Some(r) = repo_root {
                std::env::set_var("SDDIA_REPO_ROOT", r.to_string_lossy().as_ref());
            }
            Self {
                prev_out,
                prev_reset,
                prev_repo,
                prev_token,
                prev_sim_iota,
            }
        }
    }

    impl Drop for LabOutboundEnvGuard {
        fn drop(&mut self) {
            restore_env_var("LINEAR_API_TOKEN", self.prev_token.take());
            restore_env_var("SDDIA_LAB_SIMULATE_IOTA", self.prev_sim_iota.take());
            restore_env_var("SDDIA_LAB_RESET_STORE", self.prev_reset.take());
            restore_env_var("SDDIA_LAB_MOCK_OUTBOUND", self.prev_out.take());
            restore_env_var("SDDIA_REPO_ROOT", self.prev_repo.take());
        }
    }
}
