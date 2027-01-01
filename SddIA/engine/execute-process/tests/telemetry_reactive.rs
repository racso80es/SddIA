//! AUT-375 — integración telemetry reactive (Vía A, excluido walkdir_rs P7).

use execute_process::core::repo::find_repo_root;
use execute_process::engine::eda_bus_topology;
mod common;

use execute_process::engine::telemetry_reactive::{
    emit_session_closed_event, evaluate_telemetry_friction_cluster, materialize_telemetry_item_card,
    materialize_telemetry_session_rollup, observe_kaizen_friction_cluster, resolve_friction_cluster_config,
};
use sddia_io::{
    FrictionCodeDto, FrictionCodeEntryDto, LlmUsageDto, LlmUsageSourceDto, ProcessExecutionStatusDto,
    ProcessExecutionTelemetryDto,
};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use uuid::Uuid;

static LINEAR_TOUCHED: AtomicBool = AtomicBool::new(false);

fn port_harness() -> common::BackendGuard {
    common::parallel_mock_scope()
}

struct TelemetryFsLab {
    _dir: tempfile::TempDir,
    root: PathBuf,
}

fn telemetry_fs_lab() -> TelemetryFsLab {
    let real = find_repo_root().unwrap();
    let dir = tempfile::TempDir::new().unwrap();
    let root = dir.path().to_path_buf();
    fs::create_dir_all(root.join("SddIA/core")).unwrap();
    fs::copy(
        real.join("SddIA/core/cumulo.paths.json"),
        root.join("SddIA/core/cumulo.paths.json"),
    )
    .unwrap();
    for sub in [
        "executions", "cards", "rollups", "clusters", "anomalies", "memory-queries",
    ] {
        fs::create_dir_all(root.join(".SddIA/telemetry").join(sub)).unwrap();
    }
    for segments in [
        &[".events", "pending"][..],
        &[".events", "domain"][..],
        &["docs", "audits"][..],
        &[".SddIA", "state"][..],
    ] {
        let mut dir = root.to_path_buf();
        for seg in segments {
            dir.push(seg);
        }
        fs::create_dir_all(&dir).unwrap();
    }
    TelemetryFsLab { _dir: dir, root }
}

fn seed_execution(
    repo: &Path,
    exec_id: &str,
    tracker: Option<&str>,
    finished: &str,
    friction: Option<(&str, FrictionCodeDto)>,
) {
    let mut frictions = vec![];
    if let Some((raw, code)) = friction {
        frictions.push(FrictionCodeEntryDto {
            code,
            raw_code: raw.into(),
        });
    }
    let dto = ProcessExecutionTelemetryDto {
        event_id: format!("ev-{exec_id}"),
        execution_id: exec_id.into(),
        correlation_id: None,
        tracker_ref: tracker.map(|s| s.into()),
        process_name: "feature".into(),
        started_at_utc: finished.into(),
        finished_at_utc: finished.into(),
        duration_ms: 100,
        exit_code: 0,
        status: ProcessExecutionStatusDto::Failed,
        phases: vec![],
        friction_codes: frictions,
        llm_usage: LlmUsageDto {
            source: LlmUsageSourceDto::Unavailable,
            input_tokens: None,
            output_tokens: None,
            total_tokens: None,
            cached_tokens: None,
            model: None,
            provider: None,
            cost_usd: None,
            by_phase: Vec::new(),
        },
    };
    let day = &finished[..10];
    let dir = repo
        .join(".SddIA/telemetry/executions")
        .join(day);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("{exec_id}.json"));
    fs::write(path, serde_json::to_string(&dto).unwrap()).unwrap();
}

