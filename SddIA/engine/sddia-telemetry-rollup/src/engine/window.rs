//! Consulta ByWindow — L-WINDOW / L-PCTL / L-PARETO.
//! Filtrado por finished_at_utc ∈ [since, until] cerrado; parseo UTC puro (sin SystemTime).

use crate::engine::item::blocked_phases_for_runs;
use crate::engine::llm_coverage::aggregate_llm;
use crate::engine::pareto::friction_pareto;
use crate::engine::percentiles::group_from_samples;
use crate::engine::rework::{compute_rework, sort_for_rework};
use crate::types::report::{
    TrackerRefWindowSummaryDto, WindowDurationPercentilesDto, WindowRollupReportDto,
};
use sddia_io::ProcessExecutionTelemetryDto;
use std::collections::BTreeMap;

/// Orden comparable de instante RFC3339 / ISO8601 (Z u offset ±HH:MM).
/// Retorna None si el literal es inválido.
/// Inverse de `parse_utc_ord` → RFC3339 Z (puro, sin SystemTime).
pub fn format_utc_ord(secs: i64) -> String {
    let z = secs;
    let days = if z >= 0 {
        z / 86400
    } else {
        (z - 86399) / 86400
    };
    let tod = z - days * 86400;
    let (y, m, d) = civil_from_days(days);
    let h = tod / 3600;
    let mi = (tod % 3600) / 60;
    let s = tod % 60;
    format!("{y:04}-{m:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y, m, d)
}

/// UTC date `YYYY-MM-DD` from RFC3339 (día UTC del instante).
pub fn utc_date_yyyy_mm_dd(s: &str) -> Option<String> {
    let ord = parse_utc_ord(s)?;
    Some(format_utc_ord(ord)[..10].to_string())
}

pub fn parse_utc_ord(s: &str) -> Option<i64> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    // Separar fecha/hora y offset
    let (body, offset_secs) = if let Some(rest) = s.strip_suffix('Z').or_else(|| s.strip_suffix('z')) {
        (rest, 0i64)
    } else if let Some(pos) = s.rfind('+') {
        if pos < 10 {
            return None;
        }
        let (b, off) = s.split_at(pos);
        (b, parse_offset(off)?)
    } else {
        // último '-' tras la T (offset negativo)
        let t_pos = s.find('T').or_else(|| s.find('t'))?;
        let after_t = &s[t_pos + 1..];
        let dash = after_t.rfind('-')?;
        // dash relative to full string
        let abs = t_pos + 1 + dash;
        if abs < 10 {
            return None;
        }
        let (b, off) = s.split_at(abs);
        (b, -parse_offset(&format!("+{}", &off[1..]))?)
    };

    let parts: Vec<&str> = body.split(['T', 't']).collect();
    if parts.len() != 2 {
        return None;
    }
    let date = parts[0];
    let time = parts[1];
    let dp: Vec<&str> = date.split('-').collect();
    if dp.len() != 3 {
        return None;
    }
    let year: i64 = dp[0].parse().ok()?;
    let month: i64 = dp[1].parse().ok()?;
    let day: i64 = dp[2].parse().ok()?;

    let time_main = time.split('.').next().unwrap_or(time);
    let tp: Vec<&str> = time_main.split(':').collect();
    if tp.len() < 2 {
        return None;
    }
    let hour: i64 = tp[0].parse().ok()?;
    let min: i64 = tp[1].parse().ok()?;
    let sec: i64 = if tp.len() >= 3 {
        tp[2].parse().ok()?
    } else {
        0
    };

    let days = days_from_civil(year, month, day)?;
    let secs = days * 86400 + hour * 3600 + min * 60 + sec - offset_secs;
    Some(secs)
}

fn parse_offset(off: &str) -> Option<i64> {
    // +HH:MM or +HHMM
    let o = off.trim_start_matches('+');
    let (h, m) = if let Some((a, b)) = o.split_once(':') {
        (a.parse::<i64>().ok()?, b.parse::<i64>().ok()?)
    } else if o.len() == 4 {
        (o[..2].parse().ok()?, o[2..].parse().ok()?)
    } else if o.len() == 2 {
        (o.parse().ok()?, 0)
    } else {
        return None;
    };
    Some(h * 3600 + m * 60)
}

