//! Mock in-memory sin I/O.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::Mutex;

use sddia_core_memory::cognitive::contract::{
    apply_max_tokens, atoms_semantically_equal, effective_status, logical_atom_id, Clock,
    DeleteAtomRequest, GetAtomRequest, HandshakeVersionRequest, HandshakeVersionResult, MemoryAtom,
    QueryAtomsRequest, QueryAtomsResult, STATUS_ACTIVE, STATUS_SUPERSEDED, SystemClock,
    UpsertAtomRequest, UpsertAtomResult, CONTRACT_ID, CONTRACT_VERSION,
};
use sddia_core_memory::cognitive::error::CognitiveMemoryError;
use sddia_core_memory::cognitive::port::CognitiveMemoryPort;
use sddia_core_memory::cognitive::version_gate::version_gate;

#[derive(Debug, Default, Clone)]
pub struct FaultInjection {
    pub fail_write: bool,
}

#[derive(Debug)]
struct Inner {
    atoms: BTreeMap<String, MemoryAtom>,
    fault: FaultInjection,
    rev_seq: u64,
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
                rev_seq: 0,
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
    if effective_status(atom) != budget.effective_status_filter() {
        return false;
    }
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
    if let Some(dom) = budget.domain.as_deref() {
        if atom.domain.as_deref() != Some(dom) {
            return false;
        }
    }
    if let Some(coll) = budget.collection.as_deref() {
        if atom.collection.as_deref() != Some(coll) {
            return false;
        }
    }
    true
}

fn find_active_by_logical(inner: &Inner, logical: &str) -> Option<MemoryAtom> {
    inner
        .atoms
        .values()
        .find(|a| logical_atom_id(a) == logical && effective_status(a) == STATUS_ACTIVE)
        .cloned()
}

fn next_revision_id(inner: &mut Inner, logical: &str) -> String {
    inner.rev_seq = inner.rev_seq.saturating_add(1);
    format!("{logical}#{}", inner.rev_seq)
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

        let mut incoming = req.atom;
        let logical = logical_atom_id(&incoming).to_string();
        if incoming.atom_id.is_none() {
            incoming.atom_id = Some(logical.clone());
        }
        incoming.updated_at_unix_s = self.clock.now_unix_s();
        incoming.status = Some(STATUS_ACTIVE.to_string());
        incoming.superseded_by = None;

        if let Some(active) = find_active_by_logical(&g, &logical) {
            if atoms_semantically_equal(&active, &incoming) {
                return Ok(UpsertAtomResult {
                    id: active.id.clone(),
                    atom_id: active.atom_id.clone(),
                    previous_id: None,
                });
            }
            let mut new_atom = incoming.clone();
            if new_atom.id == active.id {
                new_atom.id = next_revision_id(&mut g, &logical);
            }
            new_atom.status = Some(STATUS_ACTIVE.to_string());
            new_atom.superseded_by = None;

            let new_id = new_atom.id.clone();
            let mut old = active;
            old.status = Some(STATUS_SUPERSEDED.to_string());
            old.superseded_by = Some(new_id.clone());
            let previous_id = old.id.clone();
            g.atoms.insert(previous_id.clone(), old);
            g.atoms.insert(new_id.clone(), new_atom);
            return Ok(UpsertAtomResult {
                id: new_id,
                atom_id: Some(logical),
                previous_id: Some(previous_id),
            });
        }

        if incoming.atom_id.is_none() {
            incoming.atom_id = Some(incoming.id.clone());
        }
        let id = incoming.id.clone();
        let atom_id = incoming.atom_id.clone();
        g.atoms.insert(id.clone(), incoming);
        Ok(UpsertAtomResult {
            id,
            atom_id,
            previous_id: None,
        })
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
        let knn_cap = req.budget.knn_limit() as usize;
        let limit = if req.query_embedding.is_some() || req.query_text.is_some() {
            knn_cap.min(max_results)
        } else {
            max_results
        };

        let mut atoms = Vec::new();
        for (scanned, atom) in candidates.into_iter().enumerate() {
            if let Some(cap) = scan_cap {
                if scanned >= cap {
                    break;
                }
            }
            if atoms.len() < limit {
                atoms.push(atom.clone());
            } else {
                break;
            }
        }
        atoms = apply_max_tokens(atoms, req.budget.max_tokens);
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