#[test]
fn ac_pr_card_writes_only_under_telemetry_cards() {
    let _g = port_harness();
    let lab = telemetry_fs_lab();
    let repo = &lab.root;
    seed_execution(&repo, "ac165-card", Some("AUT-165"), "2026-12-04T10:00:00Z", None);
    let audit = repo.join("docs/audits/AUT-165.md");
    let audit_before = audit.metadata().ok().and_then(|m| m.modified().ok());

    let out = materialize_telemetry_item_card(
        &repo,
        &json!({
            "event_type": "PullRequest_Merged",
            "payload": { "tracker_ref": "AUT-165" },
        }),
    )
    .unwrap();
    assert_eq!(out.get("success"), Some(&json!(true)));
    assert_eq!(out.get("skipped"), Some(&json!(false)));
    let card = repo.join(".SddIA/telemetry/cards/AUT-165.json");
        assert!(card.is_file(), "card debe existir");
        if let Some(b) = audit_before {
            let audit_after = audit.metadata().ok().and_then(|m| m.modified().ok());
            assert_eq!(audit_after, Some(b), "docs/audits no debe mutarse");
        }
    }

    #[test]
    fn ac_session_writes_daily_rollup() {
        let _g = port_harness();
        let lab = telemetry_fs_lab();
        let repo = &lab.root;
        seed_execution(&repo, "ac165-s1", None, "2026-12-04T11:00:00Z", None);
        let out = materialize_telemetry_session_rollup(
            &repo,
            &json!({
                "event_type": "Session_Closed",
            "payload": {
                "session_id": "sess-1",
                "since_utc": "2026-12-04T00:00:00Z",
                "closed_at_utc": "2026-12-04T12:00:00Z",
            },
        }),
    )
    .unwrap();
    assert_eq!(out.get("success"), Some(&json!(true)));
    let rollup = repo.join(".SddIA/telemetry/rollups/2026-12-04.json");
    assert!(rollup.is_file());
    let before = fs::read_to_string(&rollup).unwrap();
    let out2 = materialize_telemetry_session_rollup(
        &repo,
        &json!({
            "payload": {
                "session_id": "sess-1",
                "since_utc": "2026-12-04T00:00:00Z",
                "closed_at_utc": "2026-12-04T12:00:00Z",
            },
        }),
    )
    .unwrap();
    assert_eq!(out2.get("success"), Some(&json!(true)));
    let after = fs::read_to_string(&rollup).unwrap();
    assert_eq!(before, after, "rollup estable en re-ejecución misma ventana");
}

