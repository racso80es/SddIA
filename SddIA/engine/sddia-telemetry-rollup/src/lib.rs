//! Agregador determinista ProcessExecutionTelemetry (AUT-164) + clúster fricción reactivo (AUT-165).
//! Núcleo sin std::fs / std::process / SystemTime / Instant.

pub mod adapters;

pub use adapters::anomaly_fs::{
    anomalies_rel_path_from_cumulo, anomaly_json_filename, FsAnomalyStore,
    MAX_ANOMALY_FILENAME_BYTES,
};
pub use adapters::friction_dedupe_fs::{
    cluster_attestation_json_filename, stem_for_dedupe_key, MAX_CLUSTER_FILENAME_BYTES,
};
pub mod engine;
pub mod ports;
pub mod testing;
pub mod types;

pub use engine::anomaly_governance::{
    fingerprint_marker, issue_matches_fingerprint, resolve_anomaly, sweep_tracker_pages,
    AnomalyTrackerPort, CreateIssueDraft, GovernanceError, ResolveAction, ResolveCommand,
    ResolveOutcome, TrackerIssueView, TrackerPage, DEFAULT_WIP_LIMIT, LIST_PAGE_CAP,
    LIST_PAGE_FIRST,
};
pub use engine::rollup::TelemetryRollupEngine;
pub use ports::anomaly_store::{
    AnomalyStoreError, AnomalyStorePort, CleanWindowReport, ListedAnomaly, PersistedAnomalyResult,
    PromoteAnomalyInput, RecordAnomalyObservation,
};
pub use ports::friction_cluster_dedupe::{FrictionClusterDedupePort, FrictionClusterError};
pub use ports::kaizen_signal_sink::{
    KaizenRollupSignalDto, KaizenSignalError, KaizenSignalSinkPort,
};
pub use ports::rollup_output::{RollupOutputError, RollupOutputPort};
pub use ports::telemetry_source::{TelemetrySourceError, TelemetrySourcePort};
pub use sddia_process_guard::{ClockPort, FakeClock};
pub use types::friction_cluster::{FrictionClusterConfig, FrictionClusterHitDto};
pub use types::query::RollupQuery;
pub use types::report::{
    BlockedPhaseCountDto, FrictionCodeCountDto, FrictionParetoEntryDto, ItemRollupReportDto,
    LlmProviderModelBucketDto, LlmUsageRollupDto, PercentileGroupDto, RollupError, RollupReportDto,
    WindowRollupReportDto,
};
pub use types::memory_usage::{
    aggregate_memory_samples, aggregate_memory_samples_with_evidence, anchor_crosses,
    proxy_token_cost_bytes, ContractVersionHealthDto, InjectedAtomAnchorDto,
    MemoryQuerySampleDto, SessionEvidenceIndex, SessionMemoryUsageDto, EXPECTED_MEMORY_CONTRACT,
    EXPECTED_MEMORY_CONTRACT_RANGE, EXPECTED_MEMORY_CONTRACT_VERSION,
};

#[cfg(test)]
mod acceptance_tests {
    use super::*;
    use crate::testing::fake_kaizen_signal_sink::FakeKaizenSignalSink;
    use crate::testing::fake_rollup_output::FakeRollupOutput;
    use crate::testing::fake_telemetry_source::FakeTelemetrySource;
    use sddia_io::{
        FrictionCodeDto, FrictionCodeEntryDto, LlmUsageDto, LlmUsageSourceDto, PhaseTelemetryDto,
        ProcessExecutionStatusDto, ProcessExecutionTelemetryDto,
    };

