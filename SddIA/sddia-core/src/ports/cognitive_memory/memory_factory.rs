//! Factory DI kernel-safe.

use std::collections::HashMap;
use std::sync::Arc;

use sddia_core_memory::cognitive::contract::REQUIRED_CONTRACT_RANGE;
use sddia_core_memory::cognitive::error::CognitiveMemoryError;
use sddia_core_memory::cognitive::port::CognitiveMemoryPort;
use sddia_core_memory::cognitive::version_gate::version_gate;

use super::memory_mock::InMemoryMemoryMock;

pub type MemoryBuilder =
    Box<dyn Fn() -> Result<Arc<dyn CognitiveMemoryPort>, CognitiveMemoryError> + Send + Sync>;

#[derive(Debug, Clone)]
pub struct BindingRole {
    pub provider: String,
    pub provider_version: String,
    pub implements_contract_version: String,
}

#[derive(Default)]
pub struct MemoryDiFactory {
    builders: HashMap<String, MemoryBuilder>,
    roles: HashMap<String, BindingRole>,
}

impl MemoryDiFactory {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_builder(&mut self, provider: impl Into<String>, builder: MemoryBuilder) {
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
                provider: "mock:in-memory-cognitive-memory".into(),
                provider_version: ">=1.0.0".into(),
                implements_contract_version: "1.0.0".into(),
            },
        );
        f.register_builder(
            "mock:in-memory-cognitive-memory",
            Box::new(|| {
                Ok(Arc::new(InMemoryMemoryMock::new()) as Arc<dyn CognitiveMemoryPort>)
            }),
        );
        f
    }

    pub fn resolve(&self, role: &str) -> Result<Arc<dyn CognitiveMemoryPort>, CognitiveMemoryError> {
        let binding = self.roles.get(role).ok_or_else(|| {
            CognitiveMemoryError::InvalidRequest(format!("unknown CognitiveMemory role '{role}'"))
        })?;

        version_gate(REQUIRED_CONTRACT_RANGE, &binding.implements_contract_version)?;

        let builder = self.builders.get(&binding.provider).ok_or_else(|| {
            CognitiveMemoryError::InvalidRequest(format!(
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
    use sddia_core_memory::cognitive::contract::HandshakeVersionRequest;

    #[test]
    fn test_role_resolves_memory_mock() {
        let f = MemoryDiFactory::with_test_role_defaults();
        let port = f.resolve("test").expect("resolve test");
        let hs = port
            .handshake_version(HandshakeVersionRequest {
                requested_range: REQUIRED_CONTRACT_RANGE.into(),
            })
            .expect("handshake");
        assert!(hs.compatible);
    }

    #[test]
    fn major_mismatch_on_role_is_rejected() {
        let mut f = MemoryDiFactory::with_test_role_defaults();
        f.register_role(
            "broken",
            BindingRole {
                provider: "mock:in-memory-cognitive-memory".into(),
                provider_version: ">=0.1.0".into(),
                implements_contract_version: "2.0.0".into(),
            },
        );
        match f.resolve("broken") {
            Err(CognitiveMemoryError::ContractVersionMismatch { .. }) => {}
            Ok(_) => panic!("expected ContractVersionMismatch"),
            Err(e) => panic!("unexpected err: {e}"),
        }
    }
}