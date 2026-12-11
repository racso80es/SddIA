//! Contención de lock Redb / store — re-export desde composition root (AUT-220).

pub use sddia_event_manager_host::{
    is_store_lock_contention_message, F_EDA_STORE_LOCK_CONTENTION, STORE_LOCK_CONTENTION,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_redb_and_refine_literals() {
        assert!(is_store_lock_contention_message(
            "Database already open. Cannot acquire lock."
        ));
        assert!(is_store_lock_contention_message("StoreError::Locked: busy"));
        assert!(!is_store_lock_contention_message("raw_idea requerido"));
    }
}