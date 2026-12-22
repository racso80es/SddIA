//! Factory DI para puerto de ciclo + store dual.

use std::collections::HashMap;
use std::sync::Arc;

use super::contract::REQUIRED_CONTRACT_RANGE;
use super::dual_port::DualArtifactStore;
use super::error::CycleArtifactStoreError;
use super::memory_mock::InMemoryCycleArtifactStore;
use super::port::CycleArtifactStorePort;
use super::version_gate::version_gate;

pub type CycleArtifactStoreBuilder = Box<
    dyn Fn() -> Result<CycleArtifactStoreBinding, CycleArtifactStoreError> + Send + Sync,
>;

#[derive(Debug, Clone)]
pub struct BindingRole {
    pub provider: String,
    pub provider_version: String,
    pub implements_contract_version: String,
}

pub struct CycleArtifactStoreBinding {
    pub cycle: Arc<dyn CycleArtifactStorePort>,
    pub dual: Arc<dyn DualArtifactStore>,
}

#[derive(Default)]
pub struct CycleArtifactStoreDiFactory {
    builders: HashMap<String, CycleArtifactStoreBuilder>,
    roles: HashMap<String, BindingRole>,
}

impl CycleArtifactStoreDiFactory {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_builder(
        &mut self,
        provider: impl Into<String>,
        builder: CycleArtifactStoreBuilder,
    ) {
        self.builders.insert(provider.into(), builder);
    }

    pub fn register_role(&mut self, role: impl Into<String>, binding: BindingRole) {
        self.roles.insert(role.into(), binding);
    }

    pub fn with_test_role_defaults() -> Self {
        let mut f = Self::new();
        f.register_role(
            "test",
            BindingRole {
                provider: "mock:in-memory-cycle-artifact-store".into(),
                provider_version: ">=1.0.0".into(),
                implements_contract_version: super::contract::CONTRACT_VERSION.into(),
            },
        );
        f.register_builder(
            "mock:in-memory-cycle-artifact-store",
            Box::new(|| {
                let mock = Arc::new(InMemoryCycleArtifactStore::new());
                let cycle = Arc::clone(&mock) as Arc<dyn CycleArtifactStorePort>;
                let dual = Arc::clone(&mock) as Arc<dyn DualArtifactStore>;
                Ok(CycleArtifactStoreBinding { cycle, dual })
            }),
        );
        f
    }

    pub fn resolve(&self, role: &str) -> Result<CycleArtifactStoreBinding, CycleArtifactStoreError> {
        let binding = self.roles.get(role).ok_or_else(|| {
            CycleArtifactStoreError::InvalidRequest(format!(
                "unknown CycleArtifactStore role '{role}'"
            ))
        })?;

        version_gate(
            REQUIRED_CONTRACT_RANGE,
            &binding.implements_contract_version,
        )?;

        let builder = self.builders.get(&binding.provider).ok_or_else(|| {
            CycleArtifactStoreError::InvalidRequest(format!(
                "no builder registered for provider '{}'",
                binding.provider
            ))
        })?;

        builder()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::cycle_artifact_store::memory_mock::InMemoryCycleArtifactStore;
    use crate::ports::cycle_artifact_store::contract_suite::run_cycle_port_regression_suite;
    use crate::ports::cycle_artifact_store::contract_suite::run_dual_artifact_store_contract_suite;
    use crate::ports::cycle_artifact_store::contract_suite::run_dual_artifact_store_error_coverage_suite;
    use crate::ports::cycle_artifact_store::derivable::DerivableComputer;
    use serde_json::Value;

    #[test]
    fn test_role_resolves_and_runs_suites() {
        struct EchoComputer;
        impl DerivableComputer for EchoComputer {
            fn compute_derived(
                &self,
                payload: &Value,
            ) -> Result<Value, CycleArtifactStoreError> {
                Ok(payload.clone())
            }
        }
        let f = CycleArtifactStoreDiFactory::with_test_role_defaults();
        let binding = f.resolve("test").expect("resolve");
        run_cycle_port_regression_suite(binding.cycle.as_ref());
        run_dual_artifact_store_contract_suite(binding.dual.as_ref(), &EchoComputer);
        let concrete = InMemoryCycleArtifactStore::new();
        run_dual_artifact_store_error_coverage_suite(&concrete, &EchoComputer);
    }
}