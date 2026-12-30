//! Oráculos O-* de spec §9.

use crate::canal1::{Canal1Outcome, Canal1Source, CANAL1_SUBCOMMANDS, FakeCanal1};
use crate::error::AuditKitError;
use crate::ops::{GitCommitStatDto, GitFileStatDto, PersistRequest, ProducerDto, SnapshotRequest};
use crate::persist::run_persist;
use crate::run;
use crate::snapshot::run_snapshot;
use crate::store::{LocalAuditDualStore, AUDITS_ROOT};
use crate::validate_meta;
use crate::Deps;
use sddia_audit_contracts::derived::{AuditReportDerived, SeverityCounts};
use sddia_audit_contracts::enums::AuditVerdict;
use sddia_audit_contracts::git_sha40::GitSha40;
use sddia_audit_contracts::{AuditReportComputer, AUDIT_REPORT_KIND_ID};
use sddia_core::ports::cycle_artifact_store::{
    ArtifactIdentity, ArtifactProducer, DualArtifactStore, DualLocator, DualPatchStateRequest,
    DualSealRequest, DualWriteRequest, InMemoryCycleArtifactStore,
};
use sddia_core::primitives::{ArtifactKind, RelRepoPath};
use serde_json::{json, Value};
use std::sync::atomic::Ordering;
use std::sync::Arc;

const SHA40: &str = "0123456789abcdef0123456789abcdef01234567";

fn meta_ok() -> Value {
    json!({
        "meta": { "schemaVersion": "2.0", "entityKind": "tool", "entityId": "sddia-audit-kit" },
    })
}

fn minimal_payload() -> Value {
    json!({
        "schema_version": "1.0.0",
        "audit_kind": "system_deep_audit",
        "profile_or_initiative": "red-team-security",
        "base_head_sha": SHA40,
        "findings": [],
        "pbi_candidates": [],
        "unverified_gaps": []
    })
}

fn temp_store_base() -> std::path::PathBuf {
    use std::sync::atomic::{AtomicU64, Ordering};
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let n = SEQ.fetch_add(1, Ordering::SeqCst);
    std::env::temp_dir().join(format!("sddia-audit-kit-{}-{n}", std::process::id()))
}

fn sha() -> GitSha40 {
    GitSha40::parse(SHA40).unwrap()
}

#[test]
fn meta_absent_fails() {
    let r = validate_meta(&json!({}));
    assert!(matches!(r, Err(AuditKitError::MetaInvalid(_))));
}

#[test]
fn meta_wrong_entity_id_fails() {
    let mut m = meta_ok();
    m["meta"]["entityId"] = json!("other");
    assert!(matches!(
        validate_meta(&m),
        Err(AuditKitError::MetaInvalid(_))
    ));
}

#[test]
fn unknown_op_rejected_without_side_effects() {
    let fake = Arc::new(FakeCanal1 {
        calls: Default::default(),
        gap_subs: vec![],
    });
    let deps = Deps {
        canal1: fake.clone(),
        store_base: temp_store_base(),
    };
    let mut root = meta_ok();
    root["request"] = json!({ "op": "nope" });
    assert!(run(&root, &deps).is_err());
    assert_eq!(fake.calls.load(Ordering::SeqCst), 0);
}

#[test]
fn extra_field_rejected() {
    let fake = Arc::new(FakeCanal1 {
        calls: Default::default(),
        gap_subs: vec![],
    });
    let deps = Deps {
        canal1: fake,
        store_base: temp_store_base(),
    };
    let mut root = meta_ok();
    root["request"] = json!({ "op": "snapshot", "as_of": "2026-12-30T17:00:00Z", "window_days": 1, "extra": true });
    assert!(run(&root, &deps).is_err());
    let mut root2 = meta_ok();
    root2["request"] = json!({
        "op": "persist", "execution_id": "x", "as_of": "2026-12-30T17:00:00Z",
        "producer": { "agent": "a", "execution_id": "x" },
        "payload": minimal_payload(), "narrative_md": "n", "bogus": 1
    });
    assert!(run(&root2, &deps).is_err());
}

