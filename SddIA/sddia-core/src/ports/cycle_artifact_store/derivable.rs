use serde_json::Value;

use super::error::CycleArtifactStoreError;

pub trait DerivableState: Sized {
    type Derived;
    fn compute_derived(payload: &Self) -> Self::Derived;
}

pub trait DerivableComputer: Send + Sync {
    fn compute_derived(&self, payload: &Value) -> Result<Value, CycleArtifactStoreError>;
}