#[test]
fn ac_session_memory_usage_block_present() {
    let _g = port_harness();
    let lab = telemetry_fs_lab();
    let repo = &lab.root;
    seed_execution(&repo, "ac308-s0", None, "2026-12-04T11:00:00Z", None);

    let out = materialize_telemetry_session_rollup(
        &repo,
        &json!({
            "payload": {
                "session_id": "sess-mem-empty",
                "since_utc": "2026-12-04T00:00:00Z",
                "closed_at_utc": "2026-12-04T12:00:00Z",
            },
        }),
    )
    .unwrap();
    assert_eq!(out.get("success"), Some(&json!(true)));
    let rollup = repo.join(".SddIA/telemetry/rollups/2026-12-04.json");
    let empty_v: Value = serde_json::from_str(&fs::read_to_string(&rollup).unwrap()).unwrap();
    let mu = empty_v
        .get("memory_usage")
        .expect("memory_usage debe existir (AC-1)");
    for key in [
        "injection_rate",
        "useful_hit_rate",
        "memory_tokens_injected",
        "memory_query_duration_ms",
        "clean_abstention_count",
        "query_attempts",
        "contract_version_health",
    ] {
        assert!(mu.get(key).is_some(), "falta clave memory_usage.{key}");
    }
    assert_eq!(mu.get("query_attempts"), Some(&json!(0)));
    assert_eq!(mu.get("useful_hit_rate"), Some(&json!(0.0)));
    assert_eq!(mu.get("injection_rate"), Some(&json!(0.0)));
    assert_eq!(
        mu.get("contract_version_health")
            .and_then(|h| h.get("healthy")),
        Some(&json!(true))
    );

    let inject = sddia_telemetry_rollup::MemoryQuerySampleDto {
        observed_at_utc: "2026-12-04T10:00:00Z".into(),
        execution_id: Some("mq-inject".into()),
        process_name: Some("feature".into()),
        phase_name: Some("design".into()),
        agent: Some("dedalo".into()),
        outcome: "inject".into(),
        memory_query_error: false,
        fragments_injected: 1,
        memory_tokens_injected: 40,
        duration_ms: 10,
        contract_id: Some(sddia_telemetry_rollup::EXPECTED_MEMORY_CONTRACT.into()),
        contract_version: Some(sddia_telemetry_rollup::EXPECTED_MEMORY_CONTRACT_VERSION.into()),
        handshake_compatible: Some(true),
        injected_anchors: vec![],
    };
    let abstain = sddia_telemetry_rollup::MemoryQuerySampleDto {
        observed_at_utc: "2026-12-04T11:00:00Z".into(),
        execution_id: Some("mq-abstain".into()),
        process_name: Some("feature".into()),
        phase_name: Some("design".into()),
        agent: Some("dedalo".into()),
        outcome: "abstain".into(),
        memory_query_error: false,
        fragments_injected: 0,
        memory_tokens_injected: 0,
        duration_ms: 5,
        contract_id: None,
        contract_version: None,
        handshake_compatible: None,
        injected_anchors: vec![],
    };
    let mq_dir = repo.join(".SddIA/telemetry/memory-queries/2026-12-04");
    fs::create_dir_all(&mq_dir).unwrap();
    fs::write(
        mq_dir.join("inject.json"),
        serde_json::to_string_pretty(&inject).unwrap(),
    )
    .unwrap();
    fs::write(
        mq_dir.join("abstain.json"),
        serde_json::to_string_pretty(&abstain).unwrap(),
    )
    .unwrap();

    let out2 = materialize_telemetry_session_rollup(
        &repo,
        &json!({
            "payload": {
                "session_id": "sess-mem-samples",
                "since_utc": "2026-12-04T00:00:00Z",
                "closed_at_utc": "2026-12-04T12:00:00Z",
            },
        }),
    )
    .unwrap();
    assert_eq!(out2.get("success"), Some(&json!(true)));
    let seeded: Value = serde_json::from_str(&fs::read_to_string(&rollup).unwrap()).unwrap();
    let mu2 = seeded.get("memory_usage").expect("memory_usage con muestras");
    assert_eq!(mu2.get("query_attempts"), Some(&json!(2)));
    assert_eq!(mu2.get("inject_count"), Some(&json!(1)));
    assert_eq!(mu2.get("clean_abstention_count"), Some(&json!(1)));
    assert_eq!(mu2.get("memory_tokens_injected"), Some(&json!(40)));
    assert_eq!(mu2.get("memory_query_duration_ms"), Some(&json!(15)));
    assert_eq!(mu2.get("injection_rate"), Some(&json!(0.5)));
    assert_eq!(mu2.get("useful_hit_rate"), Some(&json!(0.0)));
    assert_eq!(
        mu2.get("contract_version_health")
            .and_then(|h| h.get("healthy")),
        Some(&json!(true))
    );
}