#[test]
fn manifest_deps_closed() {
    let toml = include_str!("../Cargo.toml");
    assert!(toml.contains("sddia-audit-contracts"));
    assert!(toml.contains("sddia-core"));
    assert!(toml.contains("sddia-io"));
    assert!(!toml.contains("[dev-dependencies]"));
    for bad in [
        "sw-cycle-persist", "execute-process", "sddia-qa", "regex", "chrono", "tokio", "ureq",
        "lancedb", "arrow",
    ] {
        assert!(!toml.contains(bad), "dep prohibida: {bad}");
    }
}

#[test]
fn snapshot_aggregates_seven_subcommands() {
    struct Spy {
        last_args: std::sync::Mutex<Vec<String>>,
        inner: FakeCanal1,
    }
    impl Canal1Source for Spy {
        fn run(&self, sub: &str, args: &[String]) -> Canal1Outcome {
            if sub == "telemetry-rollup" {
                *self.last_args.lock().unwrap() = args.to_vec();
            }
            self.inner.run(sub, args)
        }
    }
    let spy = Arc::new(Spy {
        last_args: Default::default(),
        inner: FakeCanal1 {
            calls: Default::default(),
            gap_subs: vec![],
        },
    });
    let out = run_snapshot(
        SnapshotRequest {
            as_of: "2026-12-30T17:00:00Z".into(),
            window_days: 30,
            scope_paths: vec![],
            git_log_stat: None,
        },
        &crate::snapshot::SnapshotDeps {
            canal1: spy.clone(),
        },
    )
    .unwrap();
    let c1 = out["canal1"].as_object().unwrap();
    assert_eq!(c1.len(), CANAL1_SUBCOMMANDS.len());
    let args = spy.last_args.lock().unwrap().clone();
    assert!(args.contains(&"--since".to_string()));
    assert!(args.contains(&"--until".to_string()));
}

#[test]
fn snapshot_da2_and_secrets_zero() {
    #[cfg(test)]
    fn host_h() -> String {
        format!("/{}ome/", "h")
    }
    #[cfg(test)]
    fn host_u() -> String {
        format!("/{}sers/", "U")
    }
    let home = format!("{}x/repo", host_h());
    let users = format!("{}y/repo", host_u());
    let win_drive = format!("{}\\w", "C:");
    let tilde_path = "~/z";
    let leak_line = format!(
        "{home} TOKEN=secret Bearer abcdefghijklmnop Basic dXNlcjpwYXNz API_KEY=<redacted> SECRET=tail {tilde_path} {win_drive} ghp_12345678901234567890123456789012 postgres://u:p@h redis://x:y@z2"
    );
    struct BodyCanal {
        leak: String,
    }
    impl Canal1Source for BodyCanal {
        fn run(&self, _: &str, _: &[String]) -> Canal1Outcome {
            Canal1Outcome::Ok {
                exit_code: 0,
                body: json!({ "leak": self.leak }),
            }
        }
    }
    let out = run_snapshot(
        SnapshotRequest {
            as_of: "2026-12-30T17:00:00Z".into(),
            window_days: 1,
            scope_paths: vec![],
            git_log_stat: Some(vec![GitCommitStatDto {
                sha: sha(),
                committed_at: "2026-12-30T16:00:00Z".into(),
                subject: "s".into(),
                files: vec![GitFileStatDto {
                    path: format!("{users}z"),
                    insertions: 1,
                    deletions: 0,
                }],
            }]),
        },
        &crate::snapshot::SnapshotDeps {
            canal1: Arc::new(BodyCanal {
                leak: leak_line,
            }),
        },
    )
    .unwrap();
    let s = serde_json::to_string(&out).unwrap();
    assert!(!s.contains(&host_h()));
    assert!(!s.contains(&host_u()));
    assert!(!s.contains("TOKEN=secret"));
    assert!(!s.contains("abcdefghijklmnop"));
    assert!(!s.contains("dXNlcjpwYXNz"));
    assert!(!s.contains("SECRET=tail"));
    assert!(!s.contains("ghp_12345678901234567890123456789012"));
    assert!(!s.contains("u:p@"));
    assert!(!s.contains("x:y@"));
    assert!(!s.contains(tilde_path));
    assert!(!s.contains(&win_drive));
}

