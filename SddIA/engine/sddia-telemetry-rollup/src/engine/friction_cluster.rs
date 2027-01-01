//! Evaluación reactiva de clústeres de fricción (AUT-165).
//! Ventana deslizante pura — sin FS / SystemTime / Instant.

use crate::engine::friction_normalize::{code_key, normalize_friction_entry};
use crate::engine::window::{format_utc_ord, parse_utc_ord};
use crate::ports::friction_cluster_dedupe::{FrictionClusterDedupePort, FrictionClusterError};
use crate::ports::kaizen_signal_sink::{KaizenRollupSignalDto, KaizenSignalSinkPort};
use crate::types::friction_cluster::{FrictionClusterConfig, FrictionClusterHitDto};
use crate::types::report::RollupError;
use sddia_io::ProcessExecutionTelemetryDto;
use std::collections::{BTreeMap, BTreeSet};

const SIGNAL_KIND: &str = "Kaizen_Friction_Cluster_Detected";

/// Ventana abierta a la izquierda, cerrada a la derecha: (anchor - hours, anchor].
pub fn filter_sliding_window(
    all: &[ProcessExecutionTelemetryDto],
    anchor_finished_at_utc: &str,
    window_hours: u64,
) -> Result<(Vec<ProcessExecutionTelemetryDto>, i64, i64), RollupError> {
    let anchor = parse_utc_ord(anchor_finished_at_utc).ok_or_else(|| {
        RollupError::Message(format!(
            "anchor_finished_at_utc inválido: {anchor_finished_at_utc}"
        ))
    })?;
    let window_secs = (window_hours as i64).saturating_mul(3600);
    let window_start = anchor.saturating_sub(window_secs);
    let mut out: Vec<_> = all
        .iter()
        .filter(|r| {
            parse_utc_ord(&r.finished_at_utc)
                .map(|t| t > window_start && t <= anchor)
                .unwrap_or(false)
        })
        .cloned()
        .collect();
    out.sort_by(|a, b| {
        a.finished_at_utc
            .cmp(&b.finished_at_utc)
            .then_with(|| a.execution_id.cmp(&b.execution_id))
    });
    Ok((out, window_start, anchor))
}

struct Acc {
    occurrences: u64,
    duration_ms_impacted: i64,
    execution_ids: Vec<String>,
    tracker_refs: Vec<String>,
    seen_exec: BTreeSet<String>,
    seen_tracker: BTreeSet<String>,
}

impl Acc {
    fn new() -> Self {
        Self {
            occurrences: 0,
            duration_ms_impacted: 0,
            execution_ids: Vec::new(),
            tracker_refs: Vec::new(),
            seen_exec: BTreeSet::new(),
            seen_tracker: BTreeSet::new(),
        }
    }

    fn push_run(&mut self, r: &ProcessExecutionTelemetryDto) {
        self.occurrences += 1;
        self.duration_ms_impacted = self
            .duration_ms_impacted
            .saturating_add(r.duration_ms.max(0));
        if self.seen_exec.insert(r.execution_id.clone()) {
            self.execution_ids.push(r.execution_id.clone());
        }
        if let Some(tr) = r.tracker_ref.as_ref() {
            if !tr.is_empty() && self.seen_tracker.insert(tr.clone()) {
                self.tracker_refs.push(tr.clone());
            }
        }
    }
}

/// Agrupa fricciones en ventana; no emite ni toca dedupe.
fn accumulate_friction_clusters(
    runs: &[ProcessExecutionTelemetryDto],
) -> BTreeMap<(String, Option<String>), Acc> {
    let mut map: BTreeMap<(String, Option<String>), Acc> = BTreeMap::new();
    for r in runs {
        for f in &r.friction_codes {
            let norm = normalize_friction_entry(f);
            let key = code_key(norm.code, &norm.raw_code);
            map.entry(key).or_insert_with(Acc::new).push_run(r);
        }
    }
    map
}

/// Formato estable: `{friction_code}|{raw_or_empty}|{window_started}|{window_ended}`.
pub fn build_dedupe_key(
    friction_code: &str,
    raw_code: Option<&str>,
    window_started_at_utc: &str,
    window_ended_at_utc: &str,
) -> String {
    let raw = raw_code.unwrap_or("");
    format!("{friction_code}|{raw}|{window_started_at_utc}|{window_ended_at_utc}")
}