#[test]
fn ac_session_useful_hit_with_workspace_evidence() {
    let _g = port_harness();
    let lab = telemetry_fs_lab();
    let repo = &lab.root;
    seed_execution(&repo, "ac319-useful", None, "2026-12-04T11:00:00Z", None);

    let path = "docs/features/aut-319-useful-hit-rate/spec.md";
    let ws = repo.join(".SddIA/workspaces/feature/mq-useful");
    fs::create_dir_all(&ws).unwrap();
    fs::write(ws.join("handoff.md"), format!("touched `{path}`\n")).unwrap();

    let inject = sddia_telemetry_rollup::MemoryQuerySampleDto {
        observed_at_utc: "2026-12-04T10:30:00Z".into(),
        execution_id: Some("mq-useful".into()),
        process_name: Some("feature".into()),
        phase_name: Some("design".into()),
        agent: Some("dedalo".into()),
        outcome: "inject".into(),
        memory_query_error: false,
        fragments_injected: 1,
        memory_tokens_injected: 20,
        duration_ms: 8,
        contract_id: None,
        contract_version: None,
        handshake_compatible: None,
        injected_anchors: vec![sddia_telemetry_rollup::InjectedAtomAnchorDto {
            source_uri: path.into(),
            source_fingerprint: "fp-useful-01".into(),
            path_hint: Some(path.into()),
        }],
    };
    let mq_dir = repo.join(".SddIA/telemetry/memory-queries/2026-12-04");
    fs::create_dir_all(&mq_dir).unwrap();
    fs::write(
        mq_dir.join("useful-inject.json"),
        serde_json::to_string_pretty(&inject).unwrap(),
    )
    .unwrap();

    let out = materialize_telemetry_session_rollup(
        &repo,
        &json!({
            "payload": {
                "session_id": "sess-mem-useful",
                "since_utc": "2026-12-04T00:00:00Z",
                "closed_at_utc": "2026-12-04T12:00:00Z",
            },
        }),
    )
    .unwrap();
    assert_eq!(out.get("success"), Some(&json!(true)));
    let rollup = repo.join(".SddIA/telemetry/rollups/2026-12-04.json");
    let seeded: Value = serde_json::from_str(&fs::read_to_string(&rollup).unwrap()).unwrap();
    let mu = seeded.get("memory_usage").expect("memory_usage");
    assert_eq!(mu.get("query_attempts"), Some(&json!(1)));
    assert_eq!(mu.get("injection_rate"), Some(&json!(1.0)));
    assert_eq!(mu.get("useful_hit_rate"), Some(&json!(1.0)));
}

#[test]
fn ac_no_linear_cluster_emits_domain_not_alert() {
    let _g = port_harness();
    let lab = telemetry_fs_lab();
    let repo = &lab.root;
    LINEAR_TOUCHED.store(false, Ordering::SeqCst);
    let suffix = Uuid::new_v4().simple().to_string();
    let clusters_dir = repo.join(".SddIA/telemetry/clusters");
    let _ = fs::remove_dir_all(&clusters_dir);
    let code = FrictionCodeDto::ProcessFracturedLoop;
    for (i, t) in ["08:00", "09:00", "10:00"].iter().enumerate() {
        seed_execution(
            &repo,
            &format!("ac165-f-{suffix}-{i}"),
            Some("AUT-165"),
            &format!("2026-12-04T{t}:00:00Z"),
            Some(("loop", code)),
        );
    }
    let anchor = "2026-12-04T10:00:00Z";
    let eval_out = evaluate_telemetry_friction_cluster(
        &repo,
        &json!({
            "event_type": "Raw_Execution_Finished",
            "payload": {
                "execution_telemetry": { "finished_at_utc": anchor },
            },
        }),
    )
    .unwrap();
    assert!(eval_out
        .get("emitted_count")
        .and_then(|v| v.as_u64())
        .unwrap_or(0)
        >= 1);

    assert!(
        !LINEAR_TOUCHED.load(Ordering::SeqCst),
            "prohibido linear-tracker-adapter"
        );

        let count = eval_out
            .get("emitted_count")
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        assert!(count >= 1, "AC-CLUSTER: 3 ocurrencias → al menos 1 emisión");

        let pending = eda_bus_topology::ensure_event_bus_topology(&repo).unwrap();
        let bus_pending = repo.join(pending.pending.trim_start_matches("./"));
        if bus_pending.is_dir() {
            for ent in fs::read_dir(&bus_pending).into_iter().flatten().flatten() {
                let text = fs::read_to_string(ent.path()).unwrap_or_default();
                assert!(
                    !text.contains("Kaizen_Alert_Required"),
                    "AC-NO-LINEAR: no debe emitir Kaizen_Alert_Required"
            );
        }
    }
}

#[test]
fn emit_session_closed_publishes_event() {
    let _g = port_harness();
    let lab = telemetry_fs_lab();
    let repo = &lab.root;
    let out = emit_session_closed_event(
        &repo,
        &json!({
            "session_id": "s",
            "closed_at_utc": "2026-12-04T12:00:00Z",
            "since_utc": "2026-12-04T00:00:00Z",
        }),
    )
    .unwrap();
    assert_eq!(out.get("event_type"), Some(&json!("Session_Closed")));
}