#[test]
fn snapshot_gaps_declared() {
    let fake = Arc::new(FakeCanal1 {
        calls: Default::default(),
        gap_subs: vec![
            "runtime-concurrency-status".into(),
            "telemetry-rollup".into(),
        ],
    });
    let out = run_snapshot(
        SnapshotRequest {
            as_of: "2026-12-30T17:00:00Z".into(),
            window_days: 1,
            scope_paths: vec![],
            git_log_stat: None,
        },
        &crate::snapshot::SnapshotDeps { canal1: fake },
    )
    .unwrap();
    let gaps = out["unverified_gaps"].as_array().unwrap();
    assert_eq!(gaps.len(), 3);
}

#[test]
fn snapshot_deterministic() {
    let fake = Arc::new(FakeCanal1 {
        calls: Default::default(),
        gap_subs: vec![],
    });
    let req = SnapshotRequest {
        as_of: "2026-12-30T17:00:00Z".into(),
        window_days: 2,
        scope_paths: vec![],
        git_log_stat: Some(vec![
            GitCommitStatDto {
                sha: sha(),
                committed_at: "2026-12-29T12:00:00Z".into(),
                subject: "b".into(),
                files: vec![],
            },
            GitCommitStatDto {
                sha: sha(),
                committed_at: "2026-12-28T12:00:00Z".into(),
                subject: "a".into(),
                files: vec![],
            },
        ]),
    };
    let deps = crate::snapshot::SnapshotDeps {
        canal1: fake.clone(),
    };
    let a = serde_json::to_vec(&run_snapshot(req.clone(), &deps).unwrap()).unwrap();
    let mut req2 = req;
    req2.git_log_stat.as_mut().unwrap().reverse();
    let b = serde_json::to_vec(&run_snapshot(req2, &deps).unwrap()).unwrap();
    assert_eq!(a, b);
}

#[test]
fn persist_happy_path_pair_in_audits() {
    let base = temp_store_base();
    let exec = "smoke-exec-1";
    let r = run_persist(
        PersistRequest {
            execution_id: exec.into(),
            as_of: "2026-12-30T17:00:00Z".into(),
            producer: ProducerDto {
                agent: "tekton".into(),
                execution_id: exec.into(),
            },
            payload: minimal_payload(),
            narrative_md: "# audit\n".into(),
            derived: None,
        },
        base.clone(),
    )
    .unwrap();
    let jp = base.join(r["json_path"].as_str().unwrap());
    assert!(jp.is_file());
    let raw = std::fs::read_to_string(&jp).unwrap();
    assert!(!raw.contains("narrative_md"));
    let _ = std::fs::remove_dir_all(base);
}

#[test]
fn persist_derived_mismatch_writes_nothing() {
    let base = temp_store_base();
    let exec = "dm1";
    let bad = AuditReportDerived {
        counts_by_severity: SeverityCounts {
            critical: 0,
            high: 0,
            medium: 0,
            low: 0,
        },
        total_findings: 9,
        verdict: AuditVerdict::AuditOk,
    };
    let err = run_persist(
        PersistRequest {
            execution_id: exec.into(),
            as_of: "2026-12-30T17:00:00Z".into(),
            producer: ProducerDto {
                agent: "a".into(),
                execution_id: exec.into(),
            },
            payload: minimal_payload(),
            narrative_md: "n".into(),
            derived: Some(bad),
        },
        base.clone(),
    )
    .unwrap_err();
    assert!(matches!(err, AuditKitError::DerivedMismatch(_)));
    assert!(!base.join(".SddIA").exists());
    let _ = std::fs::remove_dir_all(base);
}

