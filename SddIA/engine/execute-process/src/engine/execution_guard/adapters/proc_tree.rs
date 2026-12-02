use sddia_process_guard::ports::process_tree::ProcessTreeProbePort;

/// Probe productivo conservador — sin hijos registrados hasta cableo agent-runtime (Ola 2).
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