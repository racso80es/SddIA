//! Consulta ByTrackerRef — L-ITEM.

use crate::engine::llm_coverage::aggregate_llm;
use crate::engine::rework::{compute_rework, sort_for_rework};
use crate::types::report::{
    BlockedPhaseCountDto, FrictionCodeCountDto, ItemRollupReportDto,
};
use sddia_io::{
    FrictionCodeDto, ProcessExecutionStatusDto, ProcessExecutionTelemetryDto,
};
use std::collections::BTreeMap;

pub fn filter_by_tracker(
    all: &[ProcessExecutionTelemetryDto],
    tracker_ref: &str,
) -> Vec<ProcessExecutionTelemetryDto> {
    all.iter()
        .filter(|r| r.tracker_ref.as_deref() == Some(tracker_ref))
        .cloned()
        .collect()
}

fn friction_counts(runs: &[ProcessExecutionTelemetryDto]) -> Vec<FrictionCodeCountDto> {
    let mut map: BTreeMap<(String, Option<String>), u64> = BTreeMap::new();
    for r in runs {
        for f in &r.friction_codes {
            let code = serde_json::to_value(f.code)
                .ok()
                .and_then(|v| v.as_str().map(|s| s.to_string()))
                .unwrap_or_else(|| format!("{:?}", f.code));
            let raw = if f.code == FrictionCodeDto::Unclassified {
                Some(f.raw_code.clone())
            } else {
                None
            };
            *map.entry((code, raw)).or_insert(0) += 1;
        }
    }
    let mut out: Vec<FrictionCodeCountDto> = map
        .into_iter()
        .map(|((code, raw_code), count)| FrictionCodeCountDto {
            code,
            raw_code,
            count,
        })
        .collect();
    out.sort_by(|a, b| {
        b.count
            .cmp(&a.count)
            .then_with(|| a.code.cmp(&b.code))
            .then_with(|| a.raw_code.cmp(&b.raw_code))
    });
    out
}

pub fn blocked_phases_for_runs(runs: &[ProcessExecutionTelemetryDto]) -> Vec<BlockedPhaseCountDto> {
    let mut map: BTreeMap<(String, String), u64> = BTreeMap::new();
    for r in runs {
        for p in &r.phases {
            if p.status == ProcessExecutionStatusDto::Blocked {
                *map.entry((r.process_name.clone(), p.phase_name.clone()))
                    .or_insert(0) += 1;
            }
        }
    }
    map.into_iter()
        .map(|((process_name, phase_name), count)| BlockedPhaseCountDto {
            process_name,
            phase_name,
            count,
        })
        .collect()
}

pub fn build_item_report(
    mut runs: Vec<ProcessExecutionTelemetryDto>,
    tracker_ref: &str,
    generated_at_utc: String,
) -> ItemRollupReportDto {
    sort_for_rework(&mut runs);
    let (total_duration_ms, rework_duration_ms, rework_ratio) = compute_rework(&runs);
    ItemRollupReportDto {
        query_kind: "tracker_ref".into(),
        tracker_ref: tracker_ref.into(),
        runs_total: runs.len() as u64,
        total_duration_ms,
        rework_duration_ms,
        rework_ratio,
        blocked_phases: blocked_phases_for_runs(&runs),
        friction_codes: friction_counts(&runs),
        llm_usage: aggregate_llm(&runs),
        generated_at_utc,
    }
}