#[test]
fn persist_invalid_payload_writes_nothing() {
    let base = temp_store_base();
    let mut p = minimal_payload();
    p["narrative_md"] = json!("x");
    let err = run_persist(
        PersistRequest {
            execution_id: "x".into(),
            as_of: "2026-12-30T17:00:00Z".into(),
            producer: ProducerDto {
                agent: "a".into(),
                execution_id: "x".into(),
            },
            payload: p,
            narrative_md: "n".into(),
            derived: None,
        },
        base.clone(),
    )
    .unwrap_err();
    assert!(matches!(err, AuditKitError::PayloadInvalid(_)));
    let _ = std::fs::remove_dir_all(base);
}

#[test]
fn store_rejects_locator_outside_audits() {
    let store = LocalAuditDualStore::new(temp_store_base());
    let bad = DualLocator {
        directory: RelRepoPath::parse("docs/x").unwrap(),
        kind: ArtifactKind::parse(AUDIT_REPORT_KIND_ID, true).unwrap(),
        base_name: "audit-report".into(),
    };
    assert!(store.guard_locator(&bad).is_err());
}

#[test]
fn pair_atomicity_no_json_without_md() {
    let base = temp_store_base();
    let store = LocalAuditDualStore::new(base.clone());
    let exec = "atomic1";
    let dir = RelRepoPath::parse(&format!("{AUDITS_ROOT}/2026-12/{exec}")).unwrap();
    let loc = DualLocator {
        directory: dir,
        kind: ArtifactKind::parse(AUDIT_REPORT_KIND_ID, true).unwrap(),
        base_name: "audit-report".into(),
    };
    let json_p = base.join(format!("{AUDITS_ROOT}/2026-12/{exec}/audit-report.json"));
    std::fs::create_dir_all(json_p.parent().unwrap()).unwrap();
    std::fs::create_dir(&json_p).unwrap();
    let req = DualWriteRequest {
        locator: loc,
        payload: minimal_payload(),
        narrative_md: "md".into(),
        identity: ArtifactIdentity {
            artifact_id: format!("{AUDITS_ROOT}/2026-12/{exec}/audit-report"),
            kind: ArtifactKind::parse(AUDIT_REPORT_KIND_ID, true).unwrap(),
        },
        producer: ArtifactProducer {
            agent: "a".into(),
            execution_id: exec.into(),
        },
    };
    let err = store
        .write_audit(req, &AuditReportComputer)
        .unwrap_err()
        .to_string();
    assert!(err.contains("rollback:"));
    let _ = std::fs::remove_dir_all(base);
}

#[test]
fn persist_idempotent_same_input() {
    let base = temp_store_base();
    let exec = "idem1";
    let pr = PersistRequest {
        execution_id: exec.into(),
        as_of: "2026-12-30T17:00:00Z".into(),
        producer: ProducerDto {
            agent: "a".into(),
            execution_id: exec.into(),
        },
        payload: minimal_payload(),
        narrative_md: "same".into(),
        derived: None,
    };
    let _ = run_persist(pr.clone(), base.clone()).unwrap();
    let r2 = run_persist(pr, base.clone()).unwrap();
    assert_eq!(r2["idempotent"], true);
    let _ = std::fs::remove_dir_all(base);
}

#[test]
fn persist_conflict_on_different_narrative() {
    let base = temp_store_base();
    let exec = "conf1";
    let pr = PersistRequest {
        execution_id: exec.into(),
        as_of: "2026-12-30T17:00:00Z".into(),
        producer: ProducerDto {
            agent: "a".into(),
            execution_id: exec.into(),
        },
        payload: minimal_payload(),
        narrative_md: "one".into(),
        derived: None,
    };
    run_persist(pr, base.clone()).unwrap();
    let err = run_persist(
        PersistRequest {
            execution_id: exec.into(),
            as_of: "2026-12-30T17:00:00Z".into(),
            producer: ProducerDto {
                agent: "a".into(),
                execution_id: exec.into(),
            },
            payload: minimal_payload(),
            narrative_md: "two".into(),
            derived: None,
        },
        base.clone(),
    )
    .unwrap_err();
    assert!(matches!(err, AuditKitError::PairConflict(_)));
    let _ = std::fs::remove_dir_all(base);
}

