//! Mock in-memory sin I/O.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::Mutex;

use super::contract::{
    Clock, CONTRACT_ID, CONTRACT_VERSION, DeleteAtomRequest, GetAtomRequest, HandshakeVersionRequest,
    HandshakeVersionResult, MemoryAtom, QueryAtomsRequest, QueryAtomsResult, SystemClock,
    UpsertAtomRequest, UpsertAtomResult,
};
use super::error::CognitiveMemoryError;
use super::port::CognitiveMemoryPort;
use super::version_gate::version_gate;

#[derive(Debug, Default, Clone)]
pub struct FaultInjection {
    pub fail_write: bool,
}

#[derive(Debug)]
struct Inner {
    atoms: BTreeMap<String, MemoryAtom>,
    fault: FaultInjection,
}

pub struct InMemoryMemoryMock {
    inner: Mutex<Inner>,
    clock: Arc<dyn Clock>,
}

impl Default for InMemoryMemoryMock {
    fn default() -> Self {
        Self::new()
    }
}

impl InMemoryMemoryMock {
    pub fn new() -> Self {
        Self::with_clock(Arc::new(SystemClock))
    }

    pub fn with_clock(clock: Arc<dyn Clock>) -> Self {
        Self {
            inner: Mutex::new(Inner {
                atoms: BTreeMap::new(),
                fault: FaultInjection::default(),
            }),
            clock,
        }
    }

    pub fn with_fault(fault: FaultInjection) -> Self {
        let mock = Self::new();
        {
            let mut g = mock.inner.lock().expect("mock lock");
            g.fault = fault;
        }
        mock
    }
}

fn matches_filters(atom: &MemoryAtom, budget: &super::contract::QueryBudget) -> bool {
    if let Some(ns) = budget.namespace.as_deref() {
        if atom.namespace != ns {
            return false;
        }
    }
    if let Some(tier) = budget.trust_tier {
        if atom.trust_tier != tier {
            return false;
        }
    }
    true
}

impl CognitiveMemoryPort for InMemoryMemoryMock {
    fn handshake_version(
        &self,
        req: HandshakeVersionRequest,
    ) -> Result<HandshakeVersionResult, CognitiveMemoryError> {
        version_gate(&req.requested_range, CONTRACT_VERSION)?;
        Ok(HandshakeVersionResult {
            contract: CONTRACT_ID.to_string(),
            contract_version: CONTRACT_VERSION.to_string(),
            compatible: true,
        })
    }

    fn upsert_atom(&self, req: UpsertAtomRequest) -> Result<UpsertAtomResult, CognitiveMemoryError> {
        req.atom.validate_shape()?;
        let mut g = self.inner.lock().expect("mock lock");
        if g.fault.fail_write {
            return Err(CognitiveMemoryError::InjectedFault(
                "fail_write enabled".into(),
            ));
        }
        let mut atom = req.atom;
        atom.updated_at_unix_s = self.clock.now_unix_s();
        let id = atom.id.clone();
        g.atoms.insert(id.clone(), atom);
        Ok(UpsertAtomResult { id })
    }

    fn get_atom(&self, req: GetAtomRequest) -> Result<MemoryAtom, CognitiveMemoryError> {
        let g = self.inner.lock().expect("mock lock");
        g.atoms
            .get(&req.id)
            .cloned()
            .ok_or(CognitiveMemoryError::NotFound(req.id))
    }

    fn query_atoms(&self, req: QueryAtomsRequest) -> Result<QueryAtomsResult, CognitiveMemoryError> {
        req.budget.validate()?;
        let g = self.inner.lock().expect("mock lock");
        let mut candidates: Vec<&MemoryAtom> = g
            .atoms
            .values()
            .filter(|a| matches_filters(a, &req.budget))
            .collect();
        candidates.sort_by(|a, b| {
            a.namespace
                .cmp(&b.namespace)
                .then_with(|| a.id.cmp(&b.id))
        });

        let max_results = req.budget.max_results as usize;
        let scan_cap = req.budget.max_scan.map(|n| n as usize);
        let mut atoms = Vec::new();
        for (scanned, atom) in candidates.into_iter().enumerate() {
            if let Some(cap) = scan_cap {
                if scanned >= cap {
                    break;
                }
            }
            if atoms.len() < max_results {
                atoms.push(atom.clone());
            } else {
                break;
            }
        }
        Ok(QueryAtomsResult { atoms })
    }

    fn delete_atom(&self, req: DeleteAtomRequest) -> Result<(), CognitiveMemoryError> {
        let mut g = self.inner.lock().expect("mock lock");
        g.atoms
            .remove(&req.id)
            .map(|_| ())
            .ok_or(CognitiveMemoryError::NotFound(req.id))
    }
}