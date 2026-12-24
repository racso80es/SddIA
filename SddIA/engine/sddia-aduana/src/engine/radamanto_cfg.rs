//! Config Radamanto/Cerbero local (D-RAD) — réplica de `fractal_bus::load_radamanto_config`.

use crate::core::paths::load_paths_config;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

pub fn load_radamanto_config(repo: &Path) -> Result<HashMap<String, Value>, String> {
    let mut defaults: HashMap<String, Value> = HashMap::from([
        ("stats".into(), json!(".SddIA/radamanto/stats.json")),
        ("ci_failures".into(), json!(".SddIA/radamanto/ci_failures.json")),
        ("consumed".into(), json!(".SddIA/radamanto/consumed.json")),
        (
            "thresholds".into(),
            json!("SddIA/agents/radamanto.thresholds.json"),
        ),
        ("sandbox_root".into(), json!(".SddIA/sandbox/")),
        (
            "revoked_entities".into(),
            json!(".SddIA/cerbero/revoked_entities.json"),
        ),
        (
            "cognitive_inbox".into(),
            json!(".SddIA/radamanto/inbox"),
        ),
    ]);
    if let Ok(cfg) = load_paths_config(repo) {
        if let Some(block) = cfg.get("radamanto").and_then(|v| v.as_object()) {
            for (key, value) in block {
                if let Some(s) = value.as_str() {
                    if !s.trim().is_empty() {
                        defaults.insert(key.clone(), json!(s.trim().replace('\\', "/")));
                    }
                }
            }
        }
    }
    let thresh_rel = defaults
        .get("thresholds")
        .and_then(|v| v.as_str())
        .unwrap_or("SddIA/agents/radamanto.thresholds.json");
    let thresh_path = repo.join(thresh_rel);
    let mut thresholds = json!({
        "success_rate_min": 0.85,
        "success_rate_min_by_entity_type": {},
        "batch_min_events": 10,
        "latency_ms_p95_threshold": 30000,
        "redemption_success_count": 3,
        "max_recovery_attempts": 3,
        "abrupt_drop_min_samples": 3,
        "ci_failures": {
            "per_job_limit": 3,
            "job_entity_map": {}
        }
    });
    if thresh_path.is_file() {
        if let Ok(text) = fs::read_to_string(&thresh_path) {
            if let Ok(loaded) = serde_json::from_str::<Value>(&text) {
                if let Some(obj) = loaded.as_object() {
                    if let Some(t) = thresholds.as_object_mut() {
                        for (k, v) in obj {
                            t.insert(k.clone(), v.clone());
                        }
                    }
                }
            }
        }
    }
    defaults.insert("thresholds".into(), thresholds);
    Ok(defaults)
}