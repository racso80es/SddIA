use crate::ports::kaizen_signal_sink::{
    KaizenRollupSignalDto, KaizenSignalError, KaizenSignalSinkPort,
};
use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
pub struct FakeKaizenSignalSink {
    signals: Arc<Mutex<Vec<KaizenRollupSignalDto>>>,
}

impl FakeKaizenSignalSink {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn signals(&self) -> Vec<KaizenRollupSignalDto> {
        self.signals.lock().expect("lock").clone()
    }

    pub fn is_empty(&self) -> bool {
        self.signals.lock().expect("lock").is_empty()
    }
}

impl KaizenSignalSinkPort for FakeKaizenSignalSink {
    fn emit_signal(&self, signal: &KaizenRollupSignalDto) -> Result<(), KaizenSignalError> {
        self.signals
            .lock()
            .map_err(|e| KaizenSignalError::Message(e.to_string()))?
            .push(signal.clone());
        Ok(())
    }
}