    #[allow(clippy::too_many_arguments)]
    fn sample(
        id: &str,
        tracker: Option<&str>,
        process: &str,
        started: &str,
        finished: &str,
        duration: i64,
        status: ProcessExecutionStatusDto,
        frictions: Vec<(&str, FrictionCodeDto)>,
        llm: LlmUsageDto,
        phases: Vec<PhaseTelemetryDto>,
    ) -> ProcessExecutionTelemetryDto {
        ProcessExecutionTelemetryDto {
            event_id: format!("e-{id}"),
            execution_id: id.into(),
            correlation_id: None,
            tracker_ref: tracker.map(|s| s.into()),
            process_name: process.into(),
            started_at_utc: started.into(),
            finished_at_utc: finished.into(),
            duration_ms: duration,
            exit_code: 0,
            status,
            phases,
            friction_codes: frictions
                .into_iter()
                .map(|(raw, code)| FrictionCodeEntryDto {
                    code,
                    raw_code: raw.into(),
                })
                .collect(),
            llm_usage: llm,
        }
    }

    fn unavailable() -> LlmUsageDto {
        LlmUsageDto {
            source: LlmUsageSourceDto::Unavailable,
            input_tokens: None,
            output_tokens: None,
            total_tokens: None,
            cached_tokens: None,
            model: None,
            provider: None,
            cost_usd: None,
            by_phase: Vec::new(),
        }
    }

    #[test]
    fn ac_empty_source() {
        let source = FakeTelemetrySource::new(vec![]);
        let output = FakeRollupOutput::new();
        let clock = FakeClock::new("2026-12-04T08:00:00Z");
        let kaizen = FakeKaizenSignalSink::new();
        let engine = TelemetryRollupEngine::new(source, output.clone(), clock, kaizen.clone());
        let report = engine
            .run(RollupQuery::ByTrackerRef {
                tracker_ref: "AUT-163".into(),
            })
            .expect("run");
        match report {
            RollupReportDto::Item(i) => {
                assert_eq!(i.runs_total, 0);
                assert_eq!(i.rework_ratio, 0.0);
                assert_eq!(i.llm_usage.coverage, 0.0);
            }
            _ => panic!("expected item"),
        }
        assert!(kaizen.is_empty());
        assert_eq!(output.reports().len(), 1);
    }

    #[test]
    fn ac_det_byte_identical() {
        let rows = vec![sample(
            "a",
            Some("AUT-163"),
            "feature",
            "2026-12-04T06:00:00Z",
            "2026-12-04T06:01:00Z",
            1000,
            ProcessExecutionStatusDto::Completed,
            vec![],
            unavailable(),
            vec![],
        )];
        let source = FakeTelemetrySource::new(rows);
        let output = FakeRollupOutput::new();
        let clock = FakeClock::new("2026-12-04T08:00:00Z");
        let kaizen = FakeKaizenSignalSink::new();
        let engine = TelemetryRollupEngine::new(source, output, clock, kaizen.clone());
        let q = RollupQuery::ByTrackerRef {
            tracker_ref: "AUT-163".into(),
        };
        let a = engine.run(q.clone()).unwrap();
        let b = engine.run(q).unwrap();
        let sa = serde_json::to_string(&a).unwrap();
        let sb = serde_json::to_string(&b).unwrap();
        assert_eq!(sa, sb);
        assert!(kaizen.is_empty());
    }

