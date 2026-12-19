//! Suite contractual sin I/O.

use std::str::FromStr;

use super::contract::{
    DeleteAtomRequest, GetAtomRequest, HandshakeVersionRequest, MemoryAtom, QueryAtomsRequest,
    QueryBudget, REQUIRED_CONTRACT_RANGE, TrustTier, UpsertAtomRequest,
};
use super::error::CognitiveMemoryError;
use super::port::CognitiveMemoryPort;

fn atom(id: &str, ns: &str, tier: TrustTier) -> MemoryAtom {
    MemoryAtom {
        id: id.into(),
        namespace: ns.into(),
        trust_tier: tier,
        payload: serde_json::json!({}),
        updated_at_unix_s: 0,
    }
}

pub fn run_cognitive_memory_contract_suite(port: &dyn CognitiveMemoryPort) {
    let hs = port
        .handshake_version(HandshakeVersionRequest {
            requested_range: REQUIRED_CONTRACT_RANGE.into(),
        })
        .expect("handshake");
    assert!(hs.compatible);

    match port.handshake_version(HandshakeVersionRequest {
        requested_range: "^9.0.0".into(),
    }) {
        Err(CognitiveMemoryError::ContractVersionMismatch { .. }) => {}
        other => panic!("expected major mismatch handshake, got {other:?}"),
    }

    for tier in [
        TrustTier::CoreSovereign,
        TrustTier::UserVerified,
        TrustTier::ExternalCapsule,
    ] {
        let id = format!("suite-{tier:?}");
        port.upsert_atom(UpsertAtomRequest {
            atom: atom(&id, "suite-ns", tier),
        })
        .expect("upsert");
        let got = port
            .get_atom(GetAtomRequest { id: id.clone() })
            .expect("get");
        assert_eq!(got.namespace, "suite-ns");
        assert_eq!(got.trust_tier, tier);
    }

    assert!(TrustTier::from_str("not_a_tier").is_err());

    for i in 0..5 {
        let id = format!("scan-{i}");
        port.upsert_atom(UpsertAtomRequest {
            atom: atom(&id, "scan-ns", TrustTier::CoreSovereign),
        })
        .expect("upsert scan");
    }

    let qr = port
        .query_atoms(QueryAtomsRequest {
            budget: QueryBudget {
                max_results: 2,
                max_scan: Some(3),
                namespace: Some("scan-ns".into()),
                trust_tier: None,
            },
        })
        .expect("query with max_scan");
    assert!(qr.atoms.len() <= 2);

    let qr2 = port
        .query_atoms(QueryAtomsRequest {
            budget: QueryBudget {
                max_results: 10,
                max_scan: None,
                namespace: Some("suite-ns".into()),
                trust_tier: Some(TrustTier::UserVerified),
            },
        })
        .expect("query filtered");
    assert_eq!(qr2.atoms.len(), 1);
    assert_eq!(qr2.atoms[0].trust_tier, TrustTier::UserVerified);

    port.delete_atom(DeleteAtomRequest {
        id: "suite-CoreSovereign".into(),
    })
    .expect("delete");
    assert!(port
        .get_atom(GetAtomRequest {
            id: "suite-CoreSovereign".into()
        })
        .is_err());
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::memory_mock::InMemoryMemoryMock;

    #[test]
    fn suite_passes_on_memory_mock() {
        let mock = InMemoryMemoryMock::new();
        run_cognitive_memory_contract_suite(&mock);
    }
}