/// Howard Hinnant days_from_civil (proleptic Gregorian).
fn days_from_civil(y: i64, m: i64, d: i64) -> Option<i64> {
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let m_adj = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * m_adj + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146097 + doe - 719468)
}

pub fn filter_by_window(
    all: &[ProcessExecutionTelemetryDto],
    since_utc: &str,
    until_utc: &str,
) -> Vec<ProcessExecutionTelemetryDto> {
    let Some(since) = parse_utc_ord(since_utc) else {
        return Vec::new();
    };
    let Some(until) = parse_utc_ord(until_utc) else {
        return Vec::new();
    };
    let mut out: Vec<_> = all
        .iter()
        .filter(|r| {
            parse_utc_ord(&r.finished_at_utc)
                .map(|t| t >= since && t <= until)
                .unwrap_or(false)
        })
        .cloned()
        .collect();
    out.sort_by(|a, b| {
        a.finished_at_utc
            .cmp(&b.finished_at_utc)
            .then_with(|| a.execution_id.cmp(&b.execution_id))
    });
    out
}

fn build_by_tracker_ref(
    runs: &[ProcessExecutionTelemetryDto],
) -> BTreeMap<String, TrackerRefWindowSummaryDto> {
    let mut groups: BTreeMap<String, Vec<ProcessExecutionTelemetryDto>> = BTreeMap::new();
    for r in runs {
        if let Some(tr) = r.tracker_ref.as_ref().filter(|s| !s.is_empty()) {
            groups.entry(tr.clone()).or_default().push(r.clone());
        }
    }
    groups
        .into_iter()
        .map(|(tracker_ref, mut subset)| {
            sort_for_rework(&mut subset);
            let (duration_ms_total, rework_duration_ms, rework_ratio) = compute_rework(&subset);
            (
                tracker_ref,
                TrackerRefWindowSummaryDto {
                    runs_total: subset.len() as u64,
                    duration_ms_total,
                    rework_duration_ms,
                    rework_ratio,
                    blocked_phases: blocked_phases_for_runs(&subset),
                },
            )
        })
        .collect()
}