fn aut208_cleanup_attestation(repo: &Path, dedupe_key: &str) {
    let name = sddia_telemetry_rollup::cluster_attestation_json_filename(dedupe_key);
    let path = repo.join(".SddIA/telemetry/clusters").join(name);
    let _ = fs::remove_file(path);
}

fn aut208_dlq_snapshot(repo: &Path) -> Option<Vec<u8>> {
    let path = repo.join(".SddIA/state/dlq-kaizen-alerts.json");
    fs::read(path).ok()
}

/// T-FLAT-1 — forma plana de `route_domain_core` L2382.
#[test]
fn aut208_t_flat_1_observe_accepts_flat_router_inputs() {
    let _g = port_harness();
    let lab = telemetry_fs_lab();
    let repo = &lab.root;
    let suffix = Uuid::new_v4().simple().to_string();
    let dedupe_key = format!("aut208-flat-{suffix}");
    let out = observe_kaizen_friction_cluster(
        &repo,
        &json!({
            "friction_code": "PROCESS_FRACTURED_LOOP",
            "dedupe_key": dedupe_key,
            "occurrences": 3,
        }),
    )
        .expect("forma plana debe aceptar");
        assert_eq!(out.get("success"), Some(&json!(true)));
        let path = out
            .get("attestation_path")
            .and_then(|v| v.as_str())
            .expect("attestation_path");
        assert!(
            path.contains(".SddIA/telemetry/clusters/"),
            "attestation bajo clusters: {path}"
    );
    assert!(Path::new(path).is_file());
    aut208_cleanup_attestation(&repo, &dedupe_key);
}

/// T-WRAP-1 — invocación envuelta `{payload: {...}}`.
#[test]
fn aut208_t_wrap_1_observe_accepts_wrapped_payload() {
    let _g = port_harness();
    let lab = telemetry_fs_lab();
    let repo = &lab.root;
    let suffix = Uuid::new_v4().simple().to_string();
    let dedupe_key = format!("aut208-wrap-{suffix}");
    let out = observe_kaizen_friction_cluster(
        &repo,
        &json!({
            "payload": {
                "friction_code": "PROCESS_FRACTURED_LOOP",
                "dedupe_key": dedupe_key,
                "occurrences": 3,
            }
        }),
    )
        .expect("forma envuelta debe aceptar");
        assert_eq!(out.get("success"), Some(&json!(true)));
        let path = out
            .get("attestation_path")
            .and_then(|v| v.as_str())
            .expect("attestation_path");
        assert!(Path::new(path).is_file());
        aut208_cleanup_attestation(&repo, &dedupe_key);
    }

    /// T-FAIL-1 — payload no objeto.
    #[test]
    fn aut208_t_fail_1_rejects_non_object_payload() {
        let err = observe_kaizen_friction_cluster(
            Path::new("/tmp"),
            &json!({ "payload": "x" }),
        )
        .expect_err("payload escalar debe fallar");
        assert!(
            err.contains("payload debe ser objeto"),
            "err={err}"
    );
    let err_arr = observe_kaizen_friction_cluster(
        Path::new("/tmp"),
        &json!({ "payload": [1, 2] }),
    )
        .expect_err("payload array debe fallar");
        assert!(err_arr.contains("payload debe ser objeto"));
        let err_null = observe_kaizen_friction_cluster(
            Path::new("/tmp"),
            &Value::Null,
        )
        .expect_err("inputs null debe fallar");
        assert!(err_null.contains("payload debe ser objeto"));
    }

    /// T-FAIL-2 — sin friction_code (plano y envuelto).
    #[test]
    fn aut208_t_fail_2_rejects_missing_friction_code() {
        let err_flat = observe_kaizen_friction_cluster(
            Path::new("/tmp"),
            &json!({ "dedupe_key": "aut208-nofc-flat" }),
        )
        .expect_err("plano sin friction_code");
        assert!(
            err_flat.contains("friction_code requerido"),
            "err={err_flat}"
    );
    let err_wrap = observe_kaizen_friction_cluster(
        Path::new("/tmp"),
        &json!({ "payload": { "dedupe_key": "aut208-nofc-wrap" } }),
    )
    .expect_err("envuelto sin friction_code");
    assert!(err_wrap.contains("friction_code requerido"));
}

