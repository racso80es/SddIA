pub trait ProcessTreeProbePort: Send + Sync {
    fn list_active_children(&self) -> Vec<u32>;
    fn tree_is_alive(&self, pids: &[u32]) -> bool;
    fn tree_is_inert(&self, pids: &[u32]) -> bool;
    fn io_bytes_total(&self, pids: &[u32]) -> u64;
}