#[test]
fn state_sha256_parity_with_core_in_memory() {
    let exec = "parity1";
    let dir = RelRepoPath::parse(&format!("{AUDITS_ROOT}/2026-12/{exec}")).unwrap();
    let kind = ArtifactKind::parse(AUDIT_REPORT_KIND_ID, true).unwrap();
    let loc = DualLocator {
        directory: dir.clone(),
        kind: kind.clone(),
        base_name: "audit-report".into(),
    };
    let req = DualWriteRequest {
        locator: loc.clone(),
        payload: minimal_payload(),
        narrative_md: "md".into(),
        identity: ArtifactIdentity {
            artifact_id: format!("{AUDITS_ROOT}/2026-12/{exec}/audit-report"),
            kind: kind.clone(),
        },
        producer: ArtifactProducer {
            agent: "a".into(),
            execution_id: exec.into(),
        },
    };
    let mem = InMemoryCycleArtifactStore::new();
    let disk = LocalAuditDualStore::new(temp_store_base());
    let c = AuditReportComputer;
    let m = mem.write(req.clone(), &c).unwrap();
    let d = disk.write_audit(req, &c).unwrap();
    assert_eq!(
        m.envelope.integrity.state_sha256.as_str(),
        d.result.envelope.integrity.state_sha256.as_str()
    );
    let _ = std::fs::remove_dir_all(disk.base);
}

#[test]
fn patch_state_and_seal_rejected() {
    let store = LocalAuditDualStore::new(temp_store_base());
    let loc = DualLocator {
        directory: RelRepoPath::parse(&format!("{AUDITS_ROOT}/2026-12/x")).unwrap(),
        kind: ArtifactKind::parse(AUDIT_REPORT_KIND_ID, true).unwrap(),
        base_name: "audit-report".into(),
    };
    assert!(store
        .patch_state(
            DualPatchStateRequest {
                locator: loc.clone(),
                payload: minimal_payload(),
                producer: ArtifactProducer {
                    agent: "a".into(),
                    execution_id: "x".into(),
                },
            },
            &AuditReportComputer,
        )
        .is_err());
    assert!(store
        .seal(
            DualSealRequest {
                locator: loc,
                sealer: "s".into(),
                sealed_at: sddia_core::primitives::Rfc3339Timestamp::parse("2026-12-30T17:00:00Z")
                    .unwrap(),
            },
        )
        .is_err());
}

#[test]
fn path_components_within_ecryptfs_budget() {
    let exec = "a".repeat(64);
    let loc = DualLocator {
        directory: RelRepoPath::parse(&format!("{AUDITS_ROOT}/2026-12/{exec}")).unwrap(),
        kind: ArtifactKind::parse(AUDIT_REPORT_KIND_ID, true).unwrap(),
        base_name: "audit-report".into(),
    };
    let store = LocalAuditDualStore::new(temp_store_base());
    assert!(store.guard_locator(&loc).is_ok());
}

#[test]
fn no_system_clock_in_sources() {
    let files = [
        include_str!("main.rs"),
        include_str!("lib.rs"),
        include_str!("ops.rs"),
        include_str!("error.rs"),
        include_str!("clock.rs"),
        include_str!("sanitize.rs"),
        include_str!("git_window.rs"),
        include_str!("snapshot.rs"),
        include_str!("store.rs"),
        include_str!("persist.rs"),
    ];
    for f in files {
        assert!(!f.contains("SystemTime"));
        assert!(!f.contains("UNIX_EPOCH"));
        assert!(!f.contains("::now("));
    }
}

#[test]
fn no_git_process_in_sources() {
    let canal1 = include_str!("canal1.rs");
    let others = concat!(
        include_str!("main.rs"),
        include_str!("lib.rs"),
        include_str!("snapshot.rs"),
        include_str!("persist.rs"),
        include_str!("store.rs"),
    );
    assert!(canal1.contains("Command::new"));
    assert!(!others.contains("Command::new"));
    assert!(!others.contains("Command::new(\"git\")"));
}

