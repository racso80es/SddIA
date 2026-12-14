//! rework_ratio — L-REWORK.
//! Unión: failed/blocked ∪ re-ejecuciones process_name (sin doble conteo por execution_id).

use sddia_io::{ProcessExecutionStatusDto, ProcessExecutionTelemetryDto};
use std::collections::{BTreeSet, HashSet};

pub fn sort_for_rework(runs: &mut [ProcessExecutionTelemetryDto]) {
    runs.sort_by(|a, b| {
        a.started_at_utc
            .cmp(&b.started_at_utc)
            .then_with(|| a.execution_id.cmp(&b.execution_id))
    });
}

pub fn compute_rework(runs: &[ProcessExecutionTelemetryDto]) -> (i64, i64, f64) {
    let total_duration_ms: i64 = runs.iter().map(|r| r.duration_ms).sum();
    if total_duration_ms == 0 {
        return (0, 0, 0.0);
    }

    let mut rework_ids: BTreeSet<&str> = BTreeSet::new();
    let mut seen_process: HashSet<&str> = HashSet::new();

    for r in runs {
        let is_fail_block = matches!(
            r.status,
            ProcessExecutionStatusDto::Failed | ProcessExecutionStatusDto::Blocked
        );
        let is_rerun = seen_process.contains(r.process_name.as_str());
        if is_fail_block || is_rerun {
            rework_ids.insert(r.execution_id.as_str());
        }
        seen_process.insert(r.process_name.as_str());
    }

    let rework_duration_ms: i64 = runs
        .iter()
        .filter(|r| rework_ids.contains(r.execution_id.as_str()))
        .map(|r| r.duration_ms)
        .sum();

    let ratio = rework_duration_ms as f64 / total_duration_ms as f64;
    (total_duration_ms, rework_duration_ms, ratio)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sddia_io::{LlmUsageDto, LlmUsageSourceDto};

    fn run(
        id: &str,
        process: &str,
        started: &str,
        duration: i64,
        status: ProcessExecutionStatusDto,
    ) -> ProcessExecutionTelemetryDto {
        ProcessExecutionTelemetryDto {
            event_id: format!("e-{id}"),
            execution_id: id.into(),
            correlation_id: None,
            tracker_ref: Some("T".into()),
            process_name: process.into(),
            started_at_utc: started.into(),
            finished_at_utc: started.into(),
            duration_ms: duration,
            exit_code: 0,
            status,
            phases: vec![],
            friction_codes: vec![],
            llm_usage: LlmUsageDto {
                source: LlmUsageSourceDto::Unavailable,
                input_tokens: None,
                output_tokens: None,
                total_tokens: None,
                cached_tokens: None,
                model: None,
                provider: None,
                cost_usd: None,
            },
        }
    }

    #[test]
    fn failed_counts_once_even_if_rerun() {
        let mut runs = vec![
            run("a", "feature", "2026-01-01T00:00:00Z", 100, ProcessExecutionStatusDto::Completed),
            run("b", "feature", "2026-01-01T01:00:00Z", 50, ProcessExecutionStatusDto::Failed),
        ];
        sort_for_rework(&mut runs);
        let (total, rework, ratio) = compute_rework(&runs);
        assert_eq!(total, 150);
        assert_eq!(rework, 50);
        assert!((ratio - 50.0 / 150.0).abs() < 1e-12);
    }

    #[test]
    fn awaiting_agents_is_not_fail_block_rework() {
        let runs = vec![
            run(
                "a",
                "bug-fix",
                "2026-01-01T00:00:00Z",
                100,
                ProcessExecutionStatusDto::AwaitingAgents,
            ),
            run(
                "b",
                "bug-fix",
                "2026-01-01T01:00:00Z",
                50,
                ProcessExecutionStatusDto::Completed,
            ),
        ];
        let (total, rework, _ratio) = compute_rework(&runs);
        assert_eq!(total, 150);
        assert_eq!(rework, 50, "solo la re-ejecución cuenta, no AwaitingAgents");
    }

    #[test]
    fn zero_total_ratio_zero() {
        let runs = vec![run(
            "a",
            "feature",
            "2026-01-01T00:00:00Z",
            0,
            ProcessExecutionStatusDto::Completed,
        )];
        let (t, r, ratio) = compute_rework(&runs);
        assert_eq!((t, r, ratio), (0, 0, 0.0));
    }
}
