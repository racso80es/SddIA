//! Suite contractual sin I/O.

use std::str::FromStr;

use super::contract::{
    apply_max_tokens, effective_status, DeleteAtomRequest,
    GetAtomRequest, HandshakeVersionRequest, MemoryAtom, QueryAtomsRequest, QueryBudget,
    REQUIRED_CONTRACT_RANGE, STATUS_SUPERSEDED, TrustTier, UpsertAtomRequest, CONTRACT_VERSION,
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
        atom_id: None,
        domain: None,
        collection: None,
        status: None,
        superseded_by: None,
    }
}

pub fn run_cognitive_memory_contract_suite(port: &dyn CognitiveMemoryPort) {
    let hs = port
        .handshake_version(HandshakeVersionRequest {
            requested_range: REQUIRED_CONTRACT_RANGE.into(),
        })
        .expect("handshake");
    assert!(hs.compatible);
    assert_eq!(hs.contract_version, CONTRACT_VERSION);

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
                top_k: None,
                max_tokens: None,
                domain: None,
                collection: None,
                status: None,
            },
            query_text: None,
            query_embedding: None,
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
                top_k: None,
                max_tokens: None,
                domain: None,
                collection: None,
                status: None,
            },
            query_text: None,
            query_embedding: None,
        })
        .expect("query filtered");
    assert_eq!(qr2.atoms.len(), 1);
    assert_eq!(qr2.atoms[0].trust_tier, TrustTier::UserVerified);

    let mut a1 = atom("lineage-a", "lg-ns", TrustTier::CoreSovereign);
    a1.atom_id = Some("logical-1".into());
    a1.domain = Some("dom-a".into());
    a1.payload = serde_json::json!({"v": 1});
    port.upsert_atom(UpsertAtomRequest { atom: a1 }).expect("upsert v1");

    let mut a2 = atom("lineage-b", "lg-ns", TrustTier::CoreSovereign);
    a2.atom_id = Some("logical-1".into());
    a2.domain = Some("dom-a".into());
    a2.payload = serde_json::json!({"v": 2});
    let up2 = port.upsert_atom(UpsertAtomRequest { atom: a2 }).expect("upsert v2");
    assert!(up2.previous_id.is_some());
    let prev = port
        .get_atom(GetAtomRequest {
            id: up2.previous_id.clone().unwrap(),
        })
        .expect("prev");
    assert_eq!(effective_status(&prev), STATUS_SUPERSEDED);
    assert_eq!(prev.superseded_by.as_deref(), Some(up2.id.as_str()));

    let mut a3 = atom("lineage-c", "lg-ns", TrustTier::CoreSovereign);
    a3.atom_id = Some("logical-1".into());
    a3.domain = Some("dom-a".into());
    a3.payload = serde_json::json!({"v": 2});
    let up3 = port
        .upsert_atom(UpsertAtomRequest { atom: a3 })
        .expect("idempotent");
    assert!(up3.previous_id.is_none());

    let mut filt = atom("filt-1", "filt-ns", TrustTier::ExternalCapsule);
    filt.domain = Some("d1".into());
    filt.collection = Some("c1".into());
    port.upsert_atom(UpsertAtomRequest { atom: filt }).expect("filt upsert");

    let qr3 = port
        .query_atoms(QueryAtomsRequest {
            budget: QueryBudget {
                max_results: 5,
                max_scan: None,
                namespace: Some("filt-ns".into()),
                trust_tier: Some(TrustTier::ExternalCapsule),
                top_k: Some(1),
                max_tokens: Some(100),
                domain: Some("d1".into()),
                collection: Some("c1".into()),
                status: None,
            },
            query_text: Some("probe".into()),
            query_embedding: None,
        })
        .expect("budget query");
    assert!(!qr3.atoms.is_empty());

    let tok = apply_max_tokens(
        vec![
            MemoryAtom {
                payload: serde_json::json!({"x":"abcdefghij"}),
                ..atom("t1", "tok", TrustTier::CoreSovereign)
            },
            MemoryAtom {
                payload: serde_json::json!({"y":"abcdefghijklmnop"}),
                ..atom("t2", "tok", TrustTier::CoreSovereign)
            },
        ],
        Some(3),
    );
    assert!(tok.len() <= 1);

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