pub fn build_window_report(
    mut runs: Vec<ProcessExecutionTelemetryDto>,
    since_utc: &str,
    until_utc: &str,
    generated_at_utc: String,
) -> WindowRollupReportDto {
    sort_for_rework(&mut runs);
    // L-REWORK top-level: compute_rework es tracker-aware → coherente con by_tracker_ref + untracked.
    let (duration_ms_total, rework_duration_ms, rework_ratio) = compute_rework(&runs);
    let blocked_phases = blocked_phases_for_runs(&runs);
    let by_tracker_ref = build_by_tracker_ref(&runs);

    let mut by_process: BTreeMap<String, Vec<i64>> = BTreeMap::new();
    let mut by_phase: BTreeMap<String, Vec<i64>> = BTreeMap::new();

    for r in &runs {
        by_process
            .entry(r.process_name.clone())
            .or_default()
            .push(r.duration_ms);
        for p in &r.phases {
            if let Some(ms) = p.duration_ms {
                by_phase.entry(p.phase_name.clone()).or_default().push(ms);
            }
        }
    }

    let by_process_name = by_process
        .into_iter()
        .map(|(k, samples)| (k, group_from_samples(samples)))
        .collect();
    let by_phase_name = by_phase
        .into_iter()
        .map(|(k, samples)| (k, group_from_samples(samples)))
        .collect();

    WindowRollupReportDto {
        query_kind: "window".into(),
        since_utc: since_utc.into(),
        until_utc: until_utc.into(),
        runs_total: runs.len() as u64,
        duration_ms_total,
        rework_duration_ms,
        rework_ratio,
        blocked_phases,
        by_tracker_ref,
        duration_percentiles: WindowDurationPercentilesDto {
            by_process_name,
            by_phase_name,
        },
        friction_pareto: friction_pareto(&runs),
        llm_usage: aggregate_llm(&runs),
        generated_at_utc,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_z_and_offset() {
        let a = parse_utc_ord("2026-12-04T06:51:26Z").unwrap();
        let b = parse_utc_ord("2026-12-04T07:51:26+01:00").unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn closed_interval() {
        let since = parse_utc_ord("2026-01-01T00:00:00Z").unwrap();
        let until = parse_utc_ord("2026-01-01T01:00:00Z").unwrap();
        assert!(since <= until);
        let mid = parse_utc_ord("2026-01-01T00:30:00Z").unwrap();
        assert!(mid >= since && mid <= until);
    }

    #[test]
    fn aut209_window_enrichment_fields() {
        use sddia_io::{
            LlmUsageDto, LlmUsageSourceDto, ProcessExecutionStatusDto,
            ProcessExecutionTelemetryDto,
        };

        fn run(
            id: &str,
            tr: Option<&str>,
            duration: i64,
            status: ProcessExecutionStatusDto,
        ) -> ProcessExecutionTelemetryDto {
            ProcessExecutionTelemetryDto {
                event_id: format!("e-{id}"),
                execution_id: id.into(),
                correlation_id: None,
                tracker_ref: tr.map(str::to_string),
                process_name: "feature".into(),
                started_at_utc: format!("2026-01-01T00:0{id}:00Z"),
                finished_at_utc: format!("2026-01-01T00:0{id}:00Z"),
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
                    cost_usd: None,
                    model: None,
                    provider: None,
                    by_phase: Vec::new(),
                },
            }
        }

        let runs = vec![
            run("01", Some("AUT-209"), 100, ProcessExecutionStatusDto::Completed),
            run("02", Some("AUT-209"), 50, ProcessExecutionStatusDto::Failed),
            run("03", Some("AUT-208"), 30, ProcessExecutionStatusDto::Completed),
        ];
        let report = build_window_report(
            runs,
            "2026-01-01T00:00:00Z",
            "2026-01-01T23:59:59Z",
            "2026-01-02T00:00:00Z".into(),
        );
        assert_eq!(report.duration_ms_total, 180);
        // AUT-289: top-level scoped por tracker_ref (fail=50; AUT-208 no rerun cruzado).
        assert_eq!(report.rework_duration_ms, 50);
        assert_eq!(report.by_tracker_ref.len(), 2);
        assert_eq!(report.by_tracker_ref["AUT-209"].runs_total, 2);
        assert_eq!(report.by_tracker_ref["AUT-209"].duration_ms_total, 150);
        assert_eq!(report.by_tracker_ref["AUT-209"].rework_duration_ms, 50);
        assert_eq!(report.by_tracker_ref["AUT-208"].rework_duration_ms, 0);
    }

    #[test]
    fn aut289_window_rework_scoped_by_tracker_ref() {
        use sddia_io::{
            LlmUsageDto, LlmUsageSourceDto, ProcessExecutionStatusDto,
            ProcessExecutionTelemetryDto,
        };

        fn run(
            id: &str,
            tr: Option<&str>,
            started: &str,
            duration: i64,
            status: ProcessExecutionStatusDto,
        ) -> ProcessExecutionTelemetryDto {
            ProcessExecutionTelemetryDto {
                event_id: format!("e-{id}"),
                execution_id: id.into(),
                correlation_id: None,
                tracker_ref: tr.map(str::to_string),
                process_name: "feature".into(),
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
                    cost_usd: None,
                    model: None,
                    provider: None,
                    by_phase: Vec::new(),
                },
            }
        }

        // O-1: fail solo en A; Completed B mismo process_name no entra en rework.
        let runs = vec![
            run(
                "a1",
                Some("AUT-A"),
                "2026-01-01T00:00:00Z",
                100,
                ProcessExecutionStatusDto::Completed,
            ),
            run(
                "a2",
                Some("AUT-A"),
                "2026-01-01T01:00:00Z",
                50,
                ProcessExecutionStatusDto::Failed,
            ),
            run(
                "b1",
                Some("AUT-B"),
                "2026-01-01T02:00:00Z",
                30,
                ProcessExecutionStatusDto::Completed,
            ),
        ];
        let report = build_window_report(
            runs,
            "2026-01-01T00:00:00Z",
            "2026-01-01T23:59:59Z",
            "2026-01-02T00:00:00Z".into(),
        );
        assert_eq!(report.rework_duration_ms, 50);
        assert_eq!(report.by_tracker_ref["AUT-A"].rework_duration_ms, 50);
        assert_eq!(report.by_tracker_ref["AUT-B"].rework_duration_ms, 0);
    }

    #[test]
    fn aut289_top_level_matches_by_tracker_sum() {
        use sddia_io::{
            LlmUsageDto, LlmUsageSourceDto, ProcessExecutionStatusDto,
            ProcessExecutionTelemetryDto,
        };

        fn run(
            id: &str,
            tr: Option<&str>,
            started: &str,
            duration: i64,
            status: ProcessExecutionStatusDto,
        ) -> ProcessExecutionTelemetryDto {
            ProcessExecutionTelemetryDto {
                event_id: format!("e-{id}"),
                execution_id: id.into(),
                correlation_id: None,
                tracker_ref: tr.map(str::to_string),
                process_name: "feature".into(),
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
                    cost_usd: None,
                    model: None,
                    provider: None,
                    by_phase: Vec::new(),
                },
            }
        }

        // O-3 + O-4: tracked + untracked; None/"" en bucket untracked.
        let runs = vec![
            run(
                "t1",
                Some("AUT-T"),
                "2026-01-01T00:00:00Z",
                100,
                ProcessExecutionStatusDto::Completed,
            ),
            run(
                "t2",
                Some("AUT-T"),
                "2026-01-01T01:00:00Z",
                40,
                ProcessExecutionStatusDto::Failed,
            ),
            run(
                "u1",
                None,
                "2026-01-01T02:00:00Z",
                20,
                ProcessExecutionStatusDto::Completed,
            ),
            run(
                "u2",
                Some(""),
                "2026-01-01T03:00:00Z",
                10,
                ProcessExecutionStatusDto::Completed,
            ),
        ];
        let report = build_window_report(
            runs.clone(),
            "2026-01-01T00:00:00Z",
            "2026-01-01T23:59:59Z",
            "2026-01-02T00:00:00Z".into(),
        );

        let tracked_sum: i64 = report
            .by_tracker_ref
            .values()
            .map(|s| s.rework_duration_ms)
            .sum();
        let untracked: Vec<_> = runs
            .iter()
            .filter(|r| r.tracker_ref.as_deref().filter(|s| !s.is_empty()).is_none())
            .cloned()
            .collect();
        let (_, untracked_rework, _) = compute_rework(&untracked);

        assert_eq!(tracked_sum, 40);
        assert_eq!(untracked_rework, 10);
        assert_eq!(report.rework_duration_ms, tracked_sum + untracked_rework);
        assert!(!report.by_tracker_ref.contains_key(""));
    }

    #[test]
    fn aut289_untracked_bucket_rerun() {
        use sddia_io::{
            LlmUsageDto, LlmUsageSourceDto, ProcessExecutionStatusDto,
            ProcessExecutionTelemetryDto,
        };

        fn run(
            id: &str,
            tr: Option<&str>,
            started: &str,
            duration: i64,
            status: ProcessExecutionStatusDto,
        ) -> ProcessExecutionTelemetryDto {
            ProcessExecutionTelemetryDto {
                event_id: format!("e-{id}"),
                execution_id: id.into(),
                correlation_id: None,
                tracker_ref: tr.map(str::to_string),
                process_name: "feature".into(),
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
                    cost_usd: None,
                    model: None,
                    provider: None,
                    by_phase: Vec::new(),
                },
            }
        }

        let runs = vec![
            run(
                "u1",
                None,
                "2026-01-01T00:00:00Z",
                40,
                ProcessExecutionStatusDto::Completed,
            ),
            run(
                "u2",
                Some(""),
                "2026-01-01T01:00:00Z",
                20,
                ProcessExecutionStatusDto::Completed,
            ),
        ];
        let report = build_window_report(
            runs,
            "2026-01-01T00:00:00Z",
            "2026-01-01T23:59:59Z",
            "2026-01-02T00:00:00Z".into(),
        );
        assert_eq!(report.rework_duration_ms, 20);
        assert!(report.by_tracker_ref.is_empty());
    }
}
