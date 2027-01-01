//! Agregación llm_usage — L-LLM / Filtro A (sin estimar unavailable).

use crate::types::report::{LlmProviderModelBucketDto, LlmUsageRollupDto};
use sddia_io::{LlmUsageSourceDto, ProcessExecutionTelemetryDto};
use std::collections::BTreeMap;

fn nonempty_trim(value: &Option<String>) -> Option<String> {
    value
        .as_ref()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn add_opt_u64(slot: &mut Option<u64>, value: Option<u64>) {
    if let Some(n) = value {
        *slot = Some(slot.unwrap_or(0).saturating_add(n));
    }
}

fn add_opt_f64(slot: &mut Option<f64>, value: Option<f64>) {
    if let Some(n) = value {
        *slot = Some(slot.unwrap_or(0.0) + n);
    }
}

pub fn aggregate_llm(runs: &[ProcessExecutionTelemetryDto]) -> LlmUsageRollupDto {
    let runs_total = runs.len() as u64;
    let mut provider_reported_count = 0u64;
    let mut unavailable_count = 0u64;
    let mut tokens_prompt: Option<u64> = None;
    let mut tokens_completion: Option<u64> = None;
    let mut tokens_cached: Option<u64> = None;
    let mut cost_usd: Option<f64> = None;
    let mut any_literal = false;
    let mut buckets: BTreeMap<(String, String), LlmProviderModelBucketDto> = BTreeMap::new();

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
                if !r.llm_usage.by_phase.is_empty() {
                    let mut seen_pairs: BTreeMap<(String, String), bool> = BTreeMap::new();
                    for slice in &r.llm_usage.by_phase {
                        if let (Some(provider), Some(model)) = (
                            nonempty_trim(&slice.provider),
                            nonempty_trim(&slice.model),
                        ) {
                            let entry = buckets
                                .entry((provider.clone(), model.clone()))
                                .or_insert(LlmProviderModelBucketDto {
                                    provider: provider.clone(),
                                    model: model.clone(),
                                    provider_reported_count: 0,
                                    tokens_prompt_total: None,
                                    tokens_completion_total: None,
                                    tokens_cached_total: None,
                                    cost_usd_total: None,
                                });
                            if !seen_pairs.contains_key(&(provider.clone(), model.clone())) {
                                entry.provider_reported_count += 1;
                                seen_pairs.insert((provider.clone(), model.clone()), true);
                            }
                            add_opt_u64(&mut entry.tokens_prompt_total, slice.input_tokens);
                            add_opt_u64(&mut entry.tokens_completion_total, slice.output_tokens);
                            add_opt_u64(&mut entry.tokens_cached_total, slice.cached_tokens);
                            add_opt_f64(&mut entry.cost_usd_total, slice.cost_usd);
                        }
                    }
                } else if let (Some(provider), Some(model)) = (
                    nonempty_trim(&r.llm_usage.provider),
                    nonempty_trim(&r.llm_usage.model),
                ) {
                    let entry = buckets.entry((provider.clone(), model.clone())).or_insert(
                        LlmProviderModelBucketDto {
                            provider,
                            model,
                            provider_reported_count: 0,
                            tokens_prompt_total: None,
                            tokens_completion_total: None,
                            tokens_cached_total: None,
                            cost_usd_total: None,
                        },
                    );
                    entry.provider_reported_count += 1;
                    add_opt_u64(&mut entry.tokens_prompt_total, r.llm_usage.input_tokens);
                    add_opt_u64(&mut entry.tokens_completion_total, r.llm_usage.output_tokens);
                    add_opt_u64(&mut entry.tokens_cached_total, r.llm_usage.cached_tokens);
                    add_opt_f64(&mut entry.cost_usd_total, r.llm_usage.cost_usd);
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
        by_provider_model: buckets.into_values().collect(),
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
                by_phase: Vec::new(),
            },
        }
    }

    fn sealed(
        provider: &str,
        model: &str,
        input: Option<u64>,
        output: Option<u64>,
        cached: Option<u64>,
        cost: Option<f64>,
    ) -> ProcessExecutionTelemetryDto {
        let mut dto = run(LlmUsageSourceDto::ProviderReported, input, cached, cost);
        dto.llm_usage.output_tokens = output;
        dto.llm_usage.provider = Some(provider.into());
        dto.llm_usage.model = Some(model.into());
        dto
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
        assert!(a.by_provider_model.is_empty());
    }

    #[test]
    fn empty_coverage_zero() {
        let a = aggregate_llm(&[]);
        assert_eq!(a.coverage, 0.0);
        assert!(a.tokens_prompt_total.is_none());
        assert!(a.tokens_cached_total.is_none());
        assert!(a.by_provider_model.is_empty());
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
        assert!(a.by_provider_model.is_empty());
    }

    #[test]
    fn aut346_mixed_provider_model_buckets() {
        let runs = vec![
            sealed("cursor", "composer-2.5", Some(10), Some(2), Some(1), Some(0.01)),
            sealed("cursor", "gpt-x", Some(4), Some(1), None, None),
            run(LlmUsageSourceDto::ProviderReported, Some(7), Some(3), None),
            run(LlmUsageSourceDto::Unavailable, None, None, None),
        ];
        let a = aggregate_llm(&runs);
        assert_eq!(a.provider_reported_count, 3);
        assert_eq!(a.unavailable_count, 1);
        assert_eq!(a.tokens_prompt_total, Some(21));
        assert_eq!(a.tokens_completion_total, Some(3));
        assert_eq!(a.tokens_cached_total, Some(4));
        assert!((a.cost_usd_total.unwrap() - 0.01).abs() < 1e-12);
        assert_eq!(a.by_provider_model.len(), 2);
        assert_eq!(a.by_provider_model[0].provider, "cursor");
        assert_eq!(a.by_provider_model[0].model, "composer-2.5");
        assert_eq!(a.by_provider_model[0].provider_reported_count, 1);
        assert_eq!(a.by_provider_model[0].tokens_prompt_total, Some(10));
        assert_eq!(a.by_provider_model[0].tokens_completion_total, Some(2));
        assert_eq!(a.by_provider_model[0].tokens_cached_total, Some(1));
        assert_eq!(a.by_provider_model[1].model, "gpt-x");
        assert_eq!(a.by_provider_model[1].tokens_prompt_total, Some(4));
        assert!(a.by_provider_model[1].tokens_cached_total.is_none());
        let bucket_count: u64 = a
            .by_provider_model
            .iter()
            .map(|b| b.provider_reported_count)
            .sum();
        assert!(bucket_count < a.provider_reported_count);
    }

    fn run_with_by_phase(llm: LlmUsageDto) -> ProcessExecutionTelemetryDto {
        let mut dto = run(LlmUsageSourceDto::ProviderReported, None, None, None);
        dto.llm_usage = llm;
        dto
    }

    #[test]
    fn aut379_rollup_buckets_from_breakdown() {
        use sddia_io::LlmPhaseUsageDto;
        let llm = LlmUsageDto {
            source: LlmUsageSourceDto::ProviderReported,
            input_tokens: Some(14),
            output_tokens: Some(3),
            total_tokens: None,
            cached_tokens: None,
            cost_usd: None,
            model: None,
            provider: None,
            by_phase: vec![
                LlmPhaseUsageDto {
                    phase: "a".into(),
                    provider: Some("cursor".into()),
                    model: Some("m1".into()),
                    input_tokens: Some(10),
                    output_tokens: Some(1),
                    total_tokens: None,
                    cached_tokens: None,
                    cost_usd: None,
                },
                LlmPhaseUsageDto {
                    phase: "b".into(),
                    provider: Some("openai".into()),
                    model: Some("m2".into()),
                    input_tokens: Some(4),
                    output_tokens: Some(2),
                    total_tokens: None,
                    cached_tokens: None,
                    cost_usd: None,
                },
            ],
        };
        let a = aggregate_llm(&[run_with_by_phase(llm)]);
        assert_eq!(a.by_provider_model.len(), 2);
        assert_eq!(a.by_provider_model[0].tokens_prompt_total, Some(10));
        assert_eq!(a.by_provider_model[1].tokens_prompt_total, Some(4));
        assert_eq!(a.tokens_prompt_total, Some(14));
        assert_eq!(a.tokens_completion_total, Some(3));
    }

    #[test]
    fn aut379_rollup_fallback_flat_pair() {
        let llm = LlmUsageDto {
            source: LlmUsageSourceDto::ProviderReported,
            input_tokens: Some(9),
            output_tokens: Some(1),
            total_tokens: None,
            cached_tokens: None,
            cost_usd: None,
            model: Some("m".into()),
            provider: Some("p".into()),
            by_phase: Vec::new(),
        };
        let a = aggregate_llm(&[run_with_by_phase(llm)]);
        assert_eq!(a.by_provider_model.len(), 1);
        assert_eq!(a.by_provider_model[0].tokens_prompt_total, Some(9));
    }

    #[test]
    fn aut379_rollup_no_duplicate_global_totals() {
        use sddia_io::LlmPhaseUsageDto;
        let llm = LlmUsageDto {
            source: LlmUsageSourceDto::ProviderReported,
            input_tokens: Some(5),
            output_tokens: Some(2),
            total_tokens: None,
            cached_tokens: Some(1),
            cost_usd: Some(0.5),
            model: None,
            provider: None,
            by_phase: vec![LlmPhaseUsageDto {
                phase: "only".into(),
                provider: Some("p".into()),
                model: Some("m".into()),
                input_tokens: Some(5),
                output_tokens: Some(2),
                total_tokens: None,
                cached_tokens: Some(1),
                cost_usd: Some(0.5),
            }],
        };
        let a = aggregate_llm(&[run_with_by_phase(llm)]);
        assert_eq!(a.tokens_prompt_total, Some(5));
        assert_eq!(a.tokens_completion_total, Some(2));
        assert_eq!(a.tokens_cached_total, Some(1));
        assert!((a.cost_usd_total.unwrap() - 0.5).abs() < 1e-12);
        assert_eq!(a.by_provider_model[0].tokens_prompt_total, Some(5));
    }
}
