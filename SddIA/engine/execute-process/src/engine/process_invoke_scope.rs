//! Ámbito thread-local del proceso activo (Cerbero/peaje en invocaciones anidadas, AUT-354).

use crate::core::resolver::ProcessDef;
use serde_json::Value;
use std::cell::RefCell;

struct ActiveScope {
    process_name: String,
    process_def: ProcessDef,
    process_inputs: Value,
}

thread_local! {
    static ACTIVE: RefCell<Option<ActiveScope>> = const { RefCell::new(None) };
}

pub struct ProcessInvokeGuard {
    _private: (),
}

impl ProcessInvokeGuard {
    pub fn new(process_name: String, process_def: ProcessDef, process_inputs: Value) -> Self {
        ACTIVE.with(|cell| {
            *cell.borrow_mut() = Some(ActiveScope {
                process_name,
                process_def,
                process_inputs,
            });
        });
        Self { _private: () }
    }
}

impl Drop for ProcessInvokeGuard {
    fn drop(&mut self) {
        ACTIVE.with(|cell| {
            *cell.borrow_mut() = None;
        });
    }
}

pub fn active_process_name() -> Option<String> {
    ACTIVE.with(|cell| cell.borrow().as_ref().map(|s| s.process_name.clone()))
}

pub fn requester_policies_from_scope() -> Vec<String> {
    ACTIVE.with(|cell| {
        cell.borrow()
            .as_ref()
            .map(|s| {
                super::cerbero_di_rbac::resolve_requester_policies(
                    &s.process_def,
                    &s.process_inputs,
                )
            })
            .unwrap_or_default()
    })
}