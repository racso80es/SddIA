//! Helpers puros AC-1 — fail-closed digest + sello DLT (AUT-198).

use sddia_core::ports::event_manager::{EventManagerError, EventManagerPort, GetDltSealRequest, GetDltSealResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SmokeDigestMode {
    Simulate,
    Physical,
}

/// `success:false` del router es siempre error del smoke (también en lab).
pub fn router_success_to_result(success: bool) -> Result<(), String> {
    if success {
        Ok(())
    } else {
        Err("route-domain-event failed (fail-closed; simulate no traga success:false)".into())
    }
}

/// Valida `transaction_digest` según modo AC-1.
pub fn assert_transaction_digest(
    digest: Option<&str>,
    mode: SmokeDigestMode,
) -> Result<String, String> {
    let d = digest.map(str::trim).unwrap_or("");
    if d.is_empty() {
        return Err(match mode {
            SmokeDigestMode::Simulate => "transaction_digest ausente en modo simulate".into(),
            SmokeDigestMode::Physical => "transaction_digest ausente en modo físico".into(),
        });
    }
    match mode {
        SmokeDigestMode::Simulate => {
            if !d.starts_with("lab-sim-") {
                return Err(format!(
                    "digest simulate debe prefijar lab-sim-: {d}"
                ));
            }
        }
        SmokeDigestMode::Physical => {
            if d.starts_with("lab-sim-") {
                return Err(format!("digest simulado en modo físico: {d}"));
            }
        }
    }
    Ok(d.to_string())
}

/// Exige sello DLT presente con digest no vacío; coherencia con digest de ruta si ambos hay.
pub fn assert_dlt_seal_present(
    seal: Result<GetDltSealResult, EventManagerError>,
    route_digest: Option<&str>,
    mode: SmokeDigestMode,
) -> Result<GetDltSealResult, String> {
    let seal = seal.map_err(|e| format!("get_dlt_seal: {e}"))?;
    let digest = seal.digest.trim();
    if digest.is_empty() {
        return Err("dlt_seal.digest vacío".into());
    }
    if matches!(mode, SmokeDigestMode::Physical) && digest.starts_with("lab-sim-") {
        return Err(format!("dlt_seal.digest lab-sim en modo físico: {digest}"));
    }
    if let Some(rd) = route_digest.map(str::trim).filter(|s| !s.is_empty()) {
        if digest != rd {
            return Err(format!(
                "dlt_seal.digest={digest} != transaction_digest={rd}"
            ));
        }
    }
    let tx = seal.tx_hash.trim();
    if tx.is_empty() {
        // persist_external_dlt_seal usa tx_hash == digest; vacío = fallo.
        return Err("dlt_seal.tx_hash vacío".into());
    }
    Ok(seal)
}

/// Consulta el port y aplica `assert_dlt_seal_present`.
pub fn require_dlt_seal<
    P: EventManagerPort + ?Sized,
>(
    port: &P,
    event_id: &str,
    route_digest: Option<&str>,
    mode: SmokeDigestMode,
) -> Result<GetDltSealResult, String> {
    let seal = port.get_dlt_seal(GetDltSealRequest {
        event_id: event_id.to_string(),
    });
    assert_dlt_seal_present(seal, route_digest, mode)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sddia_core::ports::event_manager::{
        InMemoryEventManagerMock, SealDltRequest,
    };

    #[test]
    fn ac1c_simulate_lab_does_not_swallow_router_failure() {
        assert!(router_success_to_result(false).is_err());
        assert!(router_success_to_result(true).is_ok());
    }

    #[test]
    fn ac1a_simulate_digest_empty_or_non_lab_fails() {
        assert!(assert_transaction_digest(None, SmokeDigestMode::Simulate).is_err());
        assert!(assert_transaction_digest(Some(""), SmokeDigestMode::Simulate).is_err());
        assert!(assert_transaction_digest(Some("real-digest"), SmokeDigestMode::Simulate).is_err());
        assert_eq!(
            assert_transaction_digest(Some("lab-sim-abc"), SmokeDigestMode::Simulate).unwrap(),
            "lab-sim-abc"
        );
    }

    #[test]
    fn ac1a_physical_rejects_lab_sim_prefix() {
        assert!(assert_transaction_digest(Some("lab-sim-x"), SmokeDigestMode::Physical).is_err());
        assert_eq!(
            assert_transaction_digest(Some("0xdead"), SmokeDigestMode::Physical).unwrap(),
            "0xdead"
        );
    }

    #[test]
    fn ac1b_get_dlt_seal_not_found_fails() {
        let mock = InMemoryEventManagerMock::new();
        let err = require_dlt_seal(
            &mock,
            "evt-missing",
            Some("lab-sim-abc"),
            SmokeDigestMode::Simulate,
        )
        .unwrap_err();
        assert!(err.contains("get_dlt_seal"), "{err}");
    }

    #[test]
    fn ac1b_seal_ok_when_digest_matches() {
        let mock = InMemoryEventManagerMock::new();
        mock.seal_dlt(SealDltRequest {
            event_id: "evt-1".into(),
            tx_hash: "lab-sim-abc".into(),
            digest: "lab-sim-abc".into(),
            scope: "external_public_interest".into(),
        })
        .unwrap();
        let seal = require_dlt_seal(
            &mock,
            "evt-1",
            Some("lab-sim-abc"),
            SmokeDigestMode::Simulate,
        )
        .unwrap();
        assert_eq!(seal.digest, "lab-sim-abc");
    }

    #[test]
    fn empty_seal_digest_fails() {
        let mock = InMemoryEventManagerMock::new();
        mock.seal_dlt(SealDltRequest {
            event_id: "evt-2".into(),
            tx_hash: "x".into(),
            digest: "  ".into(),
            scope: "external_public_interest".into(),
        })
        .unwrap();
        assert!(require_dlt_seal(
            &mock,
            "evt-2",
            None,
            SmokeDigestMode::Simulate,
        )
        .is_err());
    }
}
