//! Puerto `sddia.cognitive.memory` 1.0.0 — memoria cognitiva DOMAIN_BLIND.

mod contract;
mod contract_suite;
mod error;
mod memory_factory;
mod memory_mock;
mod port;
mod version_gate;

pub use contract::*;
pub use contract_suite::run_cognitive_memory_contract_suite;
pub use error::*;
pub use memory_factory::*;
pub use memory_mock::*;
pub use port::*;
pub use version_gate::*;