    #[test]
    fn ac_item_rework_and_llm() {
        let rows = vec![
            sample(
                "a",
                Some("AUT-163"),
                "feature",
                "2026-12-04T06:00:00Z",
                "2026-12-04T06:01:00Z",
                100,
                ProcessExecutionStatusDto::Completed,
                vec![],
                LlmUsageDto {
                    source: LlmUsageSourceDto::ProviderReported,
                    input_tokens: Some(3),
                    output_tokens: Some(7),
                    total_tokens: Some(10),
                    cached_tokens: None,
                    model: None,
                    provider: None,
                    cost_usd: Some(0.01),
                    by_phase: Vec::new(),
                },
                vec![PhaseTelemetryDto {
                    phase_name: "Ejecución".into(),
                    status: ProcessExecutionStatusDto::Blocked,
                    started_at_utc: None,
                    finished_at_utc: None,
                    duration_ms: Some(50),
                    reason: None,
                    friction_code: None,
                }],
            ),
            sample(
                "b",
                Some("AUT-163"),
                "feature",
                "2026-12-04T07:00:00Z",
                "2026-12-04T07:01:00Z",
                50,
                ProcessExecutionStatusDto::Failed,
                vec![("loop_detected", FrictionCodeDto::ProcessFracturedLoop)],
                unavailable(),
                vec![],
            ),
        ];
        let source = FakeTelemetrySource::new(rows);
        let output = FakeRollupOutput::new();
        let clock = FakeClock::new("2026-12-04T08:00:00Z");
        let kaizen = FakeKaizenSignalSink::new();
        let engine = TelemetryRollupEngine::new(source, output, clock, kaizen.clone());
        let report = engine
            .run(RollupQuery::ByTrackerRef {
                tracker_ref: "AUT-163".into(),
            })
            .unwrap();
        let RollupReportDto::Item(i) = report else {
            panic!("item");
        };
        assert_eq!(i.runs_total, 2);
        assert_eq!(i.total_duration_ms, 150);
        assert_eq!(i.rework_duration_ms, 50); // failed+rerun same execution once
        assert!((i.rework_ratio - 50.0 / 150.0).abs() < 1e-12);
        assert_eq!(i.blocked_phases.len(), 1);
        assert_eq!(i.llm_usage.provider_reported_count, 1);
        assert_eq!(i.llm_usage.unavailable_count, 1);
        assert_eq!(i.llm_usage.tokens_prompt_total, Some(3));
        assert!(kaizen.is_empty());
    }

    #[test]
    fn ac_window_percentiles_pareto_no_est_cost() {
        let rows = vec![
            sample(
                "a",
                None,
                "feature",
                "2026-12-04T06:00:00Z",
                "2026-12-04T06:10:00Z",
                10,
                ProcessExecutionStatusDto::Completed,
                vec![("loop_detected", FrictionCodeDto::ProcessFracturedLoop)],
                unavailable(),
                vec![PhaseTelemetryDto {
                    phase_name: "Ejecución".into(),
                    status: ProcessExecutionStatusDto::Completed,
                    started_at_utc: None,
                    finished_at_utc: None,
                    duration_ms: Some(5),
                    reason: None,
                    friction_code: None,
                }],
            ),
            sample(
                "b",
                None,
                "feature",
                "2026-12-04T06:20:00Z",
                "2026-12-04T06:30:00Z",
                20,
                ProcessExecutionStatusDto::Completed,
                vec![],
                unavailable(),
                vec![PhaseTelemetryDto {
                    phase_name: "Ejecución".into(),
                    status: ProcessExecutionStatusDto::Completed,
                    started_at_utc: None,
                    finished_at_utc: None,
                    duration_ms: None, // omit Filtro A
                    reason: None,
                    friction_code: None,
                }],
            ),
        ];
        let source = FakeTelemetrySource::new(rows);
        let output = FakeRollupOutput::new();
        let clock = FakeClock::new("2026-12-04T08:00:00Z");
        let kaizen = FakeKaizenSignalSink::new();
        let engine = TelemetryRollupEngine::new(source, output, clock, kaizen);
        let report = engine
            .run(RollupQuery::ByWindow {
                since_utc: "2026-12-04T06:00:00Z".into(),
                until_utc: "2026-12-04T07:00:00Z".into(),
            })
            .unwrap();
        let RollupReportDto::Window(w) = report else {
            panic!("window");
        };
        assert_eq!(w.runs_total, 2);
        let proc = w
            .duration_percentiles
            .by_process_name
            .get("feature")
            .expect("proc");
        assert_eq!(proc.n, 2);
        assert_eq!(proc.p50_ms, Some(10));
        let phase = w
            .duration_percentiles
            .by_phase_name
            .get("Ejecución")
            .expect("phase");
        assert_eq!(phase.n, 1);
        assert!(!w.friction_pareto.is_empty());
        let json = serde_json::to_string(&w).unwrap();
        assert!(!json.contains("est_cost_usd"));
    }
}
