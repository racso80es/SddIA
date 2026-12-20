//! Puerto `sddia.cognitive.memory` 1.1.0 — memoria cognitiva DOMAIN_BLIND.

pub mod contract;
pub mod contract_suite;
pub mod error;
pub mod memory_factory;
pub mod memory_mock;
pub mod port;
pub mod version_gate;

pub use contract_suite::run_cognitive_memory_contract_suite;