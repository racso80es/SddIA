//! Histéresis determinista de anomalías. Sin `std::fs` ni reloj de sistema.

use sddia_io::{AnomalyRecord, AnomalyStatus};

/// Umbral efectivo cuando la configuración llega en `0`.
pub const SAFE_CLEAN_WINDOWS_THRESHOLD: u64 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReobservationPath {
    Accumulate,
    PendingTriage,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HysteresisDecision {
    pub record: AnomalyRecord,
    pub write: bool,
    pub transitioned: bool,
}

pub fn resolve_clean_windows_threshold(configured: u64) -> u64 {
    if configured == 0 {
        SAFE_CLEAN_WINDOWS_THRESHOLD
    } else {
        configured
    }
}

pub fn is_terminal(status: AnomalyStatus) -> bool {
    matches!(
        status,
        AnomalyStatus::Promoted | AnomalyStatus::Linked | AnomalyStatus::Dismissed
    )
}

/// Reaparición: estados terminales intactos; el resto vuelve a activo y pierde la histéresis.
pub fn reobserve(mut record: AnomalyRecord, path: ReobservationPath) -> AnomalyRecord {
    if is_terminal(record.status) {
        return record;
    }
    record.status = match path {
        ReobservationPath::PendingTriage => AnomalyStatus::PendingTriage,
        ReobservationPath::Accumulate => match record.status {
            AnomalyStatus::PendingTriage => AnomalyStatus::PendingTriage,
            _ => AnomalyStatus::Observed,
        },
    };
    record.clean_windows_count = 0;
    record.recovered_at_utc = None;
    record
}

/// Ausencia en la ventana actual. `Recovered` y terminales no se reescriben.
pub fn decide_absence(
    mut record: AnomalyRecord,
    evaluated_at_utc: &str,
    configured_threshold: u64,
) -> HysteresisDecision {
    if is_terminal(record.status) || record.status == AnomalyStatus::Recovered {
        return HysteresisDecision {
            record,
            write: false,
            transitioned: false,
        };
    }
    let threshold = resolve_clean_windows_threshold(configured_threshold);
    let next = record.clean_windows_count.saturating_add(1);
    record.clean_windows_count = next;
    let transitioned = next >= threshold;
    if transitioned {
        record.status = AnomalyStatus::Recovered;
        record.recovered_at_utc = Some(evaluated_at_utc.to_string());
    }
    HysteresisDecision {
        record,
        write: true,
        transitioned,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sddia_io::{FrictionCodeDto, FrictionOrigin, FrictionSeverity};

    fn record(status: AnomalyStatus, windows: u64, recovered: Option<&str>) -> AnomalyRecord {
        AnomalyRecord {
            fingerprint: "friction|PEGAMENTO_COGNITIVO|ctx".into(),
            code: FrictionCodeDto::PegamentoCognitivo,
            raw_code: None,
            severity: FrictionSeverity::Friction,
            origin: FrictionOrigin::Engine,
            status,
            occurrences: 1,
            duration_ms_impacted: 1,
            pareto_score: 1.0,
            execution_ids: Vec::new(),
            tracker_refs: Vec::new(),
            first_seen_at_utc: "2026-12-16T00:00:00Z".into(),
            last_seen_at_utc: "2026-12-16T00:00:00Z".into(),
            tracker_ref: None,
            dismiss_reason: None,
            telegram_notified_at_utc: None,
            recovered_at_utc: recovered.map(str::to_string),
            clean_windows_count: windows,
        }
    }

    #[test]
    fn aut264_threshold_zero_resolves_to_safe_default() {
        assert_eq!(
            resolve_clean_windows_threshold(0),
            SAFE_CLEAN_WINDOWS_THRESHOLD
        );
        assert_eq!(resolve_clean_windows_threshold(4), 4);
    }

    #[test]
    fn aut264_clean_windows_progress_then_recover_at_n() {
        let n = 3u64;
        let mut current = record(AnomalyStatus::Observed, 0, None);
        for step in 1..n {
            let decision = decide_absence(current, "2026-12-16T01:00:00Z", n);
            assert!(decision.write);
            assert!(!decision.transitioned);
            assert_eq!(decision.record.status, AnomalyStatus::Observed);
            assert_eq!(decision.record.clean_windows_count, step);
            assert!(decision.record.recovered_at_utc.is_none());
            current = decision.record;
        }
        let closed = decide_absence(current, "2026-12-16T03:00:00Z", n);
        assert!(closed.write && closed.transitioned);
        assert_eq!(closed.record.status, AnomalyStatus::Recovered);
        assert_eq!(closed.record.clean_windows_count, n);
        assert_eq!(
            closed.record.recovered_at_utc.as_deref(),
            Some("2026-12-16T03:00:00Z")
        );
    }

    #[test]
    fn aut264_reobserve_resets_counter_and_reactivates_recovered() {
        let cooling = record(AnomalyStatus::PendingTriage, 2, None);
        let reset = reobserve(cooling, ReobservationPath::Accumulate);
        assert_eq!(reset.status, AnomalyStatus::PendingTriage);
        assert_eq!(reset.clean_windows_count, 0);
        assert!(reset.recovered_at_utc.is_none());

        let recovered = record(AnomalyStatus::Recovered, 3, Some("2026-12-16T03:00:00Z"));
        let via_accumulate = reobserve(recovered.clone(), ReobservationPath::Accumulate);
        assert_eq!(via_accumulate.status, AnomalyStatus::Observed);
        assert_eq!(via_accumulate.clean_windows_count, 0);
        assert!(via_accumulate.recovered_at_utc.is_none());
        let via_triage = reobserve(recovered, ReobservationPath::PendingTriage);
        assert_eq!(via_triage.status, AnomalyStatus::PendingTriage);
        assert_eq!(via_triage.clean_windows_count, 0);
        assert!(via_triage.recovered_at_utc.is_none());
    }

    #[test]
    fn aut264_recovered_sweep_is_idempotent_and_terminals_stay() {
        let recovered = record(AnomalyStatus::Recovered, 3, Some("2026-12-16T03:00:00Z"));
        let again = decide_absence(recovered.clone(), "2026-12-16T04:00:00Z", 3);
        assert!(!again.write);
        assert_eq!(again.record, recovered);

        for status in [
            AnomalyStatus::Promoted,
            AnomalyStatus::Linked,
            AnomalyStatus::Dismissed,
        ] {
            let terminal = record(status, 4, Some("2026-12-16T03:00:00Z"));
            let swept = decide_absence(terminal.clone(), "2026-12-16T05:00:00Z", 1);
            assert!(!swept.write);
            assert_eq!(swept.record, terminal);
            let seen = reobserve(terminal.clone(), ReobservationPath::Accumulate);
            assert_eq!(seen, terminal);
        }
    }
}
