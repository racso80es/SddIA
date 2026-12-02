//! Operaciones de librería cerradas (sin I/O directo).

mod check_open_acs;
mod read_validacion;
mod reseal_validacion;
mod resolve_persist_ref;
mod verify_diff_seal;

pub use check_open_acs::check_open_acs;
pub use read_validacion::read_validacion;
pub use reseal_validacion::reseal_validacion;
pub use resolve_persist_ref::resolve_persist_ref;
pub use verify_diff_seal::{verify_diff_seal, DiffSealVerdict};
