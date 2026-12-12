//! Señales POSIX cooperativas para orquestación foreground (AUT-230).
//!
//! El manejador solo levanta átomos; toda limpieza ocurre en el hilo principal.

use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

static INTERRUPTED: AtomicBool = AtomicBool::new(false);
static LAST_SIGNUM: AtomicI32 = AtomicI32::new(0);

#[cfg(unix)]
fn register_signal(signum: i32) -> Result<(), String> {
    unsafe {
        let mut sa: libc::sigaction = std::mem::zeroed();
        sa.sa_sigaction = signal_handler as *const () as usize;
        sa.sa_flags = libc::SA_RESTART;
        libc::sigemptyset(&mut sa.sa_mask);
        if libc::sigaction(signum, &sa, std::ptr::null_mut()) != 0 {
            return Err(format!("sigaction({signum}): {}", std::io::Error::last_os_error()));
        }
    }
    Ok(())
}

#[cfg(unix)]
extern "C" fn signal_handler(signum: libc::c_int) {
    INTERRUPTED.store(true, Ordering::SeqCst);
    LAST_SIGNUM.store(signum as i32, Ordering::SeqCst);
}

/// Instala manejadores para `SIGINT` y `SIGTERM` (Unix). Idempotente best-effort.
pub fn install_process_signal_handlers() -> Result<(), String> {
    #[cfg(unix)]
    {
        register_signal(libc::SIGINT)?;
        register_signal(libc::SIGTERM)?;
    }
    #[cfg(not(unix))]
    {
        let _ = ();
    }
    Ok(())
}

pub fn process_interrupted() -> bool {
    INTERRUPTED.load(Ordering::SeqCst)
}

/// Cancelación cooperativa desde watchdog (productivo; sin handler POSIX).
pub fn request_cooperative_cancel() {
    INTERRUPTED.store(true, Ordering::SeqCst);
    #[cfg(unix)]
    LAST_SIGNUM.store(libc::SIGTERM, Ordering::SeqCst);
}

pub fn take_interrupt_signum() -> Option<i32> {
    let n = LAST_SIGNUM.swap(0, Ordering::SeqCst);
    if n == 0 {
        None
    } else {
        Some(n)
    }
}

#[cfg(test)]
pub fn test_set_interrupted(signum: i32) {
    INTERRUPTED.store(true, Ordering::SeqCst);
    LAST_SIGNUM.store(signum, Ordering::SeqCst);
}

#[cfg(test)]
pub fn test_reset_interrupt() {
    INTERRUPTED.store(false, Ordering::SeqCst);
    LAST_SIGNUM.store(0, Ordering::SeqCst);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(unix)]
    fn aut230_process_signals_flag_and_signum() {
        test_reset_interrupt();
        assert!(!process_interrupted());
        test_set_interrupted(libc::SIGTERM);
        assert!(process_interrupted());
        assert_eq!(take_interrupt_signum(), Some(libc::SIGTERM));
        assert!(process_interrupted());
        test_reset_interrupt();
        assert!(!process_interrupted());
    }
}