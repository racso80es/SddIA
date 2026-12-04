use crate::ports::rollup_output::{RollupOutputError, RollupOutputPort};
use crate::types::report::RollupReportDto;
use std::io::{self, Write};

pub struct StdoutJsonRollupOutput;

impl RollupOutputPort for StdoutJsonRollupOutput {
    fn emit(&self, report: &RollupReportDto) -> Result<(), RollupOutputError> {
        // Emisión cruda del report; el envelope CLI lo arma sddia-qa.
        let body = serde_json::to_string(report)
            .map_err(|e| RollupOutputError::Message(e.to_string()))?;
        let mut out = io::stdout().lock();
        writeln!(out, "{body}").map_err(|e| RollupOutputError::Message(e.to_string()))?;
        Ok(())
    }
}

/// Emite sin escribir (tests / composition que serializa envelope aparte).
pub struct NoopRollupOutput;

impl RollupOutputPort for NoopRollupOutput {
    fn emit(&self, _report: &RollupReportDto) -> Result<(), RollupOutputError> {
        Ok(())
    }
}
