#[allow(unused_imports)]
pub use sddia_aduana::engine::execution_telemetry_peaje::*;

#[cfg(test)]
mod aut346_peaje_reexport_tests {
    use super::*;
    use serde_json::json;

    fn dto_from_state(state: &serde_json::Value) -> sddia_io::ProcessExecutionTelemetryDto {
        build_peaje_execution_telemetry(
            std::path::Path::new("."),
            "ev-aut346",
            "feature",
            state,
            &json!({"tracker_ref": "AUT-346"}),
            0,
            1000,
            "2026-12-29T19:00:00Z",
        )
        .expect("dto")
    }

    #[test]
    fn aut346_s1_seals_literal_model_and_provider() {
        let state = json!({
            "execution_id": "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa",
            "phase_reports": [{
                "runtime_response": {
                    "data": {"usage": {"input_tokens": 9, "output_tokens": 1, "model": "composer-2.5", "provider": "cursor"}}
                }
            }]
        });
        let dto = dto_from_state(&state);
        assert_eq!(dto.llm_usage.model.as_deref(), Some("composer-2.5"));
        assert_eq!(dto.llm_usage.provider.as_deref(), Some("cursor"));
    }

    #[test]
    fn aut346_s2_seals_cli_model_and_adapter_provider() {
        let state = json!({
            "execution_id": "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb",
            "phase_reports": [{
                "runtime_response": {
                    "data": {"usage": {"input_tokens": 11, "model": "cli-verified-model", "provider": "cursor"}}
                }
            }]
        });
        let dto = dto_from_state(&state);
        assert_eq!(dto.llm_usage.model.as_deref(), Some("cli-verified-model"));
        assert_eq!(dto.llm_usage.provider.as_deref(), Some("cursor"));
    }

    #[test]
    fn aut346_s3_does_not_copy_local_resolved_model() {
        let state = json!({
            "execution_id": "cccccccc-cccc-4ccc-8ccc-cccccccccccc",
            "phase_reports": [{
                "runtime_response": {
                    "data": {
                        "resolved_model": "composer-2.5",
                        "backend": "cli",
                        "usage": {"input_tokens": 8, "output_tokens": 2}
                    }
                }
            }]
        });
        let dto = dto_from_state(&state);
        assert!(dto.llm_usage.model.is_none());
        assert_ne!(dto.llm_usage.model.as_deref(), Some("composer-2.5"));
    }

    #[test]
    fn aut346_s4_omits_pair_without_adapter_evidence() {
        let state = json!({
            "execution_id": "dddddddd-dddd-4ddd-8ddd-dddddddddddd",
            "phase_reports": [{
                "runtime_response": {
                    "data": {"usage": {"input_tokens": 4, "output_tokens": 1}}
                }
            }]
        });
        let dto = dto_from_state(&state);
        assert!(dto.llm_usage.model.is_none());
        assert!(dto.llm_usage.provider.is_none());
    }
}
