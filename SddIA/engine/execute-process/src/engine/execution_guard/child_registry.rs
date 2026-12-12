//! Registro compartido PGID del hijo activo (adaptador AUT-233).

use std::sync::{Mutex, OnceLock};

#[derive(Default)]
pub struct ActiveChildRegistry {
    pgid: Mutex<Option<u32>>,
}

impl ActiveChildRegistry {
    pub fn set_active_pgid(&self, pgid: u32) {
        *self.pgid.lock().unwrap_or_else(|e| e.into_inner()) = Some(pgid);
    }

    pub fn clear(&self) {
        *self.pgid.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }

    pub fn active_pgid(&self) -> Option<u32> {
        *self.pgid.lock().unwrap_or_else(|e| e.into_inner())
    }
}

static SHARED: OnceLock<std::sync::Arc<ActiveChildRegistry>> = OnceLock::new();

pub fn shared_active_child_registry() -> std::sync::Arc<ActiveChildRegistry> {
    SHARED
        .get_or_init(|| std::sync::Arc::new(ActiveChildRegistry::default()))
        .clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aut233_registry_set_clear() {
        let r = ActiveChildRegistry::default();
        assert_eq!(r.active_pgid(), None);
        r.set_active_pgid(4242);
        assert_eq!(r.active_pgid(), Some(4242));
        r.clear();
        assert_eq!(r.active_pgid(), None);
    }
}