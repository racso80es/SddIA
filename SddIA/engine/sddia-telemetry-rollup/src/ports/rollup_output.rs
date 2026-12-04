use crate::types::report::RollupReportDto;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum RollupOutputError {
    #[error("rollup output: {0}")]
    Message(String),
}

pub trait RollupOutputPort: Send + Sync {
    fn emit(&self, report: &RollupReportDto) -> Result<(), RollupOutputError>;
}
