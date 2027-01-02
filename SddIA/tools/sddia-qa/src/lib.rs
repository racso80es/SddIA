//! Biblioteca de helpers QA reutilizables (vacunas `--lib`).

pub mod capabilities_manifest;
pub mod git_diff_paths;
pub mod execution_status;
pub mod linear_anomaly_tracker;
pub mod list_anomalies;
pub mod llm_runtime_status;
pub mod memory_maintain;
pub mod memory_query;
pub mod memory_store_status;
pub mod merge_window_status;
pub mod pr_ci_status;
pub mod resolve_anomaly;
pub mod gate_capsule_kind;
pub mod iota_ci_smoke_asserts;
pub mod record_friction;
pub mod repo_baseline_status;
pub mod rollup_path;
pub mod runtime_concurrency_status;
pub mod runtime_proofs_status;
pub mod sanitized_config;
pub mod telemetry_execution;
pub mod verify_tools_index;
pub mod verify_capability_contracts;
pub mod verify_compiled_capsules;

#[cfg(test)]
mod aut346_telemetry_rollup_projection_tests {
    use sddia_io::{
        LlmUsageDto, LlmUsageSourceDto, ProcessExecutionStatusDto, ProcessExecutionTelemetryDto,
    };
    use sddia_telemetry_rollup::engine::item::build_item_report;
    use sddia_telemetry_rollup::{LlmUsageRollupDto, RollupReportDto};

    fn sealed_run() -> ProcessExecutionTelemetryDto {
        ProcessExecutionTelemetryDto {
            event_id: "e-1".into(),
            execution_id: "x".into(),
            correlation_id: None,
            tracker_ref: Some("AUT-346".into()),
            process_name: "feature".into(),
            started_at_utc: "2026-01-01T00:00:00Z".into(),
            finished_at_utc: "2026-01-01T00:01:00Z".into(),
            duration_ms: 10,
            exit_code: 0,
            status: ProcessExecutionStatusDto::Completed,
            phases: vec![],
            friction_codes: vec![],
            llm_usage: LlmUsageDto {
                source: LlmUsageSourceDto::ProviderReported,
                input_tokens: Some(3),
                output_tokens: Some(1),
                total_tokens: Some(4),
                cached_tokens: None,
                cost_usd: None,
                model: Some("composer-2.5".into()),
                provider: Some("cursor".into()),
                by_phase: Vec::new(),
            },
        }
    }

    #[test]
    fn aut346_item_report_serializes_by_provider_model() {
        let item = build_item_report(vec![sealed_run()], "AUT-346", "2026-01-02T00:00:00Z".into());
        let report = RollupReportDto::Item(item);
        let text = serde_json::to_string(&report).expect("serialize");
        assert!(text.contains("by_provider_model"));
        assert!(text.contains("composer-2.5"));
        assert!(text.contains("cursor"));
        assert!(text.contains("provider_reported_count"));
    }

    #[test]
    fn aut346_historical_rollup_without_key_deserializes_empty() {
        let historical = r#"{
            "provider_reported_count": 2,
            "unavailable_count": 6,
            "coverage": 0.25,
            "tokens_prompt_total": 907689,
            "tokens_completion_total": 117548,
            "tokens_cached_total": 8372352,
            "cost_usd_total": null
        }"#;
        let dto: LlmUsageRollupDto = serde_json::from_str(historical).expect("historical");
        assert_eq!(dto.provider_reported_count, 2);
        assert_eq!(dto.unavailable_count, 6);
        assert!(dto.by_provider_model.is_empty());
    }
}