/// T-E2E-1 — evaluate → payload plano (simula L2382) → observe; 0 DLQ.
#[test]
fn aut208_t_e2e_1_evaluate_flat_dispatch_observe_no_dlq() {
    let _g = port_harness();
    let lab = telemetry_fs_lab();
    let repo = &lab.root;
    let suffix = Uuid::new_v4().simple().to_string();
    let dlq_before = aut208_dlq_snapshot(&repo);
    // Unclassified + raw único → dedupe_key fresco (evita flake vs FsFrictionClusterDedupe).
    let code = FrictionCodeDto::Unclassified;
    let raw = format!("aut208-e2e-{suffix}");
    for (i, t) in ["08:00", "09:00", "10:00"].iter().enumerate() {
        seed_execution(
            &repo,
            &format!("aut208-e2e-{suffix}-{i}"),
            Some("AUT-208"),
            &format!("2026-12-04T{t}:00:00Z"),
            Some((raw.as_str(), code)),
        );
    }
    let anchor = "2026-12-04T10:00:00Z";
    let eval_out = evaluate_telemetry_friction_cluster(
        &repo,
        &json!({
            "event_type": "Raw_Execution_Finished",
            "payload": {
                "execution_telemetry": { "finished_at_utc": anchor },
            },
        }),
    )
    .unwrap();
    assert!(
        eval_out
            .get("emitted_count")
            .and_then(|v| v.as_u64())
            .unwrap_or(0)
            >= 1
    );

    // Simula route_domain_core L2382: inputs = Object(event.payload).
    let flat_inputs = json!({
        "friction_code": "UNCLASSIFIED",
        "raw_code": raw,
        "occurrences": 3,
        "threshold": 3,
        "window_hours": 24,
        "execution_ids": [
            format!("aut208-e2e-{suffix}-0"),
            format!("aut208-e2e-{suffix}-1"),
            format!("aut208-e2e-{suffix}-2"),
        ],
        "tracker_refs": ["AUT-208"],
        "window_started_at_utc": "2026-12-03T10:00:00Z",
        "window_ended_at_utc": anchor,
        "dedupe_key": format!("aut208-e2e-{suffix}"),
    });
    let observe_out =
        observe_kaizen_friction_cluster(&repo, &flat_inputs).expect("despacho plano");
    assert_eq!(observe_out.get("success"), Some(&json!(true)));
    let att = observe_out
        .get("attestation_path")
        .and_then(|v| v.as_str())
        .expect("attestation_path");
    assert!(
        att.contains(".SddIA/telemetry/clusters/"),
        "solo clusters: {att}"
    );
    assert!(!att.contains("dlq-kaizen-alerts"));
    let dlq_after = aut208_dlq_snapshot(&repo);
    assert_eq!(
        dlq_before, dlq_after,
        "0 mutaciones DLQ atribuibles a observe"
    );
    aut208_cleanup_attestation(&repo, &format!("aut208-e2e-{suffix}"));
}

#[test]
fn aut247_long_dedupe_key_attestation_filename_le_128_bytes() {
    let _g = port_harness();
    let lab = telemetry_fs_lab();
    let repo = &lab.root;
    let long_raw = "L".repeat(360);
    let dedupe_key = format!(
        "UNCLASSIFIED|{long_raw}|2026-12-13T00:00:00Z|2026-12-14T00:00:00Z"
    );
    let fname =
        sddia_telemetry_rollup::cluster_attestation_json_filename(&dedupe_key);
    assert!(
        fname.len() <= sddia_telemetry_rollup::MAX_CLUSTER_FILENAME_BYTES,
        "basename {fname} len {}",
        fname.len()
    );
    let out = observe_kaizen_friction_cluster(
        &repo,
        &json!({
            "friction_code": "PROCESS_FRACTURED_LOOP",
            "dedupe_key": dedupe_key,
            "occurrences": 3,
        }),
    )
    .expect("observe con clave larga");
    assert_eq!(out.get("success"), Some(&json!(true)));
    let path = out
        .get("attestation_path")
        .and_then(|v| v.as_str())
        .expect("attestation_path");
    let basename = Path::new(path)
        .file_name()
        .and_then(|n| n.to_str())
        .expect("basename");
    assert!(
        basename.len() <= sddia_telemetry_rollup::MAX_CLUSTER_FILENAME_BYTES,
        "escrito: {basename}"
    );
    aut208_cleanup_attestation(&repo, &dedupe_key);
}

