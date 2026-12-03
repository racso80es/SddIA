use crate::ports::state_digest::{DigestContext, DigestError, StateDigestPort};
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct FakeStateDigest {
    digest: Arc<Mutex<String>>,
}

impl FakeStateDigest {
    pub fn new(initial: impl Into<String>) -> Self {
        Self {
            digest: Arc::new(Mutex::new(initial.into())),
        }
    }

    pub fn set(&self, next: impl Into<String>) {
        *self.digest.lock().expect("fake digest lock") = next.into();
    }
}

impl StateDigestPort for FakeStateDigest {
    fn workspace_state_digest(&self, _ctx: &DigestContext) -> Result<String, DigestError> {
        Ok(self.digest.lock().expect("fake digest lock").clone())
    }
}
