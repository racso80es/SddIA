//! Handler nativo `materialize-ci-chronic-failure-pbi` — observación `pending_triage` (sin Linear).

use chrono::Utc;
use serde_json::{json, Value};
use std::path::Path;

fn required_display(inputs: &Value, key: &str) -> Result<String, String> {
    match inputs.get(key) {
        Some(Value::String(s)) if !s.trim().is_empty() => Ok(s.trim().to_string()),
        Some(Value::Number(n)) => Ok(n.to_string()),
        _ => Err(format!("{key} es obligatorio")),
    }
}

pub fn slugify_job_name(job_name: &str) -> String {
    let raw: String = job_name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    let collapsed: String = raw
        .split('-')
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    if collapsed.is_empty() {
        "job".into()
    } else {
        collapsed
    }
}

pub fn chronic_document_id(job_slug: &str) -> String {
    format!("PBI-KAIZEN-CI-CHRONIC-{}", job_slug.to_uppercase())
}

fn sanitize_ctx(raw: &str) -> String {
    raw.split_whitespace()
        .filter(|token| {
            let t = token.trim();
            !t.is_empty() && !t.starts_with('/') && !t.starts_with("~/")
        })
        .collect::<Vec<_>>()
        .join("-")
}

/// Ejecuta `materialize-ci-chronic-failure-pbi` como observación `pending_triage` (sin Linear).
pub fn run(repo: &Path, inputs: &Value) -> Result<Value, String> {
    let job_name = required_display(inputs, "job_name")?;
    let workflow_name = required_display(inputs, "workflow_name")?;
    let failure_count = required_display(inputs, "failure_count")?;
    let _quota_limit = required_display(inputs, "quota_limit")?;
    let _sample_check_run_id = required_display(inputs, "sample_check_run_id")?;
    let _sample_html_url = required_display(inputs, "sample_html_url")?;
    let repository = required_display(inputs, "repository")?;
    let _head_sha = required_display(inputs, "head_sha")?;

    let slug = slugify_job_name(&job_name);
    let document_id = chronic_document_id(&slug);
    let raw_code = format!("CI_CHRONIC_FAILURE:{slug}");
    let occurrences = failure_count.parse::<u64>().unwrap_or(1).max(1);
    let observed_at_utc = Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
    let promote = sddia_telemetry_rollup::PromoteAnomalyInput {
        observation: sddia_telemetry_rollup::RecordAnomalyObservation {
            code: sddia_io::FrictionCodeDto::Unclassified,
            raw_code: Some(raw_code),
            severity: sddia_io::FrictionSeverity::Fracture,
            origin: sddia_io::FrictionOrigin::Gate,
            context: format!(
                "ci_chronic:{}:{}:{}",
                sanitize_ctx(&repository),
                sanitize_ctx(&workflow_name),
                slug
            ),
            duration_ms_impacted: 0,
            execution_id: None,
            tracker_ref: None,
            observed_at_utc,
        },
        occurrences,
        extra_execution_ids: Vec::new(),
        extra_tracker_refs: Vec::new(),
    };
    let store = sddia_telemetry_rollup::FsAnomalyStore::from_repo_cumulo(repo)
        .map_err(|e| e.to_string())?;
    let saved = sddia_telemetry_rollup::AnomalyStorePort::record_pending_triage(&store, &promote)
        .map_err(|e| e.to_string())?;
    Ok(json!({
        "success": true,
        "status": "pending_triage",
        "reason": "pending_triage_recorded",
        "anomaly_path": store.record_rel(&saved.file_name),
        "fingerprint": saved.record.fingerprint,
        "document_id": document_id,
        "created": saved.created,
        "occurrences": saved.record.occurrences,
        "linear_create_issue_called": false,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::fs;

    fn seed_lab_file_tracker(repo: &Path) {
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"paths":{"telemetryRoot":".SddIA/telemetry/","telemetryAnomaliesRel":"anomalies/"},"instance":{"projects":".SddIA/projects"}}"#,
        )
        .unwrap();
        fs::create_dir_all(repo.join(".SddIA/projects")).unwrap();
        fs::create_dir_all(repo.join("docs/todos/pending")).unwrap();
        fs::create_dir_all(repo.join("docs/todos/done")).unwrap();
        fs::write(
            repo.join(".SddIA/projects/lab.md"),
            "---\nid: lab\nuuid: \"aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee\"\nproject_root: \".\"\nmanifest_ref: .SddIA/project.md\ncodex_slug: codex-software-engineering\nstatus: active\n---\n",
        )
        .unwrap();
        fs::write(
            repo.join(".SddIA/project.md"),
            "---\nid: lab\nuuid: \"aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee\"\ngit_remote: https://example.invalid/lab.git\ntracker:\n  provider: file\ndocs_layout:\n  todos_pending: docs/todos/pending\n  todos_done: docs/todos/done\n---\n",
        )
        .unwrap();
    }

    fn inputs() -> Value {
        json!({
            "project_slug": "lab",
            "job_name": "sddia-index-integrity",
            "workflow_name": "sddia-index-qa",
            "failure_count": 3,
            "quota_limit": 3,
            "sample_check_run_id": 4242,
            "sample_html_url": "https://github.com/racso80es/SddIA/runs/4242",
            "repository": "racso80es/SddIA",
            "head_sha": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
        })
    }

    #[test]
    fn slugify_job_name_normalizes() {
        assert_eq!(slugify_job_name("sddia-index-integrity"), "sddia-index-integrity");
        assert_eq!(slugify_job_name("Foo Bar!!"), "foo-bar");
        assert_eq!(slugify_job_name("   "), "job");
    }

    #[test]
    fn ci_chronic_materialize_creates_and_idempotent() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        seed_lab_file_tracker(repo);
        let first = run(repo, &inputs()).expect("create");
        assert_eq!(first["success"], true);
        assert_eq!(first["status"], "pending_triage");
        assert_eq!(first["linear_create_issue_called"], false);
        assert_eq!(first["document_id"], "PBI-KAIZEN-CI-CHRONIC-SDDIA-INDEX-INTEGRITY");
        assert_eq!(first["created"], true);
        assert_eq!(first["occurrences"], 3);
        let rel = first["anomaly_path"].as_str().unwrap();
        assert!(rel.starts_with(".SddIA/telemetry/anomalies/"));
        let file_name = std::path::Path::new(rel)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap();
        assert!(file_name.len() <= 128);
        assert!(format!("{file_name}.tmp").len() <= 128);
        let raw = fs::read_to_string(repo.join(rel)).unwrap();
        assert!(raw.contains("pending_triage"));
        assert!(raw.contains("\"severity\": \"fracture\""));
        assert!(raw.contains("\"origin\": \"gate\""));
        assert!(!raw.contains("create_issue"));

        let second = run(repo, &inputs()).expect("idem");
        assert_eq!(second["status"], "pending_triage");
        assert_eq!(second["created"], false);
        assert_eq!(second["occurrences"], 6);
        assert_eq!(second["linear_create_issue_called"], false);
        assert_eq!(second["anomaly_path"], first["anomaly_path"]);
        let pending = repo.join("docs/todos/pending");
        let count = fs::read_dir(&pending).unwrap().count();
        assert_eq!(count, 0);
    }

    #[test]
    fn ci_chronic_materialize_idempotent_in_done() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        seed_lab_file_tracker(repo);
        fs::write(
            repo.join(".SddIA/project.md"),
            "---\nid: lab\nuuid: \"aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee\"\ngit_remote: https://example.invalid/lab.git\ntracker:\n  provider: linear\n  team_key: LAB\n  project_id: proj-lab\ndocs_layout:\n  todos_pending: docs/todos/pending\n  todos_done: docs/todos/done\n---\n",
        )
        .unwrap();
        fs::create_dir_all(repo.join("docs/todos/done")).unwrap();
        fs::write(
            repo.join("docs/todos/done/archived.md"),
            "---\ndocument_id: PBI-KAIZEN-CI-CHRONIC-SDDIA-INDEX-INTEGRITY\n---\n",
        )
        .unwrap();
        let out = run(repo, &inputs()).expect("linear firewall");
        assert_eq!(out["status"], "pending_triage");
        assert_eq!(out["linear_create_issue_called"], false);
        assert_eq!(out["created"], true);
        let pending_count = fs::read_dir(repo.join("docs/todos/pending"))
            .map(|rd| rd.count())
            .unwrap_or(0);
        assert_eq!(pending_count, 0);
        let done = fs::read_to_string(repo.join("docs/todos/done/archived.md")).unwrap();
        assert!(done.contains("PBI-KAIZEN-CI-CHRONIC-SDDIA-INDEX-INTEGRITY"));
    }
}