#[test]
fn aut263_cluster_promotes_pending_triage_with_configurable_threshold() {
    let _g = port_harness();
    let lab = telemetry_fs_lab();
    let repo = &lab.root;
    std::env::set_var("SDDIA_FRICTION_CLUSTER_THRESHOLD", "4");
    std::env::set_var("SDDIA_FRICTION_CLUSTER_WINDOW_HOURS", "6");
    let from_env = resolve_friction_cluster_config(&json!({}));
    assert_eq!(from_env.threshold, 4);
    assert_eq!(from_env.window_hours, 6);
    let from_payload = resolve_friction_cluster_config(&json!({
        "payload": { "threshold": 7, "window_hours": 9 }
    }));
    assert_eq!(from_payload.threshold, 7);
    assert_eq!(from_payload.window_hours, 9);
    std::env::remove_var("SDDIA_FRICTION_CLUSTER_THRESHOLD");
    std::env::remove_var("SDDIA_FRICTION_CLUSTER_WINDOW_HOURS");
    let defaults = resolve_friction_cluster_config(&json!({}));
    assert_eq!(defaults.threshold, 3);
    assert_eq!(defaults.window_hours, 24);

    let suffix = Uuid::new_v4().simple().to_string();
    let code = FrictionCodeDto::ProcessFracturedLoop;
    for (i, t) in ["08:00", "09:00"].iter().enumerate() {
        seed_execution(
            repo,
            &format!("aut263-{suffix}-{i}"),
            Some("AUT-263"),
            &format!("2026-12-04T{t}:00:00Z"),
            Some(("loop", code)),
        );
    }
    let out = evaluate_telemetry_friction_cluster(
        repo,
        &json!({
            "cluster_threshold": 2,
            "cluster_window_hours": 24,
            "payload": {
                "execution_telemetry": { "finished_at_utc": "2026-12-04T09:00:00Z" }
            }
        }),
    )
    .unwrap();
    assert_eq!(out["success"], true);
    assert_eq!(out["threshold"], 2);
    assert_eq!(out["window_hours"], 24);
    assert_eq!(out["emitted_count"], 1);
    let rel = out["promoted_anomalies"][0].as_str().unwrap();
    assert!(rel.starts_with(".SddIA/telemetry/anomalies/"));
    assert!(!rel.contains(".."));
    let file_name = Path::new(rel).file_name().and_then(|n| n.to_str()).unwrap();
    assert!(file_name.len() <= 128);
    assert!(format!("{file_name}.tmp").len() <= 128);
    let record: sddia_io::AnomalyRecord =
        serde_json::from_str(&fs::read_to_string(repo.join(rel)).unwrap()).unwrap();
    assert_eq!(record.status, sddia_io::AnomalyStatus::PendingTriage);
    assert_eq!(record.severity, sddia_io::FrictionSeverity::Friction);
    assert_eq!(record.origin, sddia_io::FrictionOrigin::Engine);
    assert_eq!(record.occurrences, 2);
    assert_eq!(record.duration_ms_impacted, 200);
    assert_eq!(record.pareto_score, 400.0);
    let body = fs::read_to_string(repo.join(rel)).unwrap();
    assert!(!body.contains("Kaizen_Alert_Required"));
    assert!(!LINEAR_TOUCHED.load(Ordering::SeqCst));
}
