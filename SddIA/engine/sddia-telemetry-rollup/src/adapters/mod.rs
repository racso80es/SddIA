//! Adaptadores I/O — no-núcleo (FS/stdout/reloj OS). No usados por tests unitarios del motor.

pub mod anomaly_fs;
pub mod card_fs;
pub mod daily_rollup_fs;
pub mod friction_dedupe_fs;
pub mod ledger_fs;
pub mod memory_queries_fs;
pub mod session_evidence_fs;
pub mod stdout_json;
pub mod system_clock;
