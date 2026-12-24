pub mod adapters {
    pub use sddia_aduana::engine::execution_guard::adapters::*;
}
pub mod child_registry {
    pub use sddia_aduana::engine::execution_guard::child_registry::*;
}
pub mod hooks {
    pub use sddia_aduana::engine::execution_guard::hooks::*;
}

pub use hooks::{ExecutionGuardSession, FractureHookResult};

#[cfg(test)]
mod aut233_event_1_execute_process;