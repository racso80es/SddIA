//! Consulta acotada de memoria cognitiva en fases Mayeuta/Dédalo/Argos (AUT-307).
//! Emisión lateral MemoryQuerySampleDto (AUT-308 / PBI-MEM2-05).

use super::capsules::invoke_tool_capsule_json;
use super::memory_provider_resolve::{resolve_memory_tool_id, CAP_EVOLUTION_STORE};
use super::relative_anchor::{normalize_relative_file_anchor, path_token_is_absolute_host};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sddia_core::ports::cognitive_memory::contract::{
    logical_atom_id, DeleteAtomRequest, GetAtomRequest, HandshakeVersionRequest,
    HandshakeVersionResult, MemoryAtom, QueryAtomsRequest, QueryAtomsResult, QueryBudget,
    TrustTier, CONTRACT_ID, CONTRACT_VERSION, REQUIRED_CONTRACT_RANGE, STATUS_ACTIVE, UpsertAtomRequest,
    UpsertAtomResult,
};
use sddia_core::ports::cognitive_memory::error::CognitiveMemoryError;
use sddia_core::ports::cognitive_memory::port::CognitiveMemoryPort;
use sddia_telemetry_rollup::adapters::memory_queries_fs::write_memory_query_sample_from_repo;
use sddia_telemetry_rollup::{
    proxy_token_cost_bytes, InjectedAtomAnchorDto, MemoryQuerySampleDto,
};
use std::path::{Path, PathBuf};
use std::time::Instant;
use uuid::Uuid;

pub const NS_NATIVE: &str = "sddia.cognitive.native";
const SEED_MAX_CHARS: usize = 512;
const EXCERPT_MAX_CHARS: usize = 400;

