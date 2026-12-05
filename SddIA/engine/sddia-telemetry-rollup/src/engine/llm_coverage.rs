//! Agregación llm_usage — L-LLM / Filtro A (sin estimar unavailable).

use crate::types::report::LlmUsageRollupDto;
use sddia_io::{LlmUsageSourceDto, ProcessExecutionTelemetryDto};

pub fn aggregate_llm(runs: &[ProcessExecutionTelemetryDto]) -> LlmUsageRollupDto {
    let runs_total = runs.len() as u64;
    let mut provider_reported_count = 0u64;
    let mut unavailable_count = 0u64;
    let mut tokens_prompt: Option<u64> = None;
    let mut tokens_completion: Option<u64> = None;
    let mut tokens_cached: Option<u64> = None;
    let mut cost_usd: Option<f64> = None;
    let mut any_literal = false;

    for r in runs {
        match r.llm_usage.source {
            LlmUsageSourceDto::ProviderReported => {
                provider_reported_count += 1;
                if let Some(v) = r.llm_usage.input_tokens {
                    tokens_prompt = Some(tokens_prompt.unwrap_or(0).saturating_add(v));
                    any_literal = true;
                }
                if let Some(v) = r.llm_usage.output_tokens {
                    tokens_completion = Some(tokens_completion.unwrap_or(0).saturating_add(v));
                    any_literal = true;
                }
                if let Some(v) = r.llm_usage.cached_tokens {
                    tokens_cached = Some(tokens_cached.unwrap_or(0).saturating_add(v));
                    any_literal = true;
                }
                if let Some(v) = r.llm_usage.cost_usd {
                    cost_usd = Some(cost_usd.unwrap_or(0.0) + v);
                    any_literal = true;
                }
            }
            LlmUsageSourceDto::Unavailable => {
                unavailable_count += 1;
            }
        }
    }

    let coverage = if runs_total == 0 {
        0.0
    } else {
        provider_reported_count as f64 / runs_total as f64
    };

    LlmUsageRollupDto {
        provider_reported_count,
        unavailable_count,
        coverage,
        tokens_prompt_total: if any_literal { tokens_prompt } else { None },
        tokens_completion_total: if any_literal { tokens_completion } else { None },
        tokens_cached_total: if any_literal { tokens_cached } else { None },
        cost_usd_total: if any_literal { cost_usd } else { None },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sddia_io::{LlmUsageDto, ProcessExecutionStatusDto};

    fn run(
        source: LlmUsageSourceDto,
        input: Option<u64>,
        cached: Option<u64>,
        cost: Option<f64>,
    ) -> ProcessExecutionTelemetryDto {
        ProcessExecutionTelemetryDto {
            event_id: "e".into(),
            execution_id: "x".into(),
            correlation_id: None,
            tracker_ref: None,
            process_name: "p".into(),
            started_at_utc: "2026-01-01T00:00:00Z".into(),
            finished_at_utc: "2026-01-01T00:00:01Z".into(),
            duration_ms: 1,
            exit_code: 0,
            status: ProcessExecutionStatusDto::Completed,
            phases: vec![],
            friction_codes: vec![],
            llm_usage: LlmUsageDto {
                source,
                input_tokens: input,
                output_tokens: None,
                total_tokens: None,
                cached_tokens: cached,
                cost_usd: cost,
                model: None,
                provider: None,
            },
        }
    }

    #[test]
    fn does_not_estimate_unavailable() {
        let runs = vec![
            run(LlmUsageSourceDto::Unavailable, None, None, None),
            run(LlmUsageSourceDto::ProviderReported, Some(10), Some(3), Some(0.5)),
        ];
        let a = aggregate_llm(&runs);
        assert_eq!(a.provider_reported_count, 1);
        assert_eq!(a.unavailable_count, 1);
        assert!((a.coverage - 0.5).abs() < 1e-12);
        assert_eq!(a.tokens_prompt_total, Some(10));
        assert_eq!(a.tokens_cached_total, Some(3));
        assert_eq!(a.cost_usd_total, Some(0.5));
        assert!(a.tokens_completion_total.is_none());
    }

    #[test]
    fn empty_coverage_zero() {
        let a = aggregate_llm(&[]);
        assert_eq!(a.coverage, 0.0);
        assert!(a.tokens_prompt_total.is_none());
        assert!(a.tokens_cached_total.is_none());
    }

    #[test]
    fn mixed_cached_only_from_literals() {
        let runs = vec![
            run(LlmUsageSourceDto::ProviderReported, Some(1), Some(2), None),
            run(LlmUsageSourceDto::Unavailable, None, None, None),
            run(LlmUsageSourceDto::ProviderReported, Some(4), None, Some(0.1)),
        ];
        let a = aggregate_llm(&runs);
        assert_eq!(a.provider_reported_count, 2);
        assert_eq!(a.unavailable_count, 1);
        assert_eq!(a.tokens_prompt_total, Some(5));
        assert_eq!(a.tokens_cached_total, Some(2));
        assert!((a.cost_usd_total.unwrap() - 0.1).abs() < 1e-12);
    }
}
