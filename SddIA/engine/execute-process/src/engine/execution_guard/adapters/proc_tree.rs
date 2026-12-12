use sddia_process_guard::ports::process_tree::ProcessTreeProbePort;

use crate::engine::execution_guard::child_registry::ActiveChildRegistry;
use std::sync::{Arc, Mutex};

/// Probe productivo conservador — sin hijos registrados (non-Unix / fallback tests).
#[derive(Default)]
pub struct EmptyProcessTreeProbe;

impl ProcessTreeProbePort for EmptyProcessTreeProbe {
    fn list_active_children(&self) -> Vec<u32> {
        Vec::new()
    }

    fn tree_is_alive(&self, pids: &[u32]) -> bool {
        !pids.is_empty()
    }

    fn tree_is_inert(&self, _pids: &[u32]) -> bool {
        true
    }

    fn io_bytes_total(&self, _pids: &[u32]) -> u64 {
        0
    }
}

#[cfg(unix)]
#[derive(Debug)]
struct ProcSample {
    io_total: u64,
    cpu_total: u64,
    seeded: bool,
}

#[cfg(unix)]
pub struct LinuxProcTreeProbe {
    registry: Arc<ActiveChildRegistry>,
    last: Mutex<ProcSample>,
}

#[cfg(unix)]
impl LinuxProcTreeProbe {
    pub fn new(registry: Arc<ActiveChildRegistry>) -> Self {
        Self {
            registry,
            last: Mutex::new(ProcSample {
                io_total: 0,
                cpu_total: 0,
                seeded: false,
            }),
        }
    }

    fn stat_fields(pid: u32) -> Option<Vec<String>> {
        let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
        let rparen = stat.rfind(')')?;
        let rest = stat[rparen + 2..]
            .split_whitespace()
            .map(str::to_string)
            .collect::<Vec<_>>();
        if rest.is_empty() {
            return None;
        }
        Some(rest)
    }

    fn is_zombie(pid: u32) -> bool {
        Self::stat_fields(pid)
            .and_then(|f| f.first().cloned())
            .map(|s| s == "Z")
            .unwrap_or(true)
    }

    fn pid_exists(pid: u32) -> bool {
        std::path::Path::new(&format!("/proc/{pid}")).exists()
    }

    fn pgrp_of(pid: u32) -> Option<u32> {
        let f = Self::stat_fields(pid)?;
        f.get(2)?.parse().ok()
    }

    fn cpu_jiffies(pid: u32) -> u64 {
        let f = match Self::stat_fields(pid) {
            Some(v) => v,
            None => return 0,
        };
        let utime: u64 = f.get(11).and_then(|s| s.parse().ok()).unwrap_or(0);
        let stime: u64 = f.get(12).and_then(|s| s.parse().ok()).unwrap_or(0);
        utime.saturating_add(stime)
    }

    fn io_bytes(pid: u32) -> u64 {
        let text = match std::fs::read_to_string(format!("/proc/{pid}/io")) {
            Ok(t) => t,
            Err(_) => return 0,
        };
        let mut read_b = 0u64;
        let mut write_b = 0u64;
        for line in text.lines() {
            if let Some(v) = line.strip_prefix("read_bytes:") {
                read_b = v.trim().parse().unwrap_or(0);
            } else if let Some(v) = line.strip_prefix("write_bytes:") {
                write_b = v.trim().parse().unwrap_or(0);
            }
        }
        read_b.saturating_add(write_b)
    }

    fn collect_pids(&self) -> Vec<u32> {
        let Some(pgid) = self.registry.active_pgid() else {
            return Vec::new();
        };
        let mut out = Vec::new();
        if Self::pid_exists(pgid) && !Self::is_zombie(pgid) {
            out.push(pgid);
        }
        let Ok(entries) = std::fs::read_dir("/proc") else {
            out.sort_unstable();
            out.dedup();
            return out;
        };
        for entry in entries.flatten() {
            let name = entry.file_name();
            let s = name.to_string_lossy();
            if !s.chars().all(|c| c.is_ascii_digit()) {
                continue;
            }
            let Ok(pid) = s.parse::<u32>() else {
                continue;
            };
            if Self::pgrp_of(pid) != Some(pgid) {
                continue;
            }
            if Self::is_zombie(pid) {
                continue;
            }
            out.push(pid);
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    fn aggregate_io_cpu(&self, pids: &[u32]) -> (u64, u64) {
        let mut io = 0u64;
        let mut cpu = 0u64;
        for &pid in pids {
            io = io.saturating_add(Self::io_bytes(pid));
            cpu = cpu.saturating_add(Self::cpu_jiffies(pid));
        }
        (io, cpu)
    }
}

#[cfg(unix)]
impl ProcessTreeProbePort for LinuxProcTreeProbe {
    fn list_active_children(&self) -> Vec<u32> {
        self.collect_pids()
    }

    fn tree_is_alive(&self, pids: &[u32]) -> bool {
        pids.iter().any(|&pid| Self::pid_exists(pid) && !Self::is_zombie(pid))
    }

    fn tree_is_inert(&self, pids: &[u32]) -> bool {
        if pids.is_empty() {
            return true;
        }
        let (io, cpu) = self.aggregate_io_cpu(pids);
        let mut guard = self.last.lock().unwrap_or_else(|e| e.into_inner());
        if !guard.seeded {
            guard.io_total = io;
            guard.cpu_total = cpu;
            guard.seeded = true;
            return false;
        }
        let io_delta = io.saturating_sub(guard.io_total);
        let cpu_delta = cpu.saturating_sub(guard.cpu_total);
        guard.io_total = io;
        guard.cpu_total = cpu;
        io_delta == 0 && cpu_delta == 0
    }

    fn io_bytes_total(&self, pids: &[u32]) -> u64 {
        self.aggregate_io_cpu(pids).0
    }
}