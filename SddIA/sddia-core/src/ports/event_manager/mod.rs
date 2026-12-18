//! Puerto `eda.event_manager` **2.1.0** / `EventUri` (AUT-219 / MAN-43; supersede MAN-32/35/40 T0).

mod contract;
mod contract_suite;
mod error;
mod event_manager_factory;
mod event_query;
mod memory_mock;
mod port;
mod runtime_bridge;
mod version_gate;

pub use contract::*;
pub use contract_suite::{
    aut291_subscribe_contract_suite, run_event_manager_contract_suite,
    run_event_manager_contract_suite_ephemeral,
};
pub use error::*;
pub use event_query::{
    clamp_subscribe_limit, filter_and_page_events, filter_subscription_rows,
    filter_terminal_events, indexed_from_parts, level_for_subscription_uri,
    normalize_subscribe_levels, page_deliveries, page_subscribe_rows, paginate_subscribe_request,
    SubscriptionEntry,
};
pub use event_manager_factory::*;
pub use memory_mock::*;
pub use port::*;
pub use runtime_bridge::*;
pub use version_gate::*;
