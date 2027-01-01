//! Gate de Done (`tracker.done_gate`): git | linear.

use super::capsules::invoke_tool_for_process;
use super::cycle_persist::{self, GateEpochSnapshot, PersistRef, RepoArtifactFs};
use super::project_binding::{self, DoneGate, TrackerConfig};
use chrono::Utc;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

pub const PROOF_DIR_REL: &str = ".SddIA/proofs/tracker-done";

fn proof_filename(tracker_ref: &str) -> String {
    tracker_ref
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect()
}

pub fn proof_path(repo: &Path, tracker_ref: &str) -> PathBuf {
    repo.join(PROOF_DIR_REL).join(format!("{}.json", proof_filename(tracker_ref)))
}

pub fn write_tracker_done_proof(
    repo: &Path,
    tracker_ref: &str,
    commit_sha: &str,
    fetch: &Value,
) -> Result<(), String> {
    let dir = repo.join(PROOF_DIR_REL);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let body = json!({
        "tracker_ref": tracker_ref,
        "state": "done",
        "occurred_at": Utc::now().to_rfc3339(),
        "commit_sha": commit_sha,
        "issue": fetch,
    });
    let path = proof_path(repo, tracker_ref);
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, serde_json::to_string_pretty(&body).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn read_tracker_done_proof(repo: &Path, tracker_ref: &str) -> Option<Value> {
    let path = proof_path(repo, tracker_ref);
    let text = fs::read_to_string(&path).ok()?;
    serde_json::from_str(&text).ok()
}

pub fn fetch_issue(
    repo: &Path,
    issue_ref: &str,
    source_process: &str,
    project_id: Option<&str>,
) -> Result<Value, String> {
    let tool = super::handlers::tracker_stamp::lifecycle_tool_name(repo)?;
    invoke_tool_for_process(
        repo,
        &tool,
        &json!({
            "request": {
                "operation": "fetch_issue",
                "issue_ref": issue_ref,
                "project_id": project_id,
            }
        }),
        Some(source_process),
    )
}

pub fn linear_to_canonical(linear_state: &str, tc: &TrackerConfig) -> String {
    for (canonical, name) in &tc.state_map {
        if name.eq_ignore_ascii_case(linear_state) {
            return canonical.clone();
        }
    }
    linear_state.to_ascii_lowercase().replace(' ', "_")
}

pub fn canonical_is_done(canonical: &str) -> bool {
    canonical == "done"
}

pub fn tracker_ref_from_persist(repo: &Path, persist_ref: &str) -> Option<String> {
    super::cycle_persist::tracker_ref_from_persist_repo(repo, persist_ref)
}

pub fn project_slug_from_persist(repo: &Path, persist_ref: &str) -> String {
    super::cycle_persist::project_slug_from_persist_repo(repo, persist_ref)
}

pub fn resolve_done_gate(repo: &Path, persist_ref: &str) -> Result<DoneGate, String> {
    resolve_done_binding(repo, persist_ref).map(|(gate, _, _)| gate)
}

fn resolve_done_binding(
    repo: &Path,
    persist_ref: &str,
) -> Result<(DoneGate, String, Option<String>), String> {
    let error = |e: cycle_persist::V2SlotError| {
        format!("{}: {e}", e.friction_id("DONE_GATE").to_ascii_uppercase())
    };
    let fs = RepoArtifactFs::new(repo);
    let epoch = PersistRef::parse_existing(persist_ref.trim()).ok()
        .map(|pref| cycle_persist::inspect_gate_epoch(&fs, &pref).map(|epoch| (pref, epoch)))
        .transpose().map_err(error)?;
    let (slug, tracker) = match epoch {
        Some((pref, GateEpochSnapshot::V2Strict(snap))) => {
            let obj = snap.require_objectives().map_err(error)?;
            let fm = cycle_persist::frontmatter_map_from_raw(&obj.narrative_md)
                .map_err(|e| format!("DONE_GATE_V2_INVALID_REQUEST: {e}"))?;
            let field = |key: &str| {
                fm.get(key).and_then(|v| v.as_str()).map(str::trim)
                    .filter(|s| !s.is_empty()).map(str::to_owned)
            };
            let slug = field("project_slug").unwrap_or_else(|| {
                if project_binding::repo_is_core(repo) { "core" } else { "default" }.into()
            });
            let tracker = field("tracker_ref").or_else(|| {
                cycle_persist::read_persist_frontmatter_field(&fs, &pref, "spec.md", "tracker_ref")
            });
            (slug, tracker)
        }
        _ => (project_slug_from_persist(repo, persist_ref), tracker_ref_from_persist(repo, persist_ref)),
    };
    let inputs = json!({ "project_slug": slug });
    let gate = project_binding::done_gate_for_inputs(repo, &inputs)?;
    // L-DEGRADE / AC-21: Linear|Both sin tracker_ref → Git (no-op features locales).
    if matches!(gate, DoneGate::Linear | DoneGate::Both) && tracker.is_none() {
        eprintln!(
            "warn: done_gate degraded to git: tracker_ref ausente (persist_ref={persist_ref}, slug={slug})"
        );
        return Ok((DoneGate::Git, slug, tracker));
    }
    Ok((gate, slug, tracker))
}

/// Pre-push: con `linear`, exige proof local (sin red). Con `git`/`both`+proof, no bloquea por proof.
pub fn pre_push_check(repo: &Path, persist_ref: Option<&str>) -> Result<(), String> {
    let persist_ref = persist_ref
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "DONE_GATE: persist_ref ausente".to_string())?;
    let (gate, slug, tracker) = match resolve_done_binding(repo, persist_ref) {
        Ok(binding) => binding,
        Err(e) if e.starts_with("PROJECT_NOT_REGISTERED:") => return Ok(()),
        Err(e) => return Err(e),
    };
    if gate == DoneGate::Git {
        return Ok(());
    }
    let tracker_ref = tracker
        .ok_or_else(|| "DONE_GATE: tracker_ref no resuelto en persist_ref".to_string())?;
    if read_tracker_done_proof(repo, &tracker_ref).is_some() {
        return Ok(());
    }
    let inputs = json!({ "project_slug": slug });
    let tc = project_binding::tracker_config_for_inputs(repo, &inputs)?;
    match fetch_issue(
        repo,
        &tracker_ref,
        "pre-push-done-gate",
        tc.as_ref().and_then(|t| t.project_id.as_deref()),
    ) {
        Ok(issue) => {
            let linear_state = issue.get("state").and_then(|v| v.as_str()).unwrap_or("");
            let canon = tc
                .as_ref()
                .map(|t| linear_to_canonical(linear_state, t))
                .unwrap_or_else(|| linear_state.to_ascii_lowercase().replace(' ', "_"));
            if !canonical_is_done(&canon) {
                eprintln!(
                    "warn: pre-push sin proof Done — ciclo abierto (tracker_ref={tracker_ref}, state={linear_state})"
                );
                return Ok(());
            }
        }
        Err(e) => {
            let lab = std::env::var("SDDIA_LAB_MOCK_OUTBOUND")
                .map(|v| {
                    matches!(
                        v.trim().to_ascii_lowercase().as_str(),
                        "1" | "true" | "yes" | "on"
                    )
                })
                .unwrap_or(false);
            if lab {
                eprintln!("warn: pre-push done_gate fetch falló en lab: {e}");
                return Ok(());
            }
            return Err(format!("DONE_GATE_LINEAR: fetch_issue falló: {e}"));
        }
    }
    Err(format!(
        "DONE_GATE_LINEAR: falta evidencia local {} para tracker_ref {} (issue en Done)",
        proof_path(repo, &tracker_ref).display(),
        tracker_ref
    ))
}

