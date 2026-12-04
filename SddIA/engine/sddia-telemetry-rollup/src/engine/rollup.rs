//! TelemetryRollupEngine — composition de puertos DI.

use crate::engine::item::{build_item_report, filter_by_tracker};
use crate::engine::window::{build_window_report, filter_by_window};
use crate::ports::kaizen_signal_sink::KaizenSignalSinkPort;
use crate::ports::rollup_output::RollupOutputPort;
use crate::ports::telemetry_source::TelemetrySourcePort;
use crate::types::query::RollupQuery;
use crate::types::report::{RollupError, RollupReportDto};
use sddia_process_guard::ClockPort;

pub struct TelemetryRollupEngine<S, O, C, K> {
    source: S,
    output: O,
    clock: C,
    #[allow(dead_code)]
    kaizen: K,
}

impl<S, O, C, K> TelemetryRollupEngine<S, O, C, K>
where
    S: TelemetrySourcePort,
    O: RollupOutputPort,
    C: ClockPort,
    K: KaizenSignalSinkPort,
{
    pub fn new(source: S, output: O, clock: C, kaizen: K) -> Self {
        Self {
            source,
            output,
            clock,
            kaizen,
        }
    }

    /// Ola 2: inyecta KaizenSignalSinkPort pero no invoca emit_signal en caminos felices.
    pub fn run(&self, query: RollupQuery) -> Result<RollupReportDto, RollupError> {
        let all = self.source.load_executions()?;
        let generated_at_utc = self.clock.now_utc();

        let report = match query {
            RollupQuery::ByTrackerRef { tracker_ref } => {
                let runs = filter_by_tracker(&all, &tracker_ref);
                RollupReportDto::Item(build_item_report(runs, &tracker_ref, generated_at_utc))
            }
            RollupQuery::ByWindow {
                since_utc,
                until_utc,
            } => {
                let runs = filter_by_window(&all, &since_utc, &until_utc);
                RollupReportDto::Window(build_window_report(
                    runs,
                    &since_utc,
                    &until_utc,
                    generated_at_utc,
                ))
            }
        };

        self.output.emit(&report)?;
        Ok(report)
    }
}