#[test]
fn no_env_file_reads_in_sources() {
    let blob = concat!(
        include_str!("main.rs"),
        include_str!("lib.rs"),
        include_str!("canal1.rs"),
        include_str!("snapshot.rs"),
        include_str!("persist.rs"),
        include_str!("store.rs"),
        include_str!("sanitize.rs"),
    );
    assert!(!blob.contains(".env\""));
    assert!(!blob.contains("load_hierarchical_env_merged"));
    assert!(!blob.contains("env::var"));
}

#[test]
#[cfg(unix)]
fn store_rejects_dangling_symlink_in_chain() {
    use std::os::unix::fs::symlink;
    let base = temp_store_base();
    let month = base.join(".SddIA/audits/2026-12");
    std::fs::create_dir_all(&month).unwrap();
    let dangling = base.join("missing-target-dir");
    symlink(&dangling, month.join("exec-dangle")).unwrap();
    let store = LocalAuditDualStore::new(base.clone());
    let loc = DualLocator {
        directory: RelRepoPath::parse(&format!("{AUDITS_ROOT}/2026-12/exec-dangle")).unwrap(),
        kind: ArtifactKind::parse(AUDIT_REPORT_KIND_ID, true).unwrap(),
        base_name: "audit-report".into(),
    };
    assert!(store.guard_locator(&loc).is_err());
    let _ = std::fs::remove_dir_all(base);
}

#[test]
#[cfg(unix)]
fn store_rejects_symlink_intermediate_directory() {
    use std::os::unix::fs::symlink;
    let base = temp_store_base();
    let audits = base.join(".SddIA/audits");
    std::fs::create_dir_all(&audits).unwrap();
    let real = base.join("real-month");
    std::fs::create_dir_all(&real).unwrap();
    symlink(&real, audits.join("2026-12")).unwrap();
    let store = LocalAuditDualStore::new(base.clone());
    let loc = DualLocator {
        directory: RelRepoPath::parse(&format!("{AUDITS_ROOT}/2026-12/exec-sym")).unwrap(),
        kind: ArtifactKind::parse(AUDIT_REPORT_KIND_ID, true).unwrap(),
        base_name: "audit-report".into(),
    };
    assert!(store.guard_locator(&loc).is_err());
    let _ = std::fs::remove_dir_all(base);
}

#[test]
fn sanitize_bf1b_utf8_and_legitimate_colons() {
    use crate::sanitize::{RedactionCounts, Sanitizer};
    use serde_json::json;
    let sanitize = |input: &str| -> String {
        let mut v = json!(input);
        let mut c = RedactionCounts::default();
        Sanitizer::sanitize_value(&mut v, &mut c);
        v.as_str().unwrap().to_string()
    };
    let s = sanitize("• API_KEY=secretval123 †");
    assert!(!s.contains("secretval123"));
    for input in ["estado: ok", "nota: paso 1"] {
        let once = sanitize(input);
        assert_eq!(once, input);
        assert_eq!(once, sanitize(&once));
    }
    let leak_line = concat!(
        "API_KEY: \"supersecret123\" ",
        "TOKEN:  multi_space_sec ",
        "SECRET = spaced_eq_sec ",
        "PASSWORD: 's3cr3t' ",
        "API_KEY=<redacted> SECRET=tailsecret99"
    );
    let leak_line = sanitize(leak_line);
    for bad in [
        "supersecret123",
        "multi_space_sec",
        "spaced_eq_sec",
        "s3cr3t",
        "tailsecret99",
    ] {
        assert!(!leak_line.contains(bad));
    }
}

#[test]
fn no_absolute_host_literals_in_production_sources() {
    fn host_h() -> String {
        format!("/{}ome/", "h")
    }
    let h = host_h();
    for src in [
        include_str!("sanitize.rs"),
        include_str!("snapshot.rs"),
        include_str!("persist.rs"),
        include_str!("store.rs"),
        include_str!("canal1.rs"),
    ] {
        assert!(!src.contains(&h));
    }
}