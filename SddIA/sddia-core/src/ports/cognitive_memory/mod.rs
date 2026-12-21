//! Puerto `sddia.cognitive.memory` 1.1.0 — reexport wire desde `sddia-core-memory`.

pub mod memory_factory;
pub mod memory_mock;

pub use sddia_core_memory::cognitive::contract;
pub use sddia_core_memory::cognitive::contract_suite::run_cognitive_memory_contract_suite;
pub use sddia_core_memory::cognitive::error;
pub use sddia_core_memory::cognitive::port;
pub use sddia_core_memory::cognitive::version_gate;

#[cfg(test)]
mod wire_suite_mock_tests {
    use super::memory_mock::InMemoryMemoryMock;
    use super::run_cognitive_memory_contract_suite;

    #[test]
    fn suite_passes_on_memory_mock() {
        let mock = InMemoryMemoryMock::new();
        run_cognitive_memory_contract_suite(&mock);
    }
}