/// Presupuesto fijo feature Mayeuta/Dédalo/Argos (L-BUDGET).
pub fn bounded_agent_memory_budget() -> QueryBudget {
    QueryBudget {
        max_results: 4,
        max_scan: None,
        namespace: Some(NS_NATIVE.into()),
        trust_tier: Some(TrustTier::CoreSovereign),
        top_k: Some(4),
        max_tokens: Some(800),
        domain: None,
        collection: None,
        status: Some(STATUS_ACTIVE.into()),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BoundedMemoryFragment {
    pub trust_tier: String,
    pub source_uri: String,
    pub source_fingerprint: String,
    pub excerpt: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BoundedMemoryOutcome {
    Inject(Vec<BoundedMemoryFragment>),
    Abstain,
    QueryError,
}

fn agent_slug(agent: &str) -> String {
    let t = agent.trim().to_lowercase();
    if let Some(idx) = t.rfind(':') {
        t[idx + 1..].to_string()
    } else {
        t
    }
}

fn phase_slug(phase: &str) -> String {
    phase.trim().to_lowercase()
}

/// Solo proceso `feature` en fases stabilization / design / verification (o agentes mayeuta/dedalo/argos).
pub fn is_memory_query_phase(process_name: &str, phase_name: &str, agents: &[String]) -> bool {
    if process_name.trim() != "feature" {
        return false;
    }
    let phase = phase_slug(phase_name);
    if matches!(
        phase.as_str(),
        "stabilization" | "design" | "verification" | "estabilización" | "diseño" | "verificación"
    ) {
        return true;
    }
    agents.iter().any(|a| {
        matches!(
            agent_slug(a).as_str(),
            "mayeuta" | "dedalo" | "argos"
        )
    })
}

/// Espejo de `is_tekton_execution_phase` en kalma2-agent-runtime-cursor.py.
pub fn is_tekton_execution_phase(process_name: &str, phase_name: &str, agents: &[String]) -> bool {
    let _ = process_name;
    if agents
        .iter()
        .any(|a| matches!(agent_slug(a).as_str(), "tekton"))
    {
        return true;
    }
    phase_slug(phase_name).starts_with("ejecuc") || phase_slug(phase_name) == "execution"
}

fn truncate_chars(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    s.chars().take(max).collect()
}

pub fn memory_query_seed_from_inputs(inputs: &Value) -> Option<String> {
    for key in [
        "refined_requirements",
        "bug_summary",
        "refactor_goal",
        "description",
        "pbi_body",
    ] {
        if let Some(s) = inputs
            .get(key)
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            return Some(truncate_chars(s, SEED_MAX_CHARS));
        }
    }
    let mut parts = Vec::new();
    if let Some(s) = inputs
        .get("pbi_ref")
        .or_else(|| inputs.get("tracker_ref"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        parts.push(s.to_string());
    }
    for key in ["feature_name", "persist_ref"] {
        if let Some(s) = inputs
            .get(key)
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            parts.push(s.to_string());
        }
    }
    (!parts.is_empty()).then(|| truncate_chars(&parts.join(" "), SEED_MAX_CHARS))
}

fn resolve_source_fingerprint(atom: &MemoryAtom) -> Option<String> {
    if let Some(obj) = atom.payload.as_object() {
        for key in ["source_fingerprint", "fingerprint"] {
            if let Some(s) = obj.get(key).and_then(|v| v.as_str()).map(str::trim) {
                if !s.is_empty() {
                    return Some(s.to_string());
                }
            }
        }
    }
    let logical = logical_atom_id(atom);
    if logical.is_empty() {
        None
    } else {
        Some(format!("atom-id:{logical}"))
    }
}

fn resolve_source_uri(atom: &MemoryAtom) -> Option<String> {
    if let Some(obj) = atom.payload.as_object() {
        if let Some(s) = obj.get("source_uri").and_then(|v| v.as_str()).map(str::trim) {
            if !s.is_empty() {
                if path_token_is_absolute_host(s) {
                    return None;
                }
                return Some(s.to_string());
            }
        }
        if let Some(s) = obj.get("identity").and_then(|v| v.as_str()).map(str::trim) {
            if !s.is_empty() {
                if let Some(p) = normalize_relative_file_anchor(s) {
                    return Some(p);
                }
            }
        }
        for key in ["store_key", "source_hint"] {
            if let Some(s) = obj.get(key).and_then(|v| v.as_str()).map(str::trim) {
                if !s.is_empty() && !path_token_is_absolute_host(s) {
                    return Some(s.to_string());
                }
            }
        }
    }
    let ns = atom.namespace.trim();
    let coll = atom
        .collection
        .as_deref()
        .unwrap_or("default")
        .trim();
    let logical = logical_atom_id(atom);
    if ns.is_empty() || logical.is_empty() {
        return None;
    }
    let uri = format!("memory://{ns}/{coll}/{logical}");
    if path_token_is_absolute_host(&uri) {
        None
    } else {
        Some(uri)
    }
}

fn build_excerpt(payload: &Value) -> String {
    let compact = serde_json::to_string(payload).unwrap_or_else(|_| "{}".into());
    truncate_chars(&compact, EXCERPT_MAX_CHARS)
}

pub fn try_format_fragment(atom: &MemoryAtom) -> Option<BoundedMemoryFragment> {
    let fp = resolve_source_fingerprint(atom)?;
    if fp.is_empty() {
        return None;
    }
    let uri = resolve_source_uri(atom)?;
    if uri.is_empty() || path_token_is_absolute_host(&uri) {
        return None;
    }
    let excerpt = build_excerpt(&atom.payload);
    if path_token_is_absolute_host(&excerpt) {
        return None;
    }
    Some(BoundedMemoryFragment {
        trust_tier: atom.trust_tier.as_str().to_string(),
        source_uri: uri,
        source_fingerprint: fp,
        excerpt,
    })
}

pub fn query_bounded_atoms(
    port: &dyn CognitiveMemoryPort,
    seed: Option<&str>,
) -> BoundedMemoryOutcome {
    let budget = bounded_agent_memory_budget();
    let query_text = seed
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());
    let req = QueryAtomsRequest {
        budget,
        query_text,
        query_embedding: None,
    };
    let result = match port.query_atoms(req) {
        Ok(r) => r,
        Err(_) => return BoundedMemoryOutcome::QueryError,
    };
    collect_injectable(result)
}

fn collect_injectable(result: QueryAtomsResult) -> BoundedMemoryOutcome {
    let mut injectable = Vec::new();
    for atom in result.atoms {
        if let Some(frag) = try_format_fragment(&atom) {
            injectable.push(frag);
            if injectable.len() >= 4 {
                break;
            }
        }
    }
    if injectable.is_empty() {
        BoundedMemoryOutcome::Abstain
    } else {
        BoundedMemoryOutcome::Inject(injectable)
    }
}

fn fragments_injected_tokens(fragments: &[BoundedMemoryFragment]) -> u64 {
    fragments
        .iter()
        .map(|f| proxy_token_cost_bytes(f.excerpt.len()))
        .sum()
}

fn injected_anchors_from_fragments(fragments: &[BoundedMemoryFragment]) -> Vec<InjectedAtomAnchorDto> {
    fragments
        .iter()
        .filter_map(|f| {
            InjectedAtomAnchorDto::from_bounded_provenance(&f.source_uri, &f.source_fingerprint)
        })
        .collect()
}

fn try_optional_handshake(
    port: &dyn CognitiveMemoryPort,
) -> (Option<String>, Option<String>, Option<bool>) {
    match port.handshake_version(HandshakeVersionRequest {
        requested_range: REQUIRED_CONTRACT_RANGE.into(),
    }) {
        Ok(r) => (
            Some(r.contract),
            Some(r.contract_version),
            Some(r.compatible),
        ),
        Err(_) => (None, None, None),
    }
}

fn persist_query_sample(repo: &Path, sample: &MemoryQuerySampleDto) {
    let id = sample
        .execution_id
        .as_deref()
        .filter(|s| !s.is_empty())
        .map(|s| format!("{s}-{}", Uuid::new_v4().simple()))
        .unwrap_or_else(|| Uuid::new_v4().simple().to_string());
    let _ = write_memory_query_sample_from_repo(repo, &id, sample);
}

fn execution_id_from_payload(payload: &Value) -> Option<String> {
    payload
        .get("execution_id")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .or_else(|| {
            payload
                .get("inputs")
                .and_then(|i| i.get("execution_id"))
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
        })
}

fn option_nonempty(s: &str) -> Option<String> {
    let t = s.trim();
    if t.is_empty() {
        None
    } else {
        Some(t.to_string())
    }
}

fn first_agent(agents: &[String]) -> Option<String> {
    agents
        .first()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn observed_at_utc_now() -> String {
    Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

fn prefer_contract_fields(
    hs: (Option<String>, Option<String>, Option<bool>),
) -> (Option<String>, Option<String>, Option<bool>) {
    let (_, _, compatible) = hs;
    if compatible.is_some() {
        (
            Some(CONTRACT_ID.to_string()),
            Some(CONTRACT_VERSION.to_string()),
            compatible,
        )
    } else {
        (None, None, None)
    }
}

fn write_error_abstention_sample(
    repo: &Path,
    payload: &Value,
    process_name: &str,
    phase_name: &str,
    agents: &[String],
) {
    let sample = MemoryQuerySampleDto {
        observed_at_utc: observed_at_utc_now(),
        execution_id: execution_id_from_payload(payload),
        process_name: option_nonempty(process_name),
        phase_name: option_nonempty(phase_name),
        agent: first_agent(agents),
        outcome: "abstain".into(),
        memory_query_error: true,
        fragments_injected: 0,
        memory_tokens_injected: 0,
        duration_ms: 0,
        contract_id: None,
        contract_version: None,
        handshake_compatible: None,
        injected_anchors: vec![],
    };
    persist_query_sample(repo, &sample);
}

fn record_bounded_query_and_sample(
    payload: &mut Value,
    repo: &Path,
    process_name: &str,
    phase_name: &str,
    agents: &[String],
    port: &dyn CognitiveMemoryPort,
) {
    let seed = payload
        .get("inputs")
        .and_then(memory_query_seed_from_inputs);
    let execution_id = execution_id_from_payload(payload);
    let process_opt = option_nonempty(process_name);
    let phase_opt = option_nonempty(phase_name);
    let agent_opt = first_agent(agents);

    let started = Instant::now();
    let outcome = query_bounded_atoms(port, seed.as_deref());
    let duration_ms = started.elapsed().as_millis() as u64;
    let (contract_id, contract_version, handshake_compatible) =
        prefer_contract_fields(try_optional_handshake(port));

    let sample = match &outcome {
        BoundedMemoryOutcome::Inject(fragments) => MemoryQuerySampleDto {
            observed_at_utc: observed_at_utc_now(),
            execution_id: execution_id.clone(),
            process_name: process_opt.clone(),
            phase_name: phase_opt.clone(),
            agent: agent_opt.clone(),
            outcome: "inject".into(),
            memory_query_error: false,
            fragments_injected: fragments.len() as u32,
            memory_tokens_injected: fragments_injected_tokens(fragments),
            duration_ms,
            contract_id: contract_id.clone(),
            contract_version: contract_version.clone(),
            handshake_compatible,
            injected_anchors: injected_anchors_from_fragments(fragments),
        },
        BoundedMemoryOutcome::Abstain => MemoryQuerySampleDto {
            observed_at_utc: observed_at_utc_now(),
            execution_id: execution_id.clone(),
            process_name: process_opt.clone(),
            phase_name: phase_opt.clone(),
            agent: agent_opt.clone(),
            outcome: "abstain".into(),
            memory_query_error: false,
            fragments_injected: 0,
            memory_tokens_injected: 0,
            duration_ms,
            contract_id: contract_id.clone(),
            contract_version: contract_version.clone(),
            handshake_compatible,
            injected_anchors: vec![],
        },
        BoundedMemoryOutcome::QueryError => MemoryQuerySampleDto {
            observed_at_utc: observed_at_utc_now(),
            execution_id: execution_id.clone(),
            process_name: process_opt.clone(),
            phase_name: phase_opt.clone(),
            agent: agent_opt.clone(),
            outcome: "abstain".into(),
            memory_query_error: true,
            fragments_injected: 0,
            memory_tokens_injected: 0,
            duration_ms,
            contract_id,
            contract_version,
            handshake_compatible,
            injected_anchors: vec![],
        },
    };
    persist_query_sample(repo, &sample);

    let Some(obj) = payload.as_object_mut() else {
        return;
    };
    match outcome {
        BoundedMemoryOutcome::Inject(fragments) => {
            obj.insert(
                "bounded_cognitive_memory".into(),
                json!({ "outcome": "inject", "fragments": fragments }),
            );
        }
        BoundedMemoryOutcome::Abstain => {
            obj.insert(
                "bounded_cognitive_memory".into(),
                json!({ "outcome": "abstain" }),
            );
        }
        BoundedMemoryOutcome::QueryError => {
            obj.insert(
                "bounded_cognitive_memory".into(),
                json!({ "outcome": "abstain", "memory_query_error": true }),
            );
        }
    }
}

/// Enriquece payload `AGENT_PHASE` (espejo motor; semántica única aquí).
pub fn enrich_agent_phase_bounded_memory(
    payload: &mut Value,
    repo: &Path,
    process_name: &str,
    phase_name: &str,
    agents: &[String],
) {
    if is_tekton_execution_phase(process_name, phase_name, agents) {
        if let Some(obj) = payload.as_object_mut() {
            obj.insert("memory_query_skipped".into(), json!("tekton"));
        }
        return;
    }
    if !is_memory_query_phase(process_name, phase_name, agents) {
        return;
    }
    match resolve_bounded_query_port(repo) {
        Ok(port) => {
            record_bounded_query_and_sample(
                payload,
                repo,
                process_name,
                phase_name,
                agents,
                &port,
            );
        }
        Err(_) => {
            write_error_abstention_sample(repo, payload, process_name, phase_name, agents);
            if let Some(obj) = payload.as_object_mut() {
                obj.insert(
                    "bounded_cognitive_memory".into(),
                    json!({ "outcome": "abstain", "memory_query_error": true }),
                );
            }
        }
    }
}

/// Misma puerta que `enrich_agent_phase_bounded_memory`, con puerto inyectado (tests MEM2-05).
#[cfg(test)]
fn enrich_agent_phase_bounded_memory_with_port(
    payload: &mut Value,
    repo: &Path,
    process_name: &str,
    phase_name: &str,
    agents: &[String],
    port: &dyn CognitiveMemoryPort,
) {
    if is_tekton_execution_phase(process_name, phase_name, agents) {
        if let Some(obj) = payload.as_object_mut() {
            obj.insert("memory_query_skipped".into(), json!("tekton"));
        }
        return;
    }
    if !is_memory_query_phase(process_name, phase_name, agents) {
        return;
    }
    record_bounded_query_and_sample(payload, repo, process_name, phase_name, agents, port);
}

struct BoundedQueryCapsulePort {
    repo: PathBuf,
    tool_id: String,
}

impl BoundedQueryCapsulePort {
    fn new(repo: PathBuf, tool_id: String) -> Self {
        Self { repo, tool_id }
    }
}

impl CognitiveMemoryPort for BoundedQueryCapsulePort {
    fn handshake_version(
        &self,
        _req: HandshakeVersionRequest,
    ) -> Result<HandshakeVersionResult, CognitiveMemoryError> {
        Err(CognitiveMemoryError::InvalidRequest(
            "handshake_version not used in bounded query".into(),
        ))
    }

    fn upsert_atom(
        &self,
        _req: UpsertAtomRequest,
    ) -> Result<UpsertAtomResult, CognitiveMemoryError> {
        Err(CognitiveMemoryError::InvalidRequest(
            "upsert_atom not used in bounded query".into(),
        ))
    }

    fn get_atom(&self, _req: GetAtomRequest) -> Result<MemoryAtom, CognitiveMemoryError> {
        Err(CognitiveMemoryError::InvalidRequest(
            "get_atom not used in bounded query".into(),
        ))
    }

    fn query_atoms(
        &self,
        req: QueryAtomsRequest,
    ) -> Result<QueryAtomsResult, CognitiveMemoryError> {
        let budget = serde_json::to_value(&req.budget)
            .map_err(|e| CognitiveMemoryError::InvalidRequest(e.to_string()))?;
        let body = json!({
            "request": {
                "operation": "atoms.query",
                "repository_path": ".",
                "budget": budget,
                "query_text": req.query_text,
                "query_embedding": req.query_embedding,
            }
        });
        let cap = invoke_tool_capsule_json(&self.repo, &self.tool_id, &body, false)
            .map_err(CognitiveMemoryError::InjectedFault)?;
        if cap.exit_code != 0 || cap.body.get("success") == Some(&json!(false)) {
            let msg = cap
                .body
                .get("error")
                .and_then(|v| v.as_str())
                .or_else(|| cap.body.get("message").and_then(|v| v.as_str()))
                .unwrap_or("atoms.query capsule failed");
            return Err(CognitiveMemoryError::InjectedFault(msg.into()));
        }
        let atoms_val = cap
            .body
            .pointer("/result/atoms")
            .or_else(|| cap.body.get("atoms"))
            .cloned()
            .unwrap_or_else(|| json!([]));
        let atoms: Vec<MemoryAtom> = serde_json::from_value(atoms_val)
            .map_err(|e| CognitiveMemoryError::InvalidRequest(e.to_string()))?;
        Ok(QueryAtomsResult { atoms })
    }

    fn delete_atom(&self, _req: DeleteAtomRequest) -> Result<(), CognitiveMemoryError> {
        Err(CognitiveMemoryError::InvalidRequest(
            "delete_atom not used in bounded query".into(),
        ))
    }
}

fn resolve_bounded_query_port(repo: &Path) -> Result<BoundedQueryCapsulePort, String> {
    let tool_id = resolve_memory_tool_id(repo, CAP_EVOLUTION_STORE)?;
    Ok(BoundedQueryCapsulePort::new(
        repo.to_path_buf(),
        tool_id,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::repo::find_repo_root;
    use sddia_core::ports::cognitive_memory::contract::TrustTier;
    use sddia_core::ports::cognitive_memory::memory_mock::InMemoryMemoryMock;
    use sddia_telemetry_rollup::adapters::memory_queries_fs::load_memory_query_samples_from_repo;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::{Arc, Mutex};

    struct QuerySpy {
        inner: InMemoryMemoryMock,
        calls: Arc<AtomicU32>,
        last_budget: Arc<Mutex<Option<QueryBudget>>>,
    }

    impl QuerySpy {
        fn new() -> Self {
            Self {
                inner: InMemoryMemoryMock::new(),
                calls: Arc::new(AtomicU32::new(0)),
                last_budget: Arc::new(Mutex::new(None)),
            }
        }

        fn call_count(&self) -> u32 {
            self.calls.load(Ordering::SeqCst)
        }
    }

    impl CognitiveMemoryPort for QuerySpy {
        fn handshake_version(
            &self,
            req: HandshakeVersionRequest,
        ) -> Result<HandshakeVersionResult, CognitiveMemoryError> {
            self.inner.handshake_version(req)
        }

        fn upsert_atom(
            &self,
            req: UpsertAtomRequest,
        ) -> Result<UpsertAtomResult, CognitiveMemoryError> {
            self.inner.upsert_atom(req)
        }

        fn get_atom(&self, req: GetAtomRequest) -> Result<MemoryAtom, CognitiveMemoryError> {
            self.inner.get_atom(req)
        }

        fn query_atoms(
            &self,
            req: QueryAtomsRequest,
        ) -> Result<QueryAtomsResult, CognitiveMemoryError> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            if let Ok(mut g) = self.last_budget.lock() {
                *g = Some(req.budget.clone());
            }
            self.inner.query_atoms(req)
        }

        fn delete_atom(&self, req: DeleteAtomRequest) -> Result<(), CognitiveMemoryError> {
            self.inner.delete_atom(req)
        }
    }

    fn sample_atom(id: &str, payload: Value) -> MemoryAtom {
        MemoryAtom {
            id: id.into(),
            namespace: NS_NATIVE.into(),
            trust_tier: TrustTier::CoreSovereign,
            payload,
            updated_at_unix_s: 1,
            atom_id: Some(id.into()),
            domain: None,
            collection: Some("episodic_memory".into()),
            status: Some(STATUS_ACTIVE.into()),
            superseded_by: None,
        }
    }

    struct MemoryQueriesLab {
        _dir: tempfile::TempDir,
        root: PathBuf,
    }

    fn memory_queries_lab() -> MemoryQueriesLab {
        let real = find_repo_root().unwrap();
        let dir = tempfile::TempDir::new().unwrap();
        let root = dir.path().to_path_buf();
        fs::create_dir_all(root.join("SddIA/core")).unwrap();
        fs::copy(
            real.join("SddIA/core/cumulo.paths.json"),
            root.join("SddIA/core/cumulo.paths.json"),
        )
        .unwrap();
        fs::create_dir_all(root.join(".SddIA/telemetry")).unwrap();
        MemoryQueriesLab { _dir: dir, root }
    }

    fn collect_memory_query_json_files(repo: &Path) -> Vec<PathBuf> {
        let root = repo.join(".SddIA/telemetry/memory-queries");
        let mut out = Vec::new();
        if !root.is_dir() {
            return out;
        }
        let mut stack = vec![root];
        while let Some(dir) = stack.pop() {
            for ent in fs::read_dir(&dir).into_iter().flatten().flatten() {
                let path = ent.path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.extension().and_then(|e| e.to_str()) == Some("json") {
                    out.push(path);
                }
            }
        }
        out
    }

    struct EnvRestore(Option<String>);

    impl EnvRestore {
        fn capture_clear_memory_provider() -> Self {
            let prev = std::env::var("SDDIA_MEMORY_PROVIDER").ok();
            std::env::remove_var("SDDIA_MEMORY_PROVIDER");
            Self(prev)
        }
    }

    impl Drop for EnvRestore {
        fn drop(&mut self) {
            if let Some(ref v) = self.0 {
                std::env::set_var("SDDIA_MEMORY_PROVIDER", v);
            } else {
                std::env::remove_var("SDDIA_MEMORY_PROVIDER");
            }
        }
    }

    #[test]
    fn ac1_budget_top_k_and_max_tokens() {
        let spy = QuerySpy::new();
        let atom = sample_atom(
            "a1",
            json!({"fingerprint": "fp1", "store_key": ".SddIA/k1"}),
        );
        spy.upsert_atom(UpsertAtomRequest { atom }).unwrap();
        let out = query_bounded_atoms(&spy, None);
        assert!(matches!(out, BoundedMemoryOutcome::Inject(_)));
        assert_eq!(spy.call_count(), 1);
        let budget = spy.last_budget.lock().unwrap().clone().unwrap();
        assert_eq!(budget.top_k, Some(4));
        assert_eq!(budget.max_tokens, Some(800));
        assert_eq!(budget.max_results, 4);
    }

    #[test]
    fn ac2_empty_list_abstains() {
        let mock = InMemoryMemoryMock::new();
        assert_eq!(
            query_bounded_atoms(&mock, None),
            BoundedMemoryOutcome::Abstain
        );
    }

    #[test]
    fn ac2_provenance_fail_abstains() {
        let mock = InMemoryMemoryMock::new();
        let atom = sample_atom(
            "bad",
            json!({"source_uri": "/absolute/host/path"}),
        );
        mock.upsert_atom(UpsertAtomRequest { atom }).unwrap();
        assert_eq!(
            query_bounded_atoms(&mock, None),
            BoundedMemoryOutcome::Abstain
        );
    }

    #[test]
    fn ac3_fragment_has_provenance_fields() {
        let mock = InMemoryMemoryMock::new();
        let atom = sample_atom(
            "ok",
            json!({"fingerprint": "fp-ok", "store_key": "rel/store"}),
        );
        mock.upsert_atom(UpsertAtomRequest { atom }).unwrap();
        let BoundedMemoryOutcome::Inject(frags) = query_bounded_atoms(&mock, None) else {
            panic!("expected inject");
        };
        assert_eq!(frags.len(), 1);
        assert_eq!(frags[0].trust_tier, "core_sovereign");
        assert_eq!(frags[0].source_uri, "rel/store");
        assert_eq!(frags[0].source_fingerprint, "fp-ok");
    }

    #[test]
    fn ac4_tekton_skip_no_query_in_enrich() {
        let spy = QuerySpy::new();
        let mut payload = json!({ "inputs": {} });
        enrich_agent_phase_bounded_memory(
            &mut payload,
            Path::new("."),
            "feature",
            "execution",
            &["agent:tekton".into()],
        );
        assert_eq!(payload.get("memory_query_skipped"), Some(&json!("tekton")));
        assert!(payload.get("bounded_cognitive_memory").is_none());
        assert_eq!(spy.call_count(), 0);
    }

    #[test]
    fn phase_eligibility_mayeuta_design_verification() {
        assert!(is_memory_query_phase(
            "feature",
            "stabilization",
            &[]
        ));
        assert!(is_memory_query_phase("feature", "design", &[]));
        assert!(is_memory_query_phase("feature", "verification", &[]));
        assert!(!is_memory_query_phase("feature", "execution", &["agent:tekton".into()]));
    }

    #[test]
    fn ecryptfs_temp_dir_name_length() {
        let td = tempfile::tempdir().unwrap();
        let name = td.path().file_name().unwrap().to_string_lossy();
        assert!(name.len() <= 128);
    }

    #[test]
    fn mem2_05_inject_writes_sample_with_tokens() {
        let lab = memory_queries_lab();
        let mock = InMemoryMemoryMock::new();
        let atom = sample_atom(
            "mem2-inj",
            json!({
                "fingerprint": "fp-mem2",
                "store_key": ".SddIA/memory/rel-key",
                "note": "injectable excerpt for token proxy"
            }),
        );
        mock.upsert_atom(UpsertAtomRequest { atom }).unwrap();

        let mut payload = json!({
            "execution_id": "exec-mem2-05",
            "inputs": { "refined_requirements": "need design context" }
        });
        enrich_agent_phase_bounded_memory_with_port(
            &mut payload,
            &lab.root,
            "feature",
            "design",
            &["agent:dedalo".into()],
            &mock,
        );

        assert_eq!(
            payload
                .pointer("/bounded_cognitive_memory/outcome")
                .and_then(|v| v.as_str()),
            Some("inject")
        );

        let files = collect_memory_query_json_files(&lab.root);
        assert_eq!(files.len(), 1, "expected one memory-query sample");
        let text = fs::read_to_string(&files[0]).unwrap();
        assert!(!text.contains("/home/"));
        assert!(!text.contains("C:\\"));
        let sample: MemoryQuerySampleDto = serde_json::from_str(&text).unwrap();
        assert_eq!(sample.outcome, "inject");
        assert!(sample.memory_tokens_injected > 0);
        assert!(sample.fragments_injected >= 1);
        assert_eq!(sample.memory_query_error, false);
        assert!(
            !sample.injected_anchors.is_empty(),
            "AUT-319: inject debe persistir injected_anchors"
        );
        assert!(!sample.injected_anchors[0].source_fingerprint.is_empty());
        assert!(!sample.injected_anchors[0].source_uri.is_empty());

        let loaded = load_memory_query_samples_from_repo(
            &lab.root,
            "1970-01-01T00:00:00Z",
            "9999-12-31T23:59:59Z",
        )
        .unwrap();
        assert_eq!(loaded.len(), 1);
        assert!(loaded[0].memory_tokens_injected > 0);
        assert!(!loaded[0].injected_anchors.is_empty());
    }

    #[test]
    fn mem2_05_tekton_skip_writes_no_sample() {
        let lab = memory_queries_lab();
        let mut payload = json!({ "inputs": {} });
        enrich_agent_phase_bounded_memory(
            &mut payload,
            &lab.root,
            "feature",
            "execution",
            &["agent:tekton".into()],
        );
        assert_eq!(payload.get("memory_query_skipped"), Some(&json!("tekton")));
        let mq = lab.root.join(".SddIA/telemetry/memory-queries");
        assert!(
            !mq.exists() || collect_memory_query_json_files(&lab.root).is_empty(),
            "tekton skip must not write memory-query samples"
        );
    }

    #[test]
    fn mem2_05_port_error_writes_error_abstention_sample() {
        let _env = EnvRestore::capture_clear_memory_provider();
        let lab = memory_queries_lab();
        let mut payload = json!({
            "execution_id": "exec-mem2-err",
            "inputs": {}
        });
        enrich_agent_phase_bounded_memory(
            &mut payload,
            &lab.root,
            "feature",
            "design",
            &["agent:mayeuta".into()],
        );
        assert_eq!(
            payload.get("bounded_cognitive_memory"),
            Some(&json!({ "outcome": "abstain", "memory_query_error": true }))
        );
        let files = collect_memory_query_json_files(&lab.root);
        assert_eq!(files.len(), 1);
        let sample: MemoryQuerySampleDto =
            serde_json::from_str(&fs::read_to_string(&files[0]).unwrap()).unwrap();
        assert_eq!(sample.outcome, "abstain");
        assert!(sample.memory_query_error);
        assert_eq!(sample.fragments_injected, 0);
        assert_eq!(sample.memory_tokens_injected, 0);
        assert_eq!(sample.duration_ms, 0);
        assert!(sample.injected_anchors.is_empty());
    }

    struct HybridTierSpy {
        inner: InMemoryMemoryMock,
        last_budget: Arc<Mutex<Option<QueryBudget>>>,
        missing_tier_rejected: Arc<AtomicU32>,
    }

    impl HybridTierSpy {
        fn new() -> Self {
            Self {
                inner: InMemoryMemoryMock::new(),
                last_budget: Arc::new(Mutex::new(None)),
                missing_tier_rejected: Arc::new(AtomicU32::new(0)),
            }
        }
    }

    impl CognitiveMemoryPort for HybridTierSpy {
        fn handshake_version(
            &self,
            req: HandshakeVersionRequest,
        ) -> Result<HandshakeVersionResult, CognitiveMemoryError> {
            self.inner.handshake_version(req)
        }

        fn upsert_atom(
            &self,
            req: UpsertAtomRequest,
        ) -> Result<UpsertAtomResult, CognitiveMemoryError> {
            self.inner.upsert_atom(req)
        }

        fn get_atom(&self, req: GetAtomRequest) -> Result<MemoryAtom, CognitiveMemoryError> {
            self.inner.get_atom(req)
        }

        fn query_atoms(
            &self,
            req: QueryAtomsRequest,
        ) -> Result<QueryAtomsResult, CognitiveMemoryError> {
            if let Ok(mut g) = self.last_budget.lock() {
                *g = Some(req.budget.clone());
            }
            if req.query_text.is_some() && req.budget.trust_tier.is_none() {
                self.missing_tier_rejected.fetch_add(1, Ordering::SeqCst);
                return Err(CognitiveMemoryError::InvalidRequest(
                    "trust_tier required for satellite hybrid query".into(),
                ));
            }
            self.inner.query_atoms(req)
        }

        fn delete_atom(&self, req: DeleteAtomRequest) -> Result<(), CognitiveMemoryError> {
            self.inner.delete_atom(req)
        }
    }

    struct ErrQueryPort;

    impl CognitiveMemoryPort for ErrQueryPort {
        fn handshake_version(
            &self,
            _req: HandshakeVersionRequest,
        ) -> Result<HandshakeVersionResult, CognitiveMemoryError> {
            Err(CognitiveMemoryError::InvalidRequest("unused".into()))
        }
        fn upsert_atom(
            &self,
            _req: UpsertAtomRequest,
        ) -> Result<UpsertAtomResult, CognitiveMemoryError> {
            Err(CognitiveMemoryError::InvalidRequest("unused".into()))
        }
        fn get_atom(&self, _req: GetAtomRequest) -> Result<MemoryAtom, CognitiveMemoryError> {
            Err(CognitiveMemoryError::InvalidRequest("unused".into()))
        }
        fn query_atoms(
            &self,
            _req: QueryAtomsRequest,
        ) -> Result<QueryAtomsResult, CognitiveMemoryError> {
            Err(CognitiveMemoryError::InjectedFault(
                "model mismatch: expected gemini-embedding-001".into(),
            ))
        }
        fn delete_atom(&self, _req: DeleteAtomRequest) -> Result<(), CognitiveMemoryError> {
            Err(CognitiveMemoryError::InvalidRequest("unused".into()))
        }
    }

    #[test]
    fn ac1_budget_trust_tier_core_sovereign() {
        let budget = bounded_agent_memory_budget();
        assert_eq!(budget.trust_tier, Some(TrustTier::CoreSovereign));
        assert_eq!(budget.top_k, Some(4));
        assert_eq!(budget.max_tokens, Some(800));
        assert_eq!(budget.max_results, 4);
        assert_eq!(budget.namespace.as_deref(), Some(NS_NATIVE));
        assert_eq!(budget.status.as_deref(), Some(STATUS_ACTIVE));
    }

    #[test]
    fn ac1_hybrid_query_text_not_rejected_for_missing_tier() {
        let spy = HybridTierSpy::new();
        let _ = query_bounded_atoms(&spy, Some("semilla"));
        let budget = spy.last_budget.lock().unwrap().clone().expect("budget");
        assert_eq!(budget.trust_tier, Some(TrustTier::CoreSovereign));
        assert_eq!(spy.missing_tier_rejected.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn ac1_query_err_marks_memory_query_error() {
        let lab = memory_queries_lab();
        let mut payload = json!({
            "execution_id": "exec-ac1-err",
            "inputs": { "refined_requirements": "semilla hibrida" }
        });
        enrich_agent_phase_bounded_memory_with_port(
            &mut payload,
            &lab.root,
            "feature",
            "design",
            &["agent:dedalo".into()],
            &ErrQueryPort,
        );
        assert_eq!(
            payload.get("bounded_cognitive_memory"),
            Some(&json!({ "outcome": "abstain", "memory_query_error": true }))
        );
        let files = collect_memory_query_json_files(&lab.root);
        assert_eq!(files.len(), 1);
        let sample: MemoryQuerySampleDto =
            serde_json::from_str(&fs::read_to_string(&files[0]).unwrap()).unwrap();
        assert_eq!(sample.outcome, "abstain");
        assert!(sample.memory_query_error);
    }

    #[test]
    fn ac1_clean_abstain_ok_empty_keeps_memory_query_error_false() {
        let lab = memory_queries_lab();
        let mock = InMemoryMemoryMock::new();
        let mut payload = json!({
            "execution_id": "exec-ac1-clean",
            "inputs": { "refined_requirements": "sin fragmentos" }
        });
        enrich_agent_phase_bounded_memory_with_port(
            &mut payload,
            &lab.root,
            "feature",
            "design",
            &["agent:mayeuta".into()],
            &mock,
        );
        assert_eq!(
            payload.get("bounded_cognitive_memory"),
            Some(&json!({ "outcome": "abstain" }))
        );
        let files = collect_memory_query_json_files(&lab.root);
        assert_eq!(files.len(), 1);
        let sample: MemoryQuerySampleDto =
            serde_json::from_str(&fs::read_to_string(&files[0]).unwrap()).unwrap();
        assert_eq!(sample.outcome, "abstain");
        assert!(!sample.memory_query_error);
    }

    #[test]
    fn aut367_seed_fallback_chain() {
        let cases: [(Value, Option<&str>); 7] = [
            (json!({"refined_requirements":"r","bug_summary":"b"}), Some("r")),
            (json!({"bug_summary":"b"}), Some("b")),
            (json!({"description":"d","pbi_body":"p"}), Some("d")),
            (json!({"pbi_body":"p"}), Some("p")),
            (
                json!({"pbi_ref":"AUT-1","feature_name":"demo","persist_ref":"docs/features/demo"}),
                Some("AUT-1 demo docs/features/demo"),
            ),
            (json!({"tracker_ref":"AUT-2"}), Some("AUT-2")),
            (json!({}), None),
        ];
        for (inp, exp) in cases {
            assert_eq!(
                memory_query_seed_from_inputs(&inp).as_deref(),
                exp,
                "{inp}"
            );
        }
        let mut long = String::new();
        while long.chars().count() <= 600 {
            long.push('é');
        }
        let seed = memory_query_seed_from_inputs(&json!({"description": long})).unwrap();
        assert_eq!(seed.chars().count(), SEED_MAX_CHARS);
        assert!(seed.is_char_boundary(seed.len()));
    }

    #[test]
    fn aut367_source_uri_prefers_identity_over_store_key() {
        let uri = |p: Value| try_format_fragment(&sample_atom("id", p)).map(|f| f.source_uri);
        let pairs: [(Value, Option<&str>); 6] = [
            (json!({"source_uri":"docs/x","identity":"docs/y","store_key":"k","fingerprint":"fp"}), Some("docs/x")),
            (json!({"identity":"docs/features/demo","store_key":".SddIA/vector_store/lancedb","fingerprint":"fp"}), Some("docs/features/demo")),
            (json!({"identity":"?? docs/fixes/x/","store_key":".SddIA/vector_store/lancedb","fingerprint":"fp"}), Some("docs/fixes/x")),
            (json!({"source_uri":"/absolute/host/path","fingerprint":"fp"}), None),
            (json!({"identity":"execute-process","store_key":".SddIA/vector_store/lancedb","fingerprint":"fp"}), Some(".SddIA/vector_store/lancedb")),
            (json!({"fingerprint":"fp-ok","store_key":"rel/store"}), Some("rel/store")),
        ];
        for (p, want) in pairs {
            assert_eq!(uri(p).as_deref(), want);
        }
    }

    #[test]
    fn aut367_e2e_projected_file_atom_crosses_evidence() {
        use super::super::memory_atom_project::{
            project_passive_coactivation, PassiveCoactivationItem, PassiveCoactivationSnapshot,
        };
        use sddia_telemetry_rollup::{
            aggregate_memory_samples_with_evidence, anchor_crosses, SessionEvidenceIndex,
        };
        let mock = InMemoryMemoryMock::new();
        let sk = ".SddIA/vector_store/lancedb";
        project_passive_coactivation(
            &mock,
            &PassiveCoactivationSnapshot {
                execution_id: "ex-aut367".into(),
                items: vec![PassiveCoactivationItem {
                    kind: "file".into(),
                    identity: "docs/features/demo".into(),
                    source_hint: "test".into(),
                }],
            },
            sk,
        )
        .unwrap();
        let BoundedMemoryOutcome::Inject(fragments) =
            query_bounded_atoms(&mock, Some("demo feature"))
        else {
            panic!("inject");
        };
        assert_eq!(fragments[0].source_uri, "docs/features/demo");
        let anchor = InjectedAtomAnchorDto::from_bounded_provenance(
            &fragments[0].source_uri,
            &fragments[0].source_fingerprint,
        )
        .unwrap();
        let mut evidence = SessionEvidenceIndex::empty();
        evidence.tokens.insert("docs/features/demo/spec.md".into());
        assert!(anchor_crosses(&anchor, &evidence));
        let sample = MemoryQuerySampleDto {
            observed_at_utc: "2026-12-31T12:00:00Z".into(),
            execution_id: Some("ex-aut367".into()),
            process_name: Some("feature".into()),
            phase_name: Some("design".into()),
            agent: Some("dedalo".into()),
            outcome: "inject".into(),
            memory_query_error: false,
            fragments_injected: 1,
            memory_tokens_injected: fragments_injected_tokens(&fragments),
            duration_ms: 1,
            contract_id: None,
            contract_version: None,
            handshake_compatible: None,
            injected_anchors: injected_anchors_from_fragments(&fragments),
        };
        assert!(
            aggregate_memory_samples_with_evidence(&[sample], &evidence).useful_hit_rate > 0.0
        );
    }
}
