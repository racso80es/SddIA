//! Composition root MAN-30 — adapters productivos; sin lógica de umbral en este crate salvo cableado.

pub mod adapters;
mod composition;
pub mod hooks;

pub use hooks::{ExecutionGuardSession, FractureHookResult};

#[cfg(test)]
mod tests;