pub fn evaluate_and_emit<K: KaizenSignalSinkPort>(
    all: &[ProcessExecutionTelemetryDto],
    anchor_finished_at_utc: &str,
    cfg: &FrictionClusterConfig,
    dedupe: &dyn FrictionClusterDedupePort,
    kaizen: &K,
) -> Result<Vec<FrictionClusterHitDto>, RollupError> {
    let cfg = cfg.normalized();
    let (runs, window_start_ord, window_end_ord) =
        filter_sliding_window(all, anchor_finished_at_utc, cfg.window_hours)?;
    let window_started_at_utc = format_utc_ord(window_start_ord);
    let window_ended_at_utc = format_utc_ord(window_end_ord);
    let groups = accumulate_friction_clusters(&runs);

    let mut hits = Vec::new();
    for ((friction_code, raw_code), acc) in groups {
        if acc.occurrences < cfg.threshold {
            continue;
        }
        let dedupe_key = build_dedupe_key(
            &friction_code,
            raw_code.as_deref(),
            &window_started_at_utc,
            &window_ended_at_utc,
        );
        let already = dedupe
            .already_emitted(&dedupe_key)
            .map_err(|e| RollupError::Message(e.to_string()))?;
        if already {
            continue;
        }
        let hit = FrictionClusterHitDto {
            friction_code: friction_code.clone(),
            raw_code: raw_code.clone(),
            occurrences: acc.occurrences,
            threshold: cfg.threshold,
            window_hours: cfg.window_hours,
            execution_ids: acc.execution_ids,
            tracker_refs: acc.tracker_refs,
            window_started_at_utc: window_started_at_utc.clone(),
            window_ended_at_utc: window_ended_at_utc.clone(),
            dedupe_key: dedupe_key.clone(),
            duration_ms_impacted: acc.duration_ms_impacted,
        };
        let payload = serde_json::to_value(&hit)
            .map_err(|e| RollupError::Message(e.to_string()))?;
        kaizen
            .emit_signal(&KaizenRollupSignalDto {
                kind: SIGNAL_KIND.into(),
                payload,
            })
            .map_err(|e| RollupError::Message(e.to_string()))?;
        dedupe
            .mark_emitted(&dedupe_key, &hit)
            .map_err(|e: FrictionClusterError| RollupError::Message(e.to_string()))?;
        hits.push(hit);
    }
    // Orden estable: dedupe_key asc
    hits.sort_by(|a, b| a.dedupe_key.cmp(&b.dedupe_key));
    Ok(hits)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::fake_friction_dedupe::FakeFrictionClusterDedupe;
    use crate::testing::fake_kaizen_signal_sink::FakeKaizenSignalSink;
    use sddia_io::{
        FrictionCodeDto, FrictionCodeEntryDto, LlmUsageDto, LlmUsageSourceDto,
        ProcessExecutionStatusDto, ProcessExecutionTelemetryDto,
    };

    fn sample(
        id: &str,
        finished: &str,
        frictions: Vec<(&str, FrictionCodeDto)>,
        tracker: Option<&str>,
    ) -> ProcessExecutionTelemetryDto {
        ProcessExecutionTelemetryDto {
            event_id: format!("e-{id}"),
            execution_id: id.into(),
            correlation_id: None,
            tracker_ref: tracker.map(|s| s.into()),
            process_name: "feature".into(),
            started_at_utc: finished.into(),
            finished_at_utc: finished.into(),
            duration_ms: 10,
            exit_code: 0,
            status: ProcessExecutionStatusDto::Failed,
            phases: vec![],
            friction_codes: frictions
                .into_iter()
                .map(|(raw, code)| FrictionCodeEntryDto {
                    code,
                    raw_code: raw.into(),
                })
                .collect(),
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
        }
    }

    #[test]
    fn ac_cluster_three_emits_one() {
        let rows = vec![
            sample(
                "a",
                "2026-12-04T01:00:00Z",
                vec![("loop_detected", FrictionCodeDto::ProcessFracturedLoop)],
                Some("AUT-1"),
            ),
            sample(
                "b",
                "2026-12-04T02:00:00Z",
                vec![("loop_detected", FrictionCodeDto::ProcessFracturedLoop)],
                Some("AUT-1"),
            ),
            sample(
                "c",
                "2026-12-04T03:00:00Z",
                vec![("loop_detected", FrictionCodeDto::ProcessFracturedLoop)],
                Some("AUT-2"),
            ),
        ];
        let sink = FakeKaizenSignalSink::new();
        let dedupe = FakeFrictionClusterDedupe::new();
        let cfg = FrictionClusterConfig::default();
        let hits = evaluate_and_emit(&rows, "2026-12-04T03:00:00Z", &cfg, &dedupe, &sink)
            .expect("eval");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].occurrences, 3);
        assert_eq!(hits[0].duration_ms_impacted, 30);
        assert_eq!(sink.signals().len(), 1);
        assert_eq!(sink.signals()[0].kind, SIGNAL_KIND);
    }

    #[test]
    fn ac_cluster_two_emits_zero() {
        let rows = vec![
            sample(
                "a",
                "2026-12-04T01:00:00Z",
                vec![("loop_detected", FrictionCodeDto::ProcessFracturedLoop)],
                None,
            ),
            sample(
                "b",
                "2026-12-04T02:00:00Z",
                vec![("loop_detected", FrictionCodeDto::ProcessFracturedLoop)],
                None,
            ),
        ];
        let sink = FakeKaizenSignalSink::new();
        let dedupe = FakeFrictionClusterDedupe::new();
        let hits = evaluate_and_emit(
            &rows,
            "2026-12-04T02:00:00Z",
            &FrictionClusterConfig::default(),
            &dedupe,
            &sink,
        )
        .unwrap();
        assert!(hits.is_empty());
        assert!(sink.is_empty());
    }

    #[test]
    fn ac_cluster_third_outside_window_zero() {
        let rows = vec![
            sample(
                "a",
                "2026-12-02T01:00:00Z",
                vec![("loop_detected", FrictionCodeDto::ProcessFracturedLoop)],
                None,
            ),
            sample(
                "b",
                "2026-12-02T02:00:00Z",
                vec![("loop_detected", FrictionCodeDto::ProcessFracturedLoop)],
                None,
            ),
            sample(
                "c",
                "2026-12-04T03:00:00Z",
                vec![("loop_detected", FrictionCodeDto::ProcessFracturedLoop)],
                None,
            ),
        ];
        let sink = FakeKaizenSignalSink::new();
        let dedupe = FakeFrictionClusterDedupe::new();
        let hits = evaluate_and_emit(
            &rows,
            "2026-12-04T03:00:00Z",
            &FrictionClusterConfig::default(),
            &dedupe,
            &sink,
        )
        .unwrap();
        assert!(hits.is_empty());
        assert!(sink.is_empty());
    }

    #[test]
    fn ac_cluster_fourth_same_window_no_dupe() {
        let rows = vec![
            sample(
                "a",
                "2026-12-04T01:00:00Z",
                vec![("loop_detected", FrictionCodeDto::ProcessFracturedLoop)],
                None,
            ),
            sample(
                "b",
                "2026-12-04T02:00:00Z",
                vec![("loop_detected", FrictionCodeDto::ProcessFracturedLoop)],
                None,
            ),
            sample(
                "c",
                "2026-12-04T03:00:00Z",
                vec![("loop_detected", FrictionCodeDto::ProcessFracturedLoop)],
                None,
            ),
            sample(
                "d",
                "2026-12-04T04:00:00Z",
                vec![("loop_detected", FrictionCodeDto::ProcessFracturedLoop)],
                None,
            ),
        ];
        let sink = FakeKaizenSignalSink::new();
        let dedupe = FakeFrictionClusterDedupe::new();
        let cfg = FrictionClusterConfig::default();
        let h1 = evaluate_and_emit(&rows[..3], "2026-12-04T03:00:00Z", &cfg, &dedupe, &sink)
            .unwrap();
        assert_eq!(h1.len(), 1);
        let h2 = evaluate_and_emit(&rows, "2026-12-04T04:00:00Z", &cfg, &dedupe, &sink).unwrap();
        assert!(h2.is_empty());
        assert_eq!(sink.signals().len(), 1);
    }

    /// Estímulo del suscriptor `Raw_Execution_Finished` → `evaluate_and_emit`.
    /// Tres runs Unclassified con raw clasificable deben emitir el código canónico.
    #[test]
    fn aut260_cluster_reclassifies_unclassified_like_pareto() {
        let raw = "diff material sin evolution correlacionada";
        let rows = vec![
            sample(
                "aut260-a",
                "2026-12-16T10:00:00Z",
                vec![(raw, FrictionCodeDto::Unclassified)],
                Some("AUT-260"),
            ),
            sample(
                "aut260-b",
                "2026-12-16T11:00:00Z",
                vec![(raw, FrictionCodeDto::Unclassified)],
                Some("AUT-260"),
            ),
            sample(
                "aut260-c",
                "2026-12-16T12:00:00Z",
                vec![(raw, FrictionCodeDto::Unclassified)],
                Some("AUT-260"),
            ),
        ];
        let sink = FakeKaizenSignalSink::new();
        let dedupe = FakeFrictionClusterDedupe::new();
        let cfg = FrictionClusterConfig::default();
        let hits = evaluate_and_emit(&rows, "2026-12-16T12:00:00Z", &cfg, &dedupe, &sink)
            .expect("eval Raw_Execution_Finished cluster");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].friction_code, "EVOL_MATERIAL_UNREGISTERED");
        assert_ne!(hits[0].friction_code, "UNCLASSIFIED");
        assert!(hits[0].raw_code.is_none());
        assert_eq!(hits[0].occurrences, 3);
        assert_eq!(sink.signals().len(), 1);
        assert_eq!(sink.signals()[0].kind, "Kaizen_Friction_Cluster_Detected");
        let pareto = crate::engine::pareto::friction_pareto(&rows);
        assert_eq!(pareto.len(), 1);
        assert_eq!(pareto[0].code, hits[0].friction_code);
    }

    #[test]
    fn aut260_classified_entry_is_not_remapped() {
        let rows = vec![
            sample(
                "aut260-k1",
                "2026-12-16T10:00:00Z",
                vec![(
                    "diff material sin evolution correlacionada",
                    FrictionCodeDto::ProcessFracturedLoop,
                )],
                None,
            ),
            sample(
                "aut260-k2",
                "2026-12-16T11:00:00Z",
                vec![(
                    "diff material sin evolution correlacionada",
                    FrictionCodeDto::ProcessFracturedLoop,
                )],
                None,
            ),
            sample(
                "aut260-k3",
                "2026-12-16T12:00:00Z",
                vec![(
                    "diff material sin evolution correlacionada",
                    FrictionCodeDto::ProcessFracturedLoop,
                )],
                None,
            ),
        ];
        let sink = FakeKaizenSignalSink::new();
        let dedupe = FakeFrictionClusterDedupe::new();
        let hits = evaluate_and_emit(
            &rows,
            "2026-12-16T12:00:00Z",
            &FrictionClusterConfig::default(),
            &dedupe,
            &sink,
        )
        .expect("classified stays");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].friction_code, "PROCESS_FRACTURED_LOOP");
        assert_ne!(hits[0].friction_code, "EVOL_MATERIAL_UNREGISTERED");
    }

    #[test]
    fn aut263_zero_threshold_and_window_normalize_to_defaults() {
        let cfg = FrictionClusterConfig {
            threshold: 0,
            window_hours: 0,
        }
        .normalized();
        assert_eq!(cfg.threshold, 3);
        assert_eq!(cfg.window_hours, 24);
        let fallback = FrictionClusterConfig::from_optional(Some(0), None);
        assert_eq!(fallback.threshold, 3);
        assert_eq!(fallback.window_hours, 24);
        let custom = FrictionClusterConfig::from_optional(Some(5), Some(2));
        assert_eq!(custom.threshold, 5);
        assert_eq!(custom.window_hours, 2);
        let wire = serde_json::to_value(FrictionClusterConfig::default()).unwrap();
        let back: FrictionClusterConfig = serde_json::from_value(wire).unwrap();
        assert_eq!(back, FrictionClusterConfig::default());
        let partial: FrictionClusterConfig = serde_json::from_value(serde_json::json!({})).unwrap();
        assert_eq!(partial.threshold, 3);
        assert_eq!(partial.window_hours, 24);
    }
}