pub enum LinearClosure {
    Satisfied,
    Rejected { tracker_ref: String, state: String },
    FallbackGit { warn: String },
}

pub fn check_linear_closure(
    repo: &Path,
    persist_ref: &str,
    _gate: DoneGate,
) -> Result<LinearClosure, String> {
    let tracker_ref = tracker_ref_from_persist(repo, persist_ref)
        .ok_or_else(|| "DONE_GATE: tracker_ref no resuelto".to_string())?;
    let inputs = json!({ "project_slug": project_slug_from_persist(repo, persist_ref) });
    let tc = project_binding::tracker_config_for_inputs(repo, &inputs)?
        .ok_or_else(|| "DONE_GATE: proyecto sin tracker".to_string())?;

    let fetch = match fetch_issue(repo, &tracker_ref, "feature-pbi-archive", tc.project_id.as_deref()) {
        Ok(v) => v,
        Err(e) => {
            let lab = std::env::var("SDDIA_LAB_MOCK_OUTBOUND")
                .map(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes" | "on"))
                .unwrap_or(false);
            let unreachable = e.contains("LINEAR_NOT_FOUND") || e.contains("not found");
            if unreachable && (matches!(_gate, DoneGate::Both) || (matches!(_gate, DoneGate::Linear) && lab)) {
                return Ok(LinearClosure::FallbackGit { warn: e });
            }
            return Err(e);
        }
    };

    let linear_state = fetch
        .get("state")
        .and_then(|v| v.as_str())
        .unwrap_or("unknown");
    let canonical = linear_to_canonical(linear_state, &tc);
    if canonical_is_done(&canonical)
        || matches!(canonical.as_str(), "validated" | "in_validation")
    {
        return Ok(LinearClosure::Satisfied);
    }
    Ok(LinearClosure::Rejected {
        tracker_ref,
        state: canonical,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::repo::find_repo_root;
    use crate::engine::cycle_persist::{PersistKind, PersistRef};
    use crate::engine::phase_capsules::capsule_feature_pbi_archive;
    use crate::engine::project_binding::DoneGate;
    use serde_json::json;
    use tempfile::TempDir;

    fn feat(slug: &str) -> String {
        PersistRef::canonical(PersistKind::Feature, slug)
            .unwrap()
            .as_relative_path()
            .to_string()
    }

    fn with_lab<F: FnOnce()>(f: F) {
        crate::engine::eda_port::test_lab::with_parallel_isolated(|| {
            let _env = crate::engine::eda_port::test_lab::LabOutboundEnvGuard::enter(None);
            f();
        });
    }

    #[test]
    fn proof_roundtrip_no_network() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        write_tracker_done_proof(
            repo,
            "OSC-42",
            "abc123",
            &json!({ "state": "Done" }),
        )
        .unwrap();
        let p = read_tracker_done_proof(repo, "OSC-42").unwrap();
        assert_eq!(p.get("tracker_ref"), Some(&json!("OSC-42")));
        assert_eq!(p.get("commit_sha"), Some(&json!("abc123")));
    }

    #[test]
    fn ac18_linear_done_defers_archive() {
        with_lab(|| {
            let repo = find_repo_root().expect("repo");
            let persist = feat("fixture-lab-done-gate-lab");
            let persist = persist.as_str();
            let mut state = json!({});
            let out = capsule_feature_pbi_archive(
                &repo,
                &json!({ "persist_ref": persist }),
                &mut state,
            )
            .expect("archive");
            assert_eq!(out.get("archive_deferred"), Some(&json!(true)));
            assert_eq!(out.get("done_gate"), Some(&json!("linear")));
        });
    }

    #[test]
    fn ac18_linear_in_review_rejects() {
        with_lab(|| {
            let repo = find_repo_root().expect("repo");
            let persist = feat("fixture-lab-done-gate-lab-review");
            let persist = persist.as_str();
            let err = capsule_feature_pbi_archive(
                &repo,
                &json!({ "persist_ref": persist }),
                &mut json!({}),
            )
            .unwrap_err();
            assert!(err.contains("LAB-DONE-GATE-REVIEW"), "{err}");
            assert!(err.contains("DONE_GATE_LINEAR"));
        });
    }

    #[test]
    fn ac19_both_linear_down_fallback_git_archive() {
        with_lab(|| {
            let repo = find_repo_root().expect("repo");
            let pbi = repo.join("docs/todos/pending/PBI-TEST-DONE-GATE-FALLBACK.md");
            fs::write(
                &pbi,
                "---\ndocument_id: PBI-TEST-DG\ntitle: t\nstatus: pending\n---\n\n# t\n",
            )
            .unwrap();
            let mut state = json!({});
            let out = capsule_feature_pbi_archive(
                &repo,
                &json!({
                    "persist_ref": feat("fixture-lab-done-gate-lab-both"),
                    "related_todo": "docs/todos/pending/PBI-TEST-DONE-GATE-FALLBACK.md",
                }),
                &mut state,
            )
            .expect("archive");
            let _ = fs::remove_file(&pbi);
            let done = repo.join("docs/todos/done/PBI-TEST-DONE-GATE-FALLBACK.md");
            let _ = fs::remove_file(&done);
            assert_eq!(out.get("archived"), Some(&json!(true)));
            assert!(state.get("done_gate_warn").is_some());
        });
    }

    #[test]
    fn ac20_pre_push_reads_local_proof_without_network() {
        with_lab(|| {
            let repo = find_repo_root().expect("repo");
            let persist = feat("fixture-lab-done-gate-lab");
            let persist = persist.as_str();
            let err = pre_push_check(&repo, Some(persist)).unwrap_err();
            assert!(err.contains("LAB-PBI-CHILD-A"));
            write_tracker_done_proof(
                &repo,
                "LAB-PBI-CHILD-A",
                "deadbeef",
                &json!({ "state": "Done" }),
            )
            .unwrap();
            assert!(pre_push_check(&repo, Some(persist)).is_ok());
            let _ = fs::remove_file(proof_path(&repo, "LAB-PBI-CHILD-A"));
        });
    }

    #[test]
    fn ac17_git_still_requires_pbi_archived() {
        let repo = find_repo_root().expect("repo");
        let persist = feat("fixture-lab-ac17-git-pbi");
        let persist = persist.as_str();
        let persist_dir = repo.join(persist);
        struct RemoveFixtureDir(PathBuf);
        impl Drop for RemoveFixtureDir {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }
        fs::create_dir_all(&persist_dir).unwrap();
        let _fixture = RemoveFixtureDir(persist_dir.clone());
        let val = persist_dir.join("validacion.md");
        fs::write(
            &val,
            "---\nfeature_name: fixture-lab-ac17-git-pbi\nglobal: APTO\npbi_archived: false\nbranch: feat/x\n---\n\n# v\n",
        )
        .unwrap();
        let out = capsule_feature_pbi_archive(
            &repo,
            &json!({ "persist_ref": persist }),
            &mut json!({}),
        )
        .expect("archive");
        assert_eq!(
            out.get("reason").and_then(|v| v.as_str()),
            Some("pbi_archived != true")
        );
    }

    #[test]
    fn ac23_resolve_linear_gate_from_fixture_manifest() {
        let repo = find_repo_root().expect("repo");
        let g = resolve_done_gate(&repo, &feat("fixture-lab-done-gate-lab")).unwrap();
        assert_eq!(g, DoneGate::Linear);
    }

    fn write_core_linear_layout(repo: &Path, uuid: &str) {
        fs::create_dir_all(repo.join(".SddIA/projects")).unwrap();
        fs::write(
            repo.join(".SddIA/projects/core.md"),
            format!(
                "---\nid: core\nuuid: \"{uuid}\"\nproject_root: .\nmanifest_ref: .SddIA/project.md\ncodex_slug: codex-software-engineering\nstatus: active\n---\n\n# core\n"
            ),
        )
        .unwrap();
        let feat_root = PersistKind::Feature.canonical_root();
        let fix_root = PersistKind::Fix.canonical_root();
        fs::write(
            repo.join(".SddIA/project.md"),
            format!(
                "---\nid: core\nuuid: \"{uuid}\"\ngit_remote: https://example.invalid/core.git\ndefault_branch: main\ndelivery_mode: branch_pr\ncontract_version: \"1.3.0\"\ncodex_slug: codex-software-engineering\ntracker:\n  provider: linear\n  team_key: OSC\n  done_gate: linear\n  state_map:\n    backlog: Backlog\n    done: Done\ndocs_layout:\n  features: {feat_root}\n  fixes: {fix_root}\n  todos_pending: docs/todos/pending\n  todos_done: docs/todos/done\n---\n\n# core\n"
            ),
        )
        .unwrap();
        // Marcador mínimo de Core para project_slug_from_persist → "core".
        fs::create_dir_all(repo.join("SddIA")).unwrap();
        fs::write(repo.join("SddIA/CONSTITUTION_CORE.md"), "# x\n").unwrap();
    }

    #[test]
    fn resolve_core_linear_with_tracker_ref() {
        let _serial = crate::engine::eda_port::test_lab::ParallelLabGuard::acquire();
        // Quiere MOCK ausente (camino productivo); LabOutboundEnvGuard lo forzaría a "1".
        let prev_mock = std::env::var("SDDIA_LAB_MOCK_OUTBOUND").ok();
        std::env::remove_var("SDDIA_LAB_MOCK_OUTBOUND");
        struct RestoreMock(Option<String>);
        impl Drop for RestoreMock {
            fn drop(&mut self) {
                match self.0.take() {
                    Some(v) => std::env::set_var("SDDIA_LAB_MOCK_OUTBOUND", v),
                    None => std::env::remove_var("SDDIA_LAB_MOCK_OUTBOUND"),
                }
            }
        }
        let _restore = RestoreMock(prev_mock);
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let uuid = "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee";
        write_core_linear_layout(repo, uuid);
        let persist = feat("t-core-linear");
        let persist = persist.as_str();
        fs::create_dir_all(repo.join(persist)).unwrap();
        fs::write(
            repo.join(persist).join("objectives.md"),
            "---\nfeature_name: t\nproject_slug: core\ntracker_ref: OSC-999\n---\n\n# o\n",
        )
        .unwrap();
        let g = resolve_done_gate(repo, persist).unwrap();
        assert_eq!(g, DoneGate::Linear);
        let err = pre_push_check(repo, Some(persist)).unwrap_err();
        assert!(err.contains("DONE_GATE_LINEAR") || err.contains("OSC-999"), "{err}");
        write_tracker_done_proof(repo, "OSC-999", "deadbeef", &json!({ "state": "Done" })).unwrap();
        assert!(pre_push_check(repo, Some(persist)).is_ok());
    }

    #[test]
    fn resolve_core_degrades_without_tracker_ref() {
        let tmp = TempDir::new().unwrap();
        let repo = tmp.path();
        let uuid = "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee";
        write_core_linear_layout(repo, uuid);
        let persist = feat("t-core-no-tracker");
        let persist = persist.as_str();
        fs::create_dir_all(repo.join(persist)).unwrap();
        fs::write(
            repo.join(persist).join("objectives.md"),
            "---\nfeature_name: t\nproject_slug: core\n---\n\n# o\n",
        )
        .unwrap();
        let g = resolve_done_gate(repo, persist).unwrap();
        assert_eq!(g, DoneGate::Git);
        assert!(pre_push_check(repo, Some(persist)).is_ok());
    }

    #[test]
    fn di_other_projects_unchanged() {
        let repo = find_repo_root().expect("repo");
        let bx = project_binding::done_gate_for_inputs(
            &repo,
            &json!({ "project_slug": "barcelonaxplorer" }),
        );
        // Puede fallar si el checkout externo no existe en CI; solo asertar si resuelve.
        if let Ok(g) = bx {
            assert_ne!(g, DoneGate::Linear, "D-I: barcelonaxplorer no debe ser linear");
        }
        let both_fixture = project_binding::done_gate_for_inputs(
            &repo,
            &json!({ "project_slug": "lab-done-gate-both" }),
        )
        .expect("fixture lab-done-gate-both");
        assert_eq!(
            both_fixture,
            DoneGate::Linear,
            "fixture migrado: both → linear"
        );
        let td = TempDir::new().unwrap();
        let lab = td.path();
        fs::create_dir_all(lab.join(".SddIA/projects")).unwrap();
        fs::write(
            lab.join(".SddIA/projects/legacy-both.md"),
            "---\nid: legacy-both\nproject_root: \".\"\nmanifest_ref: .SddIA/project.md\n---\n",
        )
        .unwrap();
        fs::write(
            lab.join(".SddIA/project.md"),
            "---\ntracker:\n  provider: linear\n  team_key: LAB\n  done_gate: both\n  state_map:\n    done: Done\n---\n",
        )
        .unwrap();
        let both = project_binding::done_gate_for_inputs(
            lab,
            &json!({ "project_slug": "legacy-both" }),
        );
        assert!(both.is_err(), "done_gate both deja de ser legal");
        let core = project_binding::done_gate_for_inputs(&repo, &json!({ "project_slug": "core" }))
            .expect("core registrado");
        assert_eq!(core, DoneGate::Linear);
    }
}
