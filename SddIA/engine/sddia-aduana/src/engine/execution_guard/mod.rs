//! Composition root MAN-30 — adapters productivos; sin lógica de umbral en este crate salvo cableado.

pub mod adapters;
pub mod child_registry;
mod composition;
pub mod hooks;

pub use hooks::{ExecutionGuardSession, FractureHookResult};

#[cfg(test)]
mod tests;

#[cfg(test)]
mod aut233_vaccines;