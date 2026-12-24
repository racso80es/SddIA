//! Átomo de cancelación cooperativa (D-CANCEL); handlers POSIX permanecen en execute-process.

use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

static INTERRUPTED: AtomicBool = AtomicBool::new(false);
static LAST_SIGNUM: AtomicI32 = AtomicI32::new(0);

pub fn store_interrupted(signum: i32) {
    INTERRUPTED.store(true, Ordering::SeqCst);
    LAST_SIGNUM.store(signum, Ordering::SeqCst);
}

pub fn process_interrupted() -> bool {
    INTERRUPTED.load(Ordering::SeqCst)
}

pub fn request_cooperative_cancel() {
    INTERRUPTED.store(true, Ordering::SeqCst);
    #[cfg(unix)]
    LAST_SIGNUM.store(15, Ordering::SeqCst); // SIGTERM
    #[cfg(not(unix))]
    LAST_SIGNUM.store(0, Ordering::SeqCst);
}

pub fn take_interrupt_signum() -> Option<i32> {
    let n = LAST_SIGNUM.swap(0, Ordering::SeqCst);
    if n == 0 {
        None
    } else {
        Some(n)
    }
}

pub fn test_set_interrupted(signum: i32) {
    INTERRUPTED.store(true, Ordering::SeqCst);
    LAST_SIGNUM.store(signum, Ordering::SeqCst);
}

pub fn test_reset_interrupt() {
    INTERRUPTED.store(false, Ordering::SeqCst);
    LAST_SIGNUM.store(0, Ordering::SeqCst);
}