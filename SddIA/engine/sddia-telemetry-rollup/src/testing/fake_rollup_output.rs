use crate::ports::rollup_output::{RollupOutputError, RollupOutputPort};
use crate::types::report::RollupReportDto;
use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
pub struct FakeRollupOutput {
    reports: Arc<Mutex<Vec<RollupReportDto>>>,
}

impl FakeRollupOutput {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn reports(&self) -> Vec<RollupReportDto> {
        self.reports.lock().expect("lock").clone()
    }

    pub fn last(&self) -> Option<RollupReportDto> {
        self.reports.lock().expect("lock").last().cloned()
    }
}

impl RollupOutputPort for FakeRollupOutput {
    fn emit(&self, report: &RollupReportDto) -> Result<(), RollupOutputError> {
        self.reports
            .lock()
            .map_err(|e| RollupOutputError::Message(e.to_string()))?
            .push(report.clone());
        Ok